use std::collections::{HashMap, HashSet};

use serde::Serialize;

use crate::models::{CompetitiveSnapshot, CompetitiveUsage, NewsArticle, NewsSource, Pokemon};
use crate::services::cards::{self, Domain};
use crate::services::pokedex;
use crate::services::species_key;

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SearchItem {
    pub title: String,
    pub subtitle: String,
    pub url: String,
    pub image: Option<String>,
    pub pokemon_id: Option<i64>,
}

#[derive(Debug, Clone, Serialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct GlobalResults {
    pub pokemon: Vec<SearchItem>,
    pub cards: Vec<SearchItem>,
    pub news: Vec<SearchItem>,
    pub competitive: Vec<SearchItem>,
}

pub async fn search(query: &str) -> laravel::Result<GlobalResults> {
    let query = query.trim();
    if query.is_empty() {
        return Ok(GlobalResults::default());
    }

    let pokemon = pokedex::listing(query, 1, 5)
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
    let cards = cards::listing(Domain::Tcg, query, 1, 5)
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

    let sources: HashMap<i64, String> = NewsSource::query()
        .get()
        .await?
        .into_iter()
        .map(|source| (source.id, source.name))
        .collect();
    let news = NewsArticle::query()
        .filter(NewsArticle::status.eq("published"))
        .filter(NewsArticle::title.contains(query) | NewsArticle::summary.contains(query))
        .order_by(NewsArticle::published_at.desc())
        .limit(5)
        .get()
        .await?
        .into_iter()
        .map(|article| SearchItem {
            title: article.title,
            subtitle: sources
                .get(&article.source_id)
                .cloned()
                .unwrap_or_else(|| "Notícia".to_string()),
            url: format!("/noticias/{}", article.slug),
            image: article.image_url,
            pokemon_id: None,
        })
        .collect();

    let usage = CompetitiveUsage::query()
        .filter(CompetitiveUsage::pokemon_name.contains(query))
        .order_by(CompetitiveUsage::id.desc())
        .limit(15)
        .get()
        .await?;
    let snapshot_ids: Vec<i64> = usage
        .iter()
        .map(|usage| usage.snapshot_id)
        .collect::<HashSet<_>>()
        .into_iter()
        .collect();
    let snapshots: HashMap<i64, CompetitiveSnapshot> = CompetitiveSnapshot::query()
        .filter(CompetitiveSnapshot::id.is_in(snapshot_ids))
        .get()
        .await?
        .into_iter()
        .map(|snapshot| (snapshot.id, snapshot))
        .collect();
    let pokemon_ids: HashMap<String, i64> = Pokemon::query()
        .get()
        .await?
        .into_iter()
        .map(|pokemon| (species_key(&pokemon.name), pokemon.id))
        .collect();
    let mut seen = HashSet::new();
    let competitive = usage
        .into_iter()
        .filter(|usage| seen.insert(usage.pokemon_name.clone()))
        .take(5)
        .filter_map(|usage| {
            let snapshot = snapshots.get(&usage.snapshot_id)?;
            let pokemon_name = usage.pokemon_name;
            let pokemon_id = pokemon_ids.get(&species_key(&pokemon_name)).copied();
            Some(SearchItem {
                title: pokemon_name,
                subtitle: format!("{} · {} · {}", snapshot.format, snapshot.month, snapshot.rating),
                url: format!("/competitivo/{}", usage.id),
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
