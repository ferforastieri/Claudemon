use std::collections::BTreeMap;

use laravel::db::{self, Vector};
use laravel::model::{create, update};
use serde::Serialize;
use sha2::{Digest, Sha256};

use crate::models::{
    Ability, Card, CardPrice, CompetitiveEntry, CompetitiveSnapshot, CompetitiveUsage, Document, DocumentChunk,
    ElementType, NewsArticle, Pokemon, PokemonAbility, PokemonSpecies, PokemonStat, PokemonType, Stat,
};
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

#[derive(Debug)]
struct IndexDoc {
    kind: &'static str,
    source_id: String,
    title: String,
    url: String,
    content: String,
}

#[derive(Debug, Default, Clone, Copy)]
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

pub async fn index_all() -> laravel::Result<IndexSummary> {
    let mut total = IndexCounts::default();

    total.add(index_counts(index_published_news().await?));

    for documents in [
        pokemon_documents().await?,
        card_documents().await?,
        competitive_documents().await?,
    ] {
        total.add(index_documents(documents).await?);
    }

    Ok(total.into_summary())
}

fn index_counts(summary: IndexSummary) -> IndexCounts {
    IndexCounts {
        indexed: summary.indexed,
        skipped: summary.skipped,
        chunks: summary.chunks,
        failed: summary.failed,
    }
}

