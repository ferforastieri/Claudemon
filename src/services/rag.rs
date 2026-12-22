use std::collections::{BTreeMap, HashMap};

use crate::sqlx::types::Json;
use crate::sqlx::{PgPool, Row};
use chrono::NaiveDateTime;
use sha2::{Digest, Sha256};

use crate::db::now_db;
use crate::error::AppResult;
use crate::services::embeddings;

const CHUNK_SIZE: usize = 800;
const MAX_CHUNKS: usize = 20;
const MAX_DOCS: i64 = 100;
const INDEX_BATCH_DOCS: usize = 25;
const EMBED_BATCH: usize = 32;
const TOP_K: i64 = 4;

#[derive(Debug, Default)]
pub struct IndexSummary {
    pub indexed: u32,
    pub skipped: u32,
    pub chunks: u32,
    pub failed: u32,
}

#[derive(Debug, Clone)]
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

#[derive(Default, Clone, Copy)]
struct IndexCounts {
    indexed: u32,
    skipped: u32,
    chunks: u32,
    failed: u32,
}

impl IndexCounts {
    fn add(&mut self, other: Self) {
        self.indexed += other.indexed;
        self.skipped += other.skipped;
        self.chunks += other.chunks;
        self.failed += other.failed;
    }

    fn into_summary(self) -> IndexSummary {
        IndexSummary {
            indexed: self.indexed,
            skipped: self.skipped,
            chunks: self.chunks,
            failed: self.failed,
        }
    }
}

pub async fn index_published_news(pool: &PgPool) -> AppResult<IndexSummary> {
    let articles = crate::sqlx::query(
        "SELECT id, title, url, content, summary FROM news_articles
         WHERE status = 'published' ORDER BY published_at DESC LIMIT $1",
    )
    .bind(MAX_DOCS)
    .fetch_all(pool)
    .await?;
    let mut summary = IndexSummary::default();

    for article in articles {
        let id: i64 = article.get("id");
        let title: String = article.get("title");
        let url: String = article.get("url");
        let content: Option<String> = article
            .get::<Option<String>, _>("content")
            .or_else(|| article.get("summary"));
        let content = content.unwrap_or_default();
        if content.trim().is_empty() {
            summary.skipped += 1;
            continue;
        }
        let hash = checksum(&format!("{title}\n{content}"));
        let existing = crate::sqlx::query(
            "SELECT id, content_hash, indexed_at FROM documents WHERE kind = 'news' AND source_id = $1",
        )
        .bind(id.to_string())
        .fetch_optional(pool)
        .await?;
        if let Some(row) = &existing {
            let stored_hash: String = row.get("content_hash");
            let indexed_at: Option<NaiveDateTime> = row.get("indexed_at");
            if stored_hash == hash && indexed_at.is_some() {
                summary.skipped += 1;
                continue;
            }
        }

        let chunks = split_chunks(&content);
        if chunks.is_empty() {
            summary.skipped += 1;
            continue;
        }
        let vectors = match embeddings::embed(&chunks).await {
            Ok(vectors) => vectors,
            Err(error) => {
                tracing::warn!(article = id, error = %error.message, "failed to embed document");
                summary.failed += 1;
                continue;
            }
        };
        let now = now_db();
        let mut tx = pool.begin().await?;
        let document_id: i64 = match existing {
            Some(row) => {
                let document_id: i64 = row.get("id");
                crate::sqlx::query(
                    "UPDATE documents SET title = $1, url = $2, language = 'pt-BR', published = true,
                     content_hash = $3, indexed_at = $4, updated_at = $4 WHERE id = $5",
                )
                .bind(&title)
                .bind(&url)
                .bind(&hash)
                .bind(now)
                .bind(document_id)
                .execute(&mut *tx)
                .await?;
                document_id
            }
            None => {
                crate::sqlx::query_scalar(
                    "INSERT INTO documents (kind, source_id, title, url, language, published, content_hash,
                 indexed_at, created_at, updated_at)
                 VALUES ('news', $1, $2, $3, 'pt-BR', true, $4, $5, $5, $5) RETURNING id",
                )
                .bind(id.to_string())
                .bind(&title)
                .bind(&url)
                .bind(&hash)
                .bind(now)
                .fetch_one(&mut *tx)
                .await?
            }
        };
        crate::sqlx::query("DELETE FROM document_chunks WHERE document_id = $1")
            .bind(document_id)
            .execute(&mut *tx)
            .await?;
        for (index, (chunk, vector)) in chunks.iter().zip(vectors.iter()).enumerate() {
            crate::sqlx::query(
                "INSERT INTO document_chunks (document_id, chunk_index, content, embedding, checksum, created_at)
                 VALUES ($1, $2, $3, $4::vector, $5, $6)",
            )
            .bind(document_id)
            .bind(index as i32)
            .bind(chunk)
            .bind(vector_text(vector))
            .bind(checksum(chunk))
            .bind(now)
            .execute(&mut *tx)
            .await?;
        }
        tx.commit().await?;
        summary.indexed += 1;
        summary.chunks += chunks.len() as u32;
    }
    Ok(summary)
}

