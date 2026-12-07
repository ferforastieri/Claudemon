use std::collections::BTreeMap;

use laravel::db::{self, Vector};
use laravel::model::{create, update};
use serde::Serialize;
use sha2::{Digest, Sha256};

use crate::models::{Document, DocumentChunk, NewsArticle};
use crate::services::embeddings;

const CHUNK_SIZE: usize = 800;
const MAX_CHUNKS: usize = 20;
const MAX_DOCS: i64 = 100;
const TOP_K: i64 = 4;

#[derive(Debug, Default)]
pub struct IndexSummary {
    pub indexed: u32,
    pub skipped: u32,
    pub chunks: u32,
    pub failed: u32,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RetrievedChunk {
    pub chunk_id: i64,
    pub document_id: i64,
    pub title: String,
    pub url: String,
    pub chunk_index: i32,
    pub content: String,
    pub source: String,
    pub score: f64,
}

pub async fn index_published_news() -> laravel::Result<IndexSummary> {
    let articles = NewsArticle::query()
        .filter(NewsArticle::status.eq("published"))
        .order_by(NewsArticle::published_at.desc())
        .limit(MAX_DOCS as u64)
        .get()
        .await?;
    let mut summary = IndexSummary::default();

    for article in articles {
        let content = article.content.clone().or(article.summary.clone()).unwrap_or_default();
        if content.trim().is_empty() {
            summary.skipped += 1;
            continue;
        }

        let hash = checksum(&format!("{}\n{content}", article.title));
        let existing = Document::query()
            .filter(Document::kind.eq("news"))
            .filter(Document::source_id.eq(article.id.to_string()))
            .first()
            .await?;

        if existing
            .as_ref()
            .is_some_and(|document| document.content_hash == hash && document.indexed_at.is_some())
        {
            summary.skipped += 1;
            continue;
        }

        let chunks = split_chunks(&content);
        if chunks.is_empty() {
            summary.skipped += 1;
            continue;
        }

        let vectors = match embeddings::embed(&chunks).await {
            Ok(vectors) => vectors,
            Err(error) => {
                tracing::warn!(article = article.id, error = %error, "failed to embed document");
                summary.failed += 1;
                continue;
            }
        };

        let title = article.title.clone();
        let url = article.url.clone();
        let language = "pt-BR".to_string();
        let indexed_at = laravel::now();
        let chunk_count = chunks.len() as u32;

        db::transaction(async |_| {
            let document_id = match existing {
                Some(mut document) => {
                    update!(document {
                        title: title.clone(),
                        url: url.clone(),
                        language: language.clone(),
                        published: true,
                        content_hash: hash.clone(),
                        indexed_at: Some(indexed_at),
                    })
                    .await?;
                    document.id
                }
                None => {
                    create!(Document {
                        kind: "news",
                        source_id: article.id.to_string(),
                        title: title.clone(),
                        url: url.clone(),
                        language: language.clone(),
                        published: true,
                        content_hash: hash.clone(),
                        indexed_at: Some(indexed_at),
                    })
                    .await?
                    .id
                }
            };

            DocumentChunk::query()
                .filter(DocumentChunk::document_id.eq(document_id))
                .delete()
                .await?;

            for (index, (content, vector)) in chunks.iter().zip(vectors.iter()).enumerate() {
                create!(DocumentChunk {
                    document_id,
                    chunk_index: index as i32,
                    content: content.clone(),
                    embedding: Vector::from(vector.clone()),
                    checksum: checksum(content),
                })
                .await?;
            }

            Ok(())
        })
        .await?;

        summary.indexed += 1;
        summary.chunks += chunk_count;
    }

    Ok(summary)
}

pub async fn search(query: &str, kind: &str, language: &str, limit: i64) -> laravel::Result<Vec<RetrievedChunk>> {
    let query = query.trim();
    if query.is_empty() {
        return Ok(Vec::new());
    }

    let limit = limit.clamp(1, TOP_K);
    let vector = embeddings::embed(&[query.to_string()])
        .await?
        .into_iter()
        .next()
        .ok_or_else(|| laravel::abort_with(502, "Embedding da busca ausente."))?;

    let mut documents = Document::query().filter(Document::published.eq(true));
    if !kind.trim().is_empty() {
        documents = documents.filter(Document::kind.eq(kind.trim()));
    }
    if !language.trim().is_empty() {
        documents = documents.filter(Document::language.eq(language.trim()));
    }
    let documents = documents.get().await?;
    let document_ids: Vec<i64> = documents.iter().map(|document| document.id).collect();
    if document_ids.is_empty() {
        return Ok(Vec::new());
    }
    let document_map: BTreeMap<i64, Document> = documents.into_iter().map(|document| (document.id, document)).collect();

    let vector_chunks = DocumentChunk::query()
        .filter(DocumentChunk::document_id.is_in(document_ids.clone()))
        .similar_to(DocumentChunk::embedding, &vector, 0.0)
        .limit(limit as u64)
        .get()
        .await?;
    let text_chunks = DocumentChunk::query()
        .filter(DocumentChunk::document_id.is_in(document_ids))
        .filter(DocumentChunk::content.contains(query))
        .limit(limit as u64)
        .get()
        .await?;

    let mut results: BTreeMap<i64, RetrievedChunk> = BTreeMap::new();
    for (score, chunks) in [(1.0, vector_chunks), (0.5, text_chunks)] {
        for chunk in chunks {
            let Some(document) = document_map.get(&chunk.document_id) else {
                continue;
            };
            results.entry(chunk.id).or_insert(RetrievedChunk {
                chunk_id: chunk.id,
                document_id: chunk.document_id,
                title: document.title.clone(),
                url: document.url.clone(),
                chunk_index: chunk.chunk_index,
                content: chunk.content,
                source: "RAG".to_string(),
                score,
            });
        }
    }

    Ok(results.into_values().take(limit as usize).collect())
}

fn split_chunks(content: &str) -> Vec<String> {
    let words = content.split_whitespace().collect::<Vec<_>>();
    let mut chunks = Vec::new();
    let mut current = String::new();

    for word in words {
        if !current.is_empty() && current.len() + word.len() + 1 > CHUNK_SIZE {
            chunks.push(current.trim().to_string());
            current.clear();
        }
        if !current.is_empty() {
            current.push(' ');
        }
        current.push_str(word);
        if chunks.len() >= MAX_CHUNKS {
            break;
        }
    }
    if !current.is_empty() && chunks.len() < MAX_CHUNKS {
        chunks.push(current.trim().to_string());
    }

    chunks
}

fn checksum(content: &str) -> String {
    hex::encode(Sha256::digest(content.as_bytes()))
}