async fn index_documents(documents: Vec<IndexDoc>) -> laravel::Result<IndexCounts> {
    let mut counts = IndexCounts::default();

    for batch in documents.chunks(INDEX_BATCH_DOCS) {
        let mut pending = Vec::new();

        for document in batch {
            if document.content.trim().is_empty() {
                counts.skipped += 1;
                continue;
            }

            let hash = checksum(&format!("{}\n{}", document.title, document.content));
            let existing = Document::query()
                .filter(Document::kind.eq(document.kind))
                .filter(Document::source_id.eq(&document.source_id))
                .first()
                .await?;

            if existing
                .as_ref()
                .is_some_and(|existing| existing.content_hash == hash && existing.indexed_at.is_some())
            {
                counts.skipped += 1;
                continue;
            }

            let chunks = split_chunks(&document.content);
            if chunks.is_empty() {
                counts.skipped += 1;
                continue;
            }

            pending.push((document, hash, existing, chunks));
        }

        let all_chunks = pending
            .iter()
            .flat_map(|(_, _, _, chunks)| chunks.iter().cloned())
            .collect::<Vec<_>>();

        let mut vectors = Vec::with_capacity(all_chunks.len());
        let mut failed = false;
        for chunk_batch in all_chunks.chunks(EMBED_BATCH) {
            match embeddings::embed(chunk_batch).await {
                Ok(batch) => vectors.extend(batch),
                Err(error) => {
                    tracing::warn!(error = %error, "failed to embed site documents");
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
            let vectors_for_document = vectors[vector_offset..vector_offset + chunks.len()].to_vec();
            vector_offset += chunks.len();
            let indexed_at = laravel::now();
            let chunk_count = chunks.len() as u32;

            db::transaction(async |_| {
                let document_id = match existing {
                    Some(mut row) => {
                        update!(row {
                            title: document.title.clone(),
                            url: document.url.clone(),
                            language: "pt-BR".to_string(),
                            published: true,
                            content_hash: hash.clone(),
                            indexed_at: Some(indexed_at),
                        })
                        .await?;
                        row.id
                    }
                    None => {
                        create!(Document {
                            kind: document.kind,
                            source_id: document.source_id.clone(),
                            title: document.title.clone(),
                            url: document.url.clone(),
                            language: "pt-BR".to_string(),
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

                for (index, (content, vector)) in chunks.iter().zip(vectors_for_document.iter()).enumerate() {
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

            counts.indexed += 1;
            counts.chunks += chunk_count;
        }
    }

    Ok(counts)
}

async fn pokemon_documents() -> laravel::Result<Vec<IndexDoc>> {
    let pokemon = Pokemon::query().order_by(Pokemon::id).get().await?;
    let species = PokemonSpecies::query().get().await?;
    let types = ElementType::query().get().await?;
    let pokemon_types = PokemonType::query().order_by(PokemonType::slot).get().await?;
    let abilities = Ability::query().get().await?;
    let pokemon_abilities = PokemonAbility::query().order_by(PokemonAbility::slot).get().await?;
    let stats = Stat::query().get().await?;
    let pokemon_stats = PokemonStat::query().order_by(PokemonStat::sort_order).get().await?;

    let species = species
        .into_iter()
        .map(|row| (row.pokemon_id, row))
        .collect::<std::collections::HashMap<_, _>>();
    let type_names = types
        .into_iter()
        .map(|row| (row.id, row.name))
        .collect::<std::collections::HashMap<_, _>>();
    let ability_names = abilities
        .into_iter()
        .map(|row| (row.id, row.name))
        .collect::<std::collections::HashMap<_, _>>();
    let stat_names = stats
        .into_iter()
        .map(|row| (row.id, row.name))
        .collect::<std::collections::HashMap<_, _>>();

    let mut type_map: std::collections::HashMap<i64, Vec<String>> = std::collections::HashMap::new();
    for row in pokemon_types {
        if let Some(name) = type_names.get(&row.type_id) {
            type_map.entry(row.pokemon_id).or_default().push(name.clone());
        }
    }
    let mut ability_map: std::collections::HashMap<i64, Vec<String>> = std::collections::HashMap::new();
    for row in pokemon_abilities {
        if let Some(name) = ability_names.get(&row.ability_id) {
            ability_map.entry(row.pokemon_id).or_default().push(format!(
                "{}{}",
                name,
                if row.is_hidden { " (oculta)" } else { "" }
            ));
        }
    }
    let mut stat_map: std::collections::HashMap<i64, Vec<String>> = std::collections::HashMap::new();
    for row in pokemon_stats {
        if let Some(name) = stat_names.get(&row.stat_id) {
            stat_map
                .entry(row.pokemon_id)
                .or_default()
                .push(format!("{name} {}", row.value));
        }
    }

    Ok(pokemon
        .into_iter()
        .map(|row| {
            let species = species.get(&row.id);
            let types = type_map.get(&row.id).cloned().unwrap_or_default().join(", ");
            let abilities = ability_map.get(&row.id).cloned().unwrap_or_default().join(", ");
            let stats = stat_map.get(&row.id).cloned().unwrap_or_default().join(", ");
            let mut content = format!(
                "Pokémon {} (número {}). Tipos: {}. Altura: {:.1} m. Peso: {:.1} kg.",
                row.name, row.id, types, row.height_m, row.weight_kg
            );
            if let Some(species) = species {
                if let Some(genus) = species.genus.as_deref().filter(|value| !value.trim().is_empty()) {
                    content.push_str(&format!(" Categoria: {genus}."));
                }
                if let Some(flavor) = species.flavor_text.as_deref().filter(|value| !value.trim().is_empty()) {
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
                source_id: row.id.to_string(),
                title: row.name.clone(),
                url: format!("/pokedex/{}", row.name),
                content,
            }
        })
        .collect())
}

async fn card_documents() -> laravel::Result<Vec<IndexDoc>> {
    let cards = Card::query().order_by(Card::name).get().await?;
    let prices = CardPrice::query().get().await?;
    let mut latest: std::collections::HashMap<(String, String), f64> = std::collections::HashMap::new();
    for price in prices {
        let key = (price.card_id, price.currency);
        let current = latest.get(&key).copied().unwrap_or(f64::MIN);
        if price.amount > current {
            latest.insert(key, price.amount);
        }
    }

    Ok(cards
        .into_iter()
        .map(|card| {
            let types = card
                .types
                .as_array()
                .map(|items| {
                    items
                        .iter()
                        .filter_map(|value| value.as_str())
                        .collect::<Vec<_>>()
                        .join(", ")
                })
                .unwrap_or_default();
            let mut content = format!(
                "Carta {} do set {}. Domínio: {}. Raridade: {}. Categoria: {}.",
                card.name,
                card.set_name,
                card.domain,
                card.rarity.unwrap_or_else(|| "desconhecida".to_string()),
                card.category.unwrap_or_else(|| "desconhecida".to_string()),
            );
            if !types.is_empty() {
                content.push_str(&format!(" Tipos: {types}."));
            }
            if let Some(hp) = card.hp {
                content.push_str(&format!(" HP: {hp}."));
            }
            if let Some(price) = latest.get(&(card.id.clone(), "USD".to_string())) {
                content.push_str(&format!(" Preço recente em USD: {price:.2}."));
            }
            if let Some(price) = latest.get(&(card.id.clone(), "EUR".to_string())) {
                content.push_str(&format!(" Preço recente em EUR: {price:.2}."));
            }

            IndexDoc {
                kind: "card",
                source_id: card.id.clone(),
                title: card.name.clone(),
                url: format!("/cartas/{}", card.id),
                content,
            }
        })
        .collect())
}

async fn competitive_documents() -> laravel::Result<Vec<IndexDoc>> {
    let snapshots = CompetitiveSnapshot::query().get().await?;
    let usage = CompetitiveUsage::query().order_by(CompetitiveUsage::rank).get().await?;
    let entries = CompetitiveEntry::query()
        .order_by(CompetitiveEntry::sort_order)
        .get()
        .await?;

    let snapshots = snapshots
        .into_iter()
        .map(|row| (row.id, row))
        .collect::<std::collections::HashMap<_, _>>();
    let mut entries_by_usage: std::collections::HashMap<i64, std::collections::BTreeMap<String, Vec<String>>> =
        std::collections::HashMap::new();
    for entry in entries {
        entries_by_usage
            .entry(entry.usage_id)
            .or_default()
            .entry(entry.kind)
            .or_default()
            .push(format!("{} ({:.1}%)", entry.name, entry.percent));
    }

    Ok(usage
        .into_iter()
        .filter_map(|row| {
            let snapshot = snapshots.get(&row.snapshot_id)?;
            let mut content = format!(
                "Competitivo. Formato: {}. Geração: {}. Mês: {}. Rating: {}. Pokémon: {} na posição {}, uso de {:.1}% em {} batalhas.",
                snapshot.format, snapshot.generation, snapshot.month, snapshot.rating, row.pokemon_name, row.rank, row.usage, snapshot.battles
            );
            if let Some(groups) = entries_by_usage.get(&row.id) {
                for (kind, values) in groups {
                    content.push_str(&format!(" {kind}: {}.", values.join(", ")));
                }
            }

            Some(IndexDoc {
                kind: "competitive",
                source_id: row.id.to_string(),
                title: format!("{} — {} {} {}", row.pokemon_name, snapshot.format, snapshot.month, snapshot.rating),
                url: format!("/competitivo/{}", row.id),
                content,
            })
        })
        .collect())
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