struct IndexDoc {
    kind: &'static str,
    source_id: String,
    title: String,
    url: String,
    content: String,
}

pub async fn index_all(pool: &PgPool) -> AppResult<IndexSummary> {
    let mut total = IndexCounts::default();
    let news = index_published_news(pool).await?;
    total.add(IndexCounts {
        indexed: news.indexed,
        skipped: news.skipped,
        chunks: news.chunks,
        failed: news.failed,
    });
    for documents in [
        pokemon_documents(pool).await?,
        card_documents(pool).await?,
        competitive_documents(pool).await?,
    ] {
        total.add(index_documents(pool, documents).await?);
    }
    Ok(total.into_summary())
}

async fn index_documents(pool: &PgPool, documents: Vec<IndexDoc>) -> AppResult<IndexCounts> {
    let mut counts = IndexCounts::default();
    for batch in documents.chunks(INDEX_BATCH_DOCS) {
        let mut pending = Vec::new();
        for document in batch {
            if document.content.trim().is_empty() {
                counts.skipped += 1;
                continue;
            }
            let hash = checksum(&format!("{}\n{}", document.title, document.content));
            let existing = crate::sqlx::query(
                "SELECT id, content_hash, indexed_at FROM documents WHERE kind = $1 AND source_id = $2",
            )
            .bind(document.kind)
            .bind(&document.source_id)
            .fetch_optional(pool)
            .await?;
            if let Some(row) = &existing {
                let stored_hash: String = row.get("content_hash");
                let indexed_at: Option<NaiveDateTime> = row.get("indexed_at");
                if stored_hash == hash && indexed_at.is_some() {
                    counts.skipped += 1;
                    continue;
                }
            }
            let chunks = split_chunks(&document.content);
            if chunks.is_empty() {
                counts.skipped += 1;
                continue;
            }
            pending.push((document.clone(), hash, existing, chunks));
        }
        if pending.is_empty() {
            continue;
        }
        let all_chunks: Vec<String> = pending
            .iter()
            .flat_map(|(_, _, _, chunks)| chunks.iter().cloned())
            .collect();
        let mut vectors = Vec::with_capacity(all_chunks.len());
        let mut failed = false;
        for chunk_batch in all_chunks.chunks(EMBED_BATCH) {
            match embeddings::embed(chunk_batch).await {
                Ok(batch) => vectors.extend(batch),
                Err(error) => {
                    tracing::warn!(error = %error.message, "failed to embed site documents");
                    failed = true;
                    break;
                }
            }
        }
        if failed {
            counts.failed += pending.len() as u32;
            continue;
        }
        let mut vector_offset = 0;
        for (document, hash, existing, chunks) in pending {
            let document_vectors = vectors[vector_offset..vector_offset + chunks.len()].to_vec();
            vector_offset += chunks.len();
            let now = now_db();
            let mut tx = pool.begin().await?;
            let document_id: i64 = match existing {
                Some(row) => {
                    let document_id: i64 = row.get("id");
                    crate::sqlx::query(
                        "UPDATE documents SET title = $1, url = $2, language = 'pt-BR', published = true,
                         content_hash = $3, indexed_at = $4, updated_at = $4 WHERE id = $5",
                    )
                    .bind(&document.title)
                    .bind(&document.url)
                    .bind(&hash)
                    .bind(now)
                    .bind(document_id)
                    .execute(&mut *tx)
                    .await?;
                    document_id
                }
                None => {
                    crate::sqlx::query_scalar(
                        "INSERT INTO documents (kind, source_id, title, url, language, published, content_hash,
                     indexed_at, created_at, updated_at)
                     VALUES ($1, $2, $3, $4, 'pt-BR', true, $5, $6, $6, $6) RETURNING id",
                    )
                    .bind(document.kind)
                    .bind(&document.source_id)
                    .bind(&document.title)
                    .bind(&document.url)
                    .bind(&hash)
                    .bind(now)
                    .fetch_one(&mut *tx)
                    .await?
                }
            };
            crate::sqlx::query("DELETE FROM document_chunks WHERE document_id = $1")
                .bind(document_id)
                .execute(&mut *tx)
                .await?;
            for (index, (chunk, vector)) in chunks.iter().zip(document_vectors.iter()).enumerate() {
                crate::sqlx::query(
                    "INSERT INTO document_chunks (document_id, chunk_index, content, embedding, checksum, created_at)
                     VALUES ($1, $2, $3, $4::vector, $5, $6)",
                )
                .bind(document_id)
                .bind(index as i32)
                .bind(chunk)
                .bind(vector_text(vector))
                .bind(checksum(chunk))
                .bind(now)
                .execute(&mut *tx)
                .await?;
            }
            tx.commit().await?;
            counts.indexed += 1;
            counts.chunks += chunks.len() as u32;
        }
    }
    Ok(counts)
}

