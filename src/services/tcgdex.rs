use laravel::cache;
use laravel::http::client::{self, Error};
use laravel::prelude::*;
use laravel::stream::{self, StreamExt};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

const BASE_URL: &str = "https://api.tcgdex.net/v2/en";
const PER_PAGE_LIMIT: u32 = 40;
const CONCURRENCY: usize = 8;
const FEATURED_CARDS: [&str; 6] = ["base1-4", "base1-58", "base1-2", "base1-10", "base1-15", "base1-16"];

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Card {
    pub id: String,
    pub name: String,
    pub image: String,
    pub set_name: String,
    pub set_id: String,
    pub rarity: Option<String>,
    pub category: Option<String>,
    pub hp: Option<u32>,
    pub types: Vec<String>,
    pub price_usd: Option<f64>,
    pub price_eur: Option<f64>,
    pub price_updated: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CardListing {
    pub items: Vec<Card>,
    pub page: u32,
    pub per_page: u32,
    pub total: Option<u32>,
    pub total_pages: Option<u32>,
    pub has_previous: bool,
    pub has_next: bool,
    pub set_name: Option<String>,
    pub set_release_date: Option<String>,
    pub query: Option<String>,
}

pub async fn latest(page: u32, per_page: u32) -> laravel::Result<CardListing> {
    let page = page.max(1);
    let per_page = per_page.clamp(1, PER_PAGE_LIMIT);
    let set = newest_set().await?;

    let cards: Vec<RawCardStub> = set.cards.into_iter().filter(|card| card.image.is_some()).collect();
    let total = cards.len() as u32;
    let total_pages = total.div_ceil(per_page);
    let start = ((page - 1) * per_page) as usize;

    let cards = cards.into_iter().skip(start).take(per_page as usize).collect();
    let items = fetch_cards(cards).await?;

    Ok(CardListing {
        items,
        page,
        per_page,
        total: Some(total),
        total_pages: Some(total_pages),
        has_previous: page > 1,
        has_next: page < total_pages,
        set_name: Some(set.name),
        set_release_date: set.release_date,
        query: None,
    })
}

pub async fn search(query: &str, page: u32, per_page: u32) -> laravel::Result<CardListing> {
    let query = query.trim().to_lowercase();

    if query.is_empty() {
        return latest(page, per_page).await;
    }

    let page = page.max(1);
    let per_page = per_page.clamp(1, PER_PAGE_LIMIT);
    let key = format!("tcgdex:search:{query}:{page}:{per_page}");
    let searched = query.clone();

    let stubs: Vec<RawCardStub> = cache::remember(&key, 1.hour(), async move || {
        let cards = client::get(format!("{BASE_URL}/cards"))
            .query(json!({
                "name": searched,
                "pagination:page": page,
                "pagination:itemsPerPage": per_page,
            }))
            .ensure_successful()
            .await?
            .json()?;

        Ok(cards)
    })
    .await?;

    let has_next = stubs.len() == per_page as usize;
    let items = fetch_cards(stubs.into_iter().filter(|card| card.image.is_some()).collect()).await?;

    Ok(CardListing {
        items,
        page,
        per_page,
        total: None,
        total_pages: None,
        has_previous: page > 1,
        has_next,
        set_name: None,
        set_release_date: None,
        query: Some(query),
    })
}

pub async fn featured() -> laravel::Result<Vec<Card>> {
    cache::remember("tcgdex:featured", 6.hours(), async || {
        let mut ids = Vec::with_capacity(FEATURED_CARDS.len());
        for id in FEATURED_CARDS {
            ids.push(id.to_string());
        }

        let loaded = stream::iter(ids)
            .map(load_card)
            .buffered(CONCURRENCY)
            .collect::<Vec<_>>()
            .await;

        let mut cards = Vec::with_capacity(loaded.len());
        for card in loaded {
            if let Some(card) = card? {
                cards.push(card);
            }
        }

        Ok(cards)
    })
    .await
}

async fn fetch_cards(stubs: Vec<RawCardStub>) -> laravel::Result<Vec<Card>> {
    let loaded = stream::iter(stubs)
        .map(|stub| load_card(stub.id))
        .buffered(CONCURRENCY)
        .collect::<Vec<_>>()
        .await;

    let mut cards = Vec::with_capacity(loaded.len());
    for card in loaded {
        if let Some(card) = card? {
            cards.push(card);
        }
    }

    Ok(cards)
}

async fn load_card(id: String) -> laravel::Result<Option<Card>> {
    let key = format!("tcgdex:card:{id}");

    if let Some(card) = cache::get::<Card>(&key).await? {
        return Ok(Some(card));
    }

    let raw = match request_card(&id).await {
        Ok(raw) => raw,
        Err(Error::Status(response)) if response.status() == 404 => return Ok(None),
        Err(error) => return Err(error.into()),
    };

    let card = card_from(raw);
    cache::put(&key, &card, 6.hours()).await?;

    Ok(Some(card))
}

async fn newest_set() -> laravel::Result<NewestSet> {
    cache::remember("tcgdex:newest-set", 1.hour(), async || {
        let sets: Vec<RawSetSummary> = client::get(format!("{BASE_URL}/sets"))
            .query(json!({
                "sort:field": "releaseDate",
                "sort:order": "DESC",
                "pagination:itemsPerPage": 5,
            }))
            .ensure_successful()
            .await?
            .json()?;

        for summary in sets {
            let set: RawSet = client::get(format!("{BASE_URL}/sets/{{id}}"))
                .url_parameters([("id", &summary.id)])
                .ensure_successful()
                .await?
                .json()?;

            if !set.cards.is_empty() {
                return Ok(NewestSet {
                    name: set.name,
                    release_date: set.release_date,
                    cards: set.cards,
                });
            }
        }

        Err(laravel::abort_with(
            502,
            "Nenhuma coleção de cartas está disponível agora.",
        ))
    })
    .await
}

async fn request_card(id: &str) -> Result<RawCard, Error> {
    client::get(format!("{BASE_URL}/cards/{{id}}"))
        .url_parameters([("id", id)])
        .ensure_successful()
        .await?
        .json()
}

fn card_from(raw: RawCard) -> Card {
    let price_usd = raw.pricing.as_ref().and_then(tcgplayer_price);
    let price_eur = raw.pricing.as_ref().and_then(cardmarket_price);
    let price_updated = raw.pricing.as_ref().and_then(price_updated);
    let image = image_url(raw.image.as_deref());
    let set_name = raw.set.as_ref().map(|set| set.name.clone()).unwrap_or_default();
    let set_id = raw.set.as_ref().map(|set| set.id.clone()).unwrap_or_default();

    Card {
        id: raw.id,
        name: raw.name,
        image,
        set_name,
        set_id,
        rarity: raw.rarity,
        category: raw.category,
        hp: raw.hp,
        types: raw.types.unwrap_or_default(),
        price_usd,
        price_eur,
        price_updated,
    }
}

fn image_url(base: Option<&str>) -> String {
    base.map(|base| format!("{}/high.webp", base.trim_end_matches('/')))
        .unwrap_or_default()
}

fn tcgplayer_price(pricing: &Value) -> Option<f64> {
    let tcgplayer = pricing.get("tcgplayer")?.as_object()?;
    let preferred = [
        "holofoil",
        "normal",
        "reverse-holofoil",
        "1st-edition-holofoil",
        "unlimited-holofoil",
        "1st-edition",
    ];

    for variant in preferred {
        if let Some(price) = tcgplayer.get(variant).and_then(variant_price) {
            return Some(price);
        }
    }

    tcgplayer.values().find_map(variant_price)
}

fn variant_price(variant: &Value) -> Option<f64> {
    variant
        .get("marketPrice")
        .and_then(Value::as_f64)
        .or_else(|| variant.get("midPrice").and_then(Value::as_f64))
        .filter(|price| *price > 0.0)
}

fn cardmarket_price(pricing: &Value) -> Option<f64> {
    let cardmarket = pricing.get("cardmarket")?;

    ["trend", "avg", "avg30"]
        .iter()
        .find_map(|key| cardmarket.get(key).and_then(Value::as_f64))
        .filter(|price| *price > 0.0)
}

fn price_updated(pricing: &Value) -> Option<String> {
    pricing
        .get("tcgplayer")
        .and_then(|tcgplayer| tcgplayer.get("updated"))
        .or_else(|| {
            pricing
                .get("cardmarket")
                .and_then(|cardmarket| cardmarket.get("updated"))
        })
        .and_then(Value::as_str)
        .map(|value| value.to_string())
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct NewestSet {
    name: String,
    release_date: Option<String>,
    cards: Vec<RawCardStub>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct RawCardStub {
    id: String,
    image: Option<String>,
}

#[derive(Debug, Deserialize)]
struct RawSetSummary {
    id: String,
}

#[derive(Debug, Deserialize)]
struct RawSet {
    name: String,
    #[serde(rename = "releaseDate")]
    release_date: Option<String>,
    cards: Vec<RawCardStub>,
}

#[derive(Debug, Deserialize)]
struct RawCard {
    id: String,
    name: String,
    image: Option<String>,
    rarity: Option<String>,
    category: Option<String>,
    hp: Option<u32>,
    types: Option<Vec<String>>,
    set: Option<RawCardSet>,
    pricing: Option<Value>,
}

#[derive(Debug, Deserialize)]
struct RawCardSet {
    id: String,
    name: String,
}
