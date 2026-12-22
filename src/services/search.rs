use std::collections::{HashMap, HashSet};

use crate::sqlx::{PgPool, Row};

use crate::error::AppResult;
use crate::services::cards::{self, Domain};
use crate::services::{pokedex, species_key};
use crate::types::{GlobalResults, SearchItem};

pub async fn search(pool: &PgPool, query: &str) -> AppResult<GlobalResults> {
    let query = query.trim();
    if query.is_empty() {
        return Ok(GlobalResults::default());
    }

    let pokemon = pokedex::listing(pool, query, 1, 5)
        .await?
        .items
        .into_iter()
        .map(|pokemon| SearchItem {
            title: pokemon.name.clone(),
            subtitle: pokemon.types.join(" · "),
            url: format!("/pokedex/{}", pokemon.name),
            image: Some(pokemon.image),
            pokemon_id: Some(i64::from(pokemon.id)),
        })
        .collect();
    let cards = cards::listing(pool, Domain::Tcg, query, 1, 5)
        .await?
        .items
        .into_iter()
        .map(|card| SearchItem {
            title: card.name,
            subtitle: card.set_name,
            url: format!("/cartas/{}", card.id),
            image: card.image,
            pokemon_id: None,
        })
        .collect();

    let pattern = format!("%{query}%");
    let source_names: HashMap<i64, String> = crate::sqlx::query("SELECT id, name FROM news_sources")
        .fetch_all(pool)
        .await?
        .into_iter()
        .map(|row| (row.get("id"), row.get("name")))
        .collect();
    let news = crate::sqlx::query(
        "SELECT id, source_id, title, slug, summary, image_url, published_at
         FROM news_articles
         WHERE status = 'published' AND (title ILIKE $1 OR summary ILIKE $1)
         ORDER BY published_at DESC LIMIT 5",
    )
    .bind(&pattern)
    .fetch_all(pool)
    .await?
    .into_iter()
    .map(|row| {
        let source_id: i64 = row.get("source_id");
        SearchItem {
            title: row.get("title"),
            subtitle: source_names
                .get(&source_id)
                .cloned()
                .unwrap_or_else(|| "Notícia".to_string()),
            url: format!("/noticias/{}", row.get::<String, _>("slug")),
            image: row.get("image_url"),
            pokemon_id: None,
        }
    })
    .collect();

    let usage_rows = crate::sqlx::query(
        "SELECT id, snapshot_id, pokemon_name FROM competitive_usage
         WHERE pokemon_name ILIKE $1 ORDER BY id DESC LIMIT 15",
    )
    .bind(&pattern)
    .fetch_all(pool)
    .await?;
    let snapshot_ids: Vec<i64> = usage_rows
        .iter()
        .map(|row| row.get::<i64, _>("snapshot_id"))
        .collect::<HashSet<_>>()
        .into_iter()
        .collect();
    let snapshots: HashMap<i64, (String, String, String)> =
        crate::sqlx::query("SELECT id, format, month, rating FROM competitive_snapshots WHERE id = ANY($1)")
            .bind(&snapshot_ids)
            .fetch_all(pool)
            .await?
            .into_iter()
            .map(|row| (row.get("id"), (row.get("format"), row.get("month"), row.get("rating"))))
            .collect();
    let pokemon_ids: HashMap<String, i64> = crate::sqlx::query("SELECT id, name FROM pokemon")
        .fetch_all(pool)
        .await?
        .into_iter()
        .map(|row| (species_key(&row.get::<String, _>("name")), row.get("id")))
        .collect();
    let mut seen = HashSet::new();
    let competitive = usage_rows
        .into_iter()
        .filter(|row| seen.insert(row.get::<String, _>("pokemon_name")))
        .take(5)
        .filter_map(|row| {
            let snapshot_id: i64 = row.get("snapshot_id");
            let (format, month, rating) = snapshots.get(&snapshot_id)?.clone();
            let name: String = row.get("pokemon_name");
            let pokemon_id = pokemon_ids.get(&species_key(&name)).copied();
            Some(SearchItem {
                title: name,
                subtitle: format!("{format} · {month} · {rating}"),
                url: format!("/competitivo/{}", row.get::<i64, _>("id")),
                image: None,
                pokemon_id,
            })
        })
        .collect();

    Ok(GlobalResults {
        pokemon,
        cards,
        news,
        competitive,
    })
}