impl Clone for IndexDoc {
    fn clone(&self) -> Self {
        Self {
            kind: self.kind,
            source_id: self.source_id.clone(),
            title: self.title.clone(),
            url: self.url.clone(),
            content: self.content.clone(),
        }
    }
}

async fn pokemon_documents(pool: &PgPool) -> AppResult<Vec<IndexDoc>> {
    let pokemon = crate::sqlx::query("SELECT id, name, height_m, weight_kg FROM pokemon ORDER BY id")
        .fetch_all(pool)
        .await?;
    let species_rows = crate::sqlx::query("SELECT pokemon_id, genus, flavor_text FROM pokemon_species")
        .fetch_all(pool)
        .await?;
    let species: HashMap<i64, (Option<String>, Option<String>)> = species_rows
        .into_iter()
        .map(|row| (row.get("pokemon_id"), (row.get("genus"), row.get("flavor_text"))))
        .collect();
    let type_map = grouped_names(
        pool,
        "SELECT pt.pokemon_id, t.name FROM pokemon_types pt JOIN types t ON t.id = pt.type_id ORDER BY pt.pokemon_id, pt.slot",
    )
    .await?;
    let ability_map = {
        let rows = crate::sqlx::query(
            "SELECT pa.pokemon_id, a.name, pa.is_hidden FROM pokemon_abilities pa
             JOIN abilities a ON a.id = pa.ability_id ORDER BY pa.pokemon_id, pa.slot",
        )
        .fetch_all(pool)
        .await?;
        let mut map: HashMap<i64, Vec<String>> = HashMap::new();
        for row in rows {
            let is_hidden: bool = row.get("is_hidden");
            let name: String = row.get("name");
            map.entry(row.get("pokemon_id"))
                .or_default()
                .push(format!("{name}{}", if is_hidden { " (oculta)" } else { "" }));
        }
        map
    };
    let stat_map = grouped_names(
        pool,
        "SELECT ps.pokemon_id, s.name || ' ' || ps.value AS name FROM pokemon_stats ps
         JOIN stats s ON s.id = ps.stat_id ORDER BY ps.pokemon_id, ps.sort_order",
    )
    .await?;

    Ok(pokemon
        .into_iter()
        .map(|row| {
            let id: i64 = row.get("id");
            let name: String = row.get("name");
            let height_m: f64 = row.get("height_m");
            let weight_kg: f64 = row.get("weight_kg");
            let types = type_map.get(&id).cloned().unwrap_or_default().join(", ");
            let abilities = ability_map.get(&id).cloned().unwrap_or_default().join(", ");
            let stats = stat_map.get(&id).cloned().unwrap_or_default().join(", ");
            let mut content = format!(
                "Pokémon {name} (número {id}). Tipos: {types}. Altura: {height_m:.1} m. Peso: {weight_kg:.1} kg."
            );
            if let Some((genus, flavor)) = species.get(&id) {
                if let Some(genus) = genus.as_deref().filter(|value| !value.trim().is_empty()) {
                    content.push_str(&format!(" Categoria: {genus}."));
                }
                if let Some(flavor) = flavor.as_deref().filter(|value| !value.trim().is_empty()) {
                    content.push_str(&format!(
                        " Descrição: {}",
                        flavor.split_whitespace().collect::<Vec<_>>().join(" ")
                    ));
                }
            }
            if !abilities.is_empty() {
                content.push_str(&format!(" Habilidades: {abilities}."));
            }
            if !stats.is_empty() {
                content.push_str(&format!(" Stats base: {stats}."));
            }
            IndexDoc {
                kind: "pokemon",
                source_id: id.to_string(),
                title: name.clone(),
                url: format!("/pokedex/{name}"),
                content,
            }
        })
        .collect())
}

async fn grouped_names(pool: &PgPool, sql: &str) -> AppResult<HashMap<i64, Vec<String>>> {
    let mut map: HashMap<i64, Vec<String>> = HashMap::new();
    for row in crate::sqlx::query(sql).fetch_all(pool).await? {
        map.entry(row.get("pokemon_id")).or_default().push(row.get("name"));
    }
    Ok(map)
}

async fn card_documents(pool: &PgPool) -> AppResult<Vec<IndexDoc>> {
    let cards =
        crate::sqlx::query("SELECT id, name, set_name, domain, rarity, category, types, hp FROM cards ORDER BY name")
            .fetch_all(pool)
            .await?;
    let price_rows = crate::sqlx::query("SELECT card_id, currency, amount FROM card_prices")
        .fetch_all(pool)
        .await?;
    let mut latest: HashMap<(String, String), f64> = HashMap::new();
    for row in price_rows {
        let key: (String, String) = (row.get("card_id"), row.get("currency"));
        let amount: f64 = row.get("amount");
        let current = latest.get(&key).copied().unwrap_or(f64::MIN);
        if amount > current {
            latest.insert(key, amount);
        }
    }
    Ok(cards
        .into_iter()
        .map(|row| {
            let id: String = row.get("id");
            let name: String = row.get("name");
            let set_name: String = row.get("set_name");
            let domain: String = row.get("domain");
            let rarity: Option<String> = row.get("rarity");
            let category: Option<String> = row.get("category");
            let types: Json<Vec<String>> = row.get("types");
            let hp: Option<i32> = row.get("hp");
            let types = types.0.join(", ");
            let mut content = format!(
                "Carta {name} do set {set_name}. Domínio: {domain}. Raridade: {}. Categoria: {}.",
                rarity.unwrap_or_else(|| "desconhecida".to_string()),
                category.unwrap_or_else(|| "desconhecida".to_string()),
            );
            if !types.is_empty() {
                content.push_str(&format!(" Tipos: {types}."));
            }
            if let Some(hp) = hp {
                content.push_str(&format!(" HP: {hp}."));
            }
            if let Some(price) = latest.get(&(id.clone(), "USD".to_string())) {
                content.push_str(&format!(" Preço recente em USD: {price:.2}."));
            }
            if let Some(price) = latest.get(&(id.clone(), "EUR".to_string())) {
                content.push_str(&format!(" Preço recente em EUR: {price:.2}."));
            }
            IndexDoc {
                kind: "card",
                source_id: id.clone(),
                title: name.clone(),
                url: format!("/cartas/{id}"),
                content,
            }
        })
        .collect())
}

async fn competitive_documents(pool: &PgPool) -> AppResult<Vec<IndexDoc>> {
    let snapshots: HashMap<i64, (String, String, String, String, i64)> =
        crate::sqlx::query("SELECT id, format, generation, month, rating, battles FROM competitive_snapshots")
            .fetch_all(pool)
            .await?
            .into_iter()
            .map(|row| {
                (
                    row.get("id"),
                    (
                        row.get("format"),
                        row.get("generation"),
                        row.get("month"),
                        row.get("rating"),
                        row.get("battles"),
                    ),
                )
            })
            .collect();
    let usage =
        crate::sqlx::query("SELECT id, snapshot_id, pokemon_name, rank, usage FROM competitive_usage ORDER BY rank")
            .fetch_all(pool)
            .await?;
    let entry_rows =
        crate::sqlx::query("SELECT usage_id, kind, name, percent FROM competitive_entries ORDER BY sort_order")
            .fetch_all(pool)
            .await?;
    let mut entries_by_usage: HashMap<i64, BTreeMap<String, Vec<String>>> = HashMap::new();
    for row in entry_rows {
        entries_by_usage
            .entry(row.get("usage_id"))
            .or_default()
            .entry(row.get::<String, _>("kind"))
            .or_default()
            .push(format!(
                "{} ({:.1}%)",
                row.get::<String, _>("name"),
                row.get::<f64, _>("percent")
            ));
    }
    Ok(usage
        .into_iter()
        .filter_map(|row| {
            let snapshot_id: i64 = row.get("snapshot_id");
            let (format, generation, month, rating, battles) = snapshots.get(&snapshot_id)?.clone();
            let id: i64 = row.get("id");
            let name: String = row.get("pokemon_name");
            let rank: i32 = row.get("rank");
            let usage_value: f64 = row.get("usage");
            let mut content = format!(
                "Competitivo. Formato: {format}. Geração: {generation}. Mês: {month}. Rating: {rating}. Pokémon: {name} na posição {rank}, uso de {usage_value:.1}% em {battles} batalhas."
            );
            if let Some(groups) = entries_by_usage.get(&id) {
                for (kind, values) in groups {
                    content.push_str(&format!(" {kind}: {}.", values.join(", ")));
                }
            }
            Some(IndexDoc {
                kind: "competitive",
                source_id: id.to_string(),
                title: format!("{name} — {format} {month} {rating}"),
                url: format!("/competitivo/{id}"),
                content,
            })
        })
        .collect())
}

pub async fn search(
    pool: &PgPool,
    query: &str,
    kind: &str,
    language: &str,
    limit: i64,
) -> AppResult<Vec<RetrievedChunk>> {
    let query = query.trim();
    if query.is_empty() {
        return Ok(Vec::new());
    }
    let limit = limit.clamp(1, TOP_K);
    let vector = embeddings::embed(&[query.to_string()])
        .await?
        .into_iter()
        .next()
        .ok_or_else(|| crate::error::AppError::new(502, "Embedding da busca ausente."))?;
    let kind = kind.trim();
    let language = language.trim();
    let documents = crate::sqlx::query(
        "SELECT id, title, url FROM documents
         WHERE published = true AND ($1 = '' OR kind = $1) AND ($2 = '' OR language = $2)",
    )
    .bind(kind)
    .bind(language)
    .fetch_all(pool)
    .await?;
    let ids: Vec<i64> = documents.iter().map(|row| row.get("id")).collect();
    if ids.is_empty() {
        return Ok(Vec::new());
    }
    let doc_map: BTreeMap<i64, (String, String)> = documents
        .into_iter()
        .map(|row| (row.get("id"), (row.get("title"), row.get("url"))))
        .collect();
    let vec_text = vector_text(&vector);
    let vector_rows = crate::sqlx::query(
        "WITH q AS (SELECT $2::vector AS v)
         SELECT c.id, c.document_id, c.chunk_index, c.content,
                (c.embedding <=> (SELECT v FROM q)) AS distance
         FROM document_chunks c
         WHERE c.document_id = ANY($1)
           AND (c.embedding <=> (SELECT v FROM q)) <= 1.0
         ORDER BY distance
         LIMIT $3",
    )
    .bind(&ids)
    .bind(&vec_text)
    .bind(limit)
    .fetch_all(pool)
    .await?;
    let text_rows = crate::sqlx::query(
        "SELECT id, document_id, chunk_index, content FROM document_chunks
         WHERE document_id = ANY($1) AND content ILIKE '%' || $2 || '%' LIMIT $3",
    )
    .bind(&ids)
    .bind(query)
    .bind(limit)
    .fetch_all(pool)
    .await?;

    let mut results: BTreeMap<i64, RetrievedChunk> = BTreeMap::new();
    for (score, rows) in [(1.0, vector_rows), (0.5, text_rows)] {
        for row in rows {
            let chunk_id: i64 = row.get("id");
            let document_id: i64 = row.get("document_id");
            let Some((title, url)) = doc_map.get(&document_id) else {
                continue;
            };
            results.entry(chunk_id).or_insert(RetrievedChunk {
                chunk_id,
                document_id,
                title: title.clone(),
                url: url.clone(),
                chunk_index: row.get("chunk_index"),
                content: row.get("content"),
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

pub fn vector_text(vector: &[f32]) -> String {
    let mut text = String::with_capacity(vector.len() * 10 + 2);
    text.push('[');
    for (index, component) in vector.iter().enumerate() {
        if index > 0 {
            text.push(',');
        }
        text.push_str(&component.to_string());
    }
    text.push(']');
    text
}
