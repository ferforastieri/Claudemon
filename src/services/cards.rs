use std::collections::{BTreeMap, HashMap};

use crate::sqlx::types::Json;
use crate::sqlx::{PgPool, Row};

use crate::error::AppResult;
use crate::types::{
    Card, CardDetail, CardListing, CardPricePoint, CardSetSummary, CardVariantDetail, CardVariantPrice,
};

pub const FEATURED_CARDS: [&str; 6] = ["base1-4", "base1-58", "base1-2", "base1-10", "base1-15", "base1-16"];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Domain {
    Tcg,
    Pocket,
}

impl Domain {
    pub fn from_param(value: &str) -> Self {
        if value.eq_ignore_ascii_case("pocket") {
            Self::Pocket
        } else {
            Self::Tcg
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Self::Tcg => "tcg",
            Self::Pocket => "pocket",
        }
    }
}

#[derive(Clone)]
struct CardRow {
    id: String,
    set_id: String,
    set_name: String,
    set_release_date: Option<String>,
    local_id: Option<String>,
    name: String,
    image: Option<String>,
    rarity: Option<String>,
    category: Option<String>,
    hp: Option<i32>,
    types: Vec<String>,
}

fn card_row(row: &crate::sqlx::postgres::PgRow) -> CardRow {
    let types: Json<Vec<String>> = row.get("types");
    CardRow {
        id: row.get("id"),
        set_id: row.get("set_id"),
        set_name: row.get("set_name"),
        set_release_date: row.get("set_release_date"),
        local_id: row.get("local_id"),
        name: row.get("name"),
        image: row.get("image"),
        rarity: row.get("rarity"),
        category: row.get("category"),
        hp: row.get("hp"),
        types: types.0,
    }
}

pub async fn listing(pool: &PgPool, domain: Domain, query: &str, page: u32, per_page: u32) -> AppResult<CardListing> {
    let query = query.trim();
    let page = page.max(1);
    let per_page = per_page.max(1);

    if query.is_empty() {
        let set = crate::sqlx::query(
            "SELECT id, name, release_date FROM card_sets
             WHERE domain = $1 AND release_date IS NOT NULL
             ORDER BY release_date DESC LIMIT 1",
        )
        .bind(domain.as_str())
        .fetch_optional(pool)
        .await?;
        let Some(set) = set else {
            return Ok(empty_listing(domain, page, per_page, None));
        };
        let set_id: String = set.get("id");
        let total: i64 = crate::sqlx::query_scalar("SELECT count(*) FROM cards WHERE set_id = $1")
            .bind(&set_id)
            .fetch_one(pool)
            .await?;
        let rows = crate::sqlx::query(
            "SELECT id, set_id, set_name, set_release_date, local_id, number, name, image, rarity, category, hp, types
             FROM cards WHERE set_id = $1
             ORDER BY number, local_id
             LIMIT $2 OFFSET $3",
        )
        .bind(&set_id)
        .bind(i64::from(per_page))
        .bind(i64::from(page - 1) * i64::from(per_page))
        .fetch_all(pool)
        .await?;
        let rows: Vec<CardRow> = rows.iter().map(card_row).collect();
        let items = cards_from(pool, rows).await?;
        let total = total as u32;
        let total_pages = total.div_ceil(per_page);
        return Ok(CardListing {
            items,
            page,
            per_page,
            total: Some(total),
            total_pages: Some(total_pages),
            has_previous: page > 1,
            has_next: page < total_pages,
            set_name: Some(set.get("name")),
            set_release_date: set.get("release_date"),
            query: None,
            domain: domain.as_str().to_string(),
        });
    }

    let pattern = format!("%{}%", query.to_lowercase());
    let total: i64 = crate::sqlx::query_scalar("SELECT count(*) FROM cards WHERE domain = $1 AND name ILIKE $2")
        .bind(domain.as_str())
        .bind(&pattern)
        .fetch_one(pool)
        .await?;
    let rows = crate::sqlx::query(
        "SELECT id, set_id, set_name, set_release_date, local_id, number, name, image, rarity, category, hp, types
         FROM cards WHERE domain = $1 AND name ILIKE $2
         ORDER BY set_release_date DESC, number
         LIMIT $3 OFFSET $4",
    )
    .bind(domain.as_str())
    .bind(&pattern)
    .bind(i64::from(per_page))
    .bind(i64::from(page - 1) * i64::from(per_page))
    .fetch_all(pool)
    .await?;
    let rows: Vec<CardRow> = rows.iter().map(card_row).collect();
    let items = cards_from(pool, rows).await?;
    let total = total as u32;
    let total_pages = total.div_ceil(per_page);
    Ok(CardListing {
        items,
        page,
        per_page,
        total: Some(total),
        total_pages: Some(total_pages),
        has_previous: page > 1,
        has_next: page < total_pages,
        set_name: None,
        set_release_date: None,
        query: Some(query.to_string()),
        domain: domain.as_str().to_string(),
    })
}

fn empty_listing(domain: Domain, page: u32, per_page: u32, set_name: Option<String>) -> CardListing {
    CardListing {
        items: Vec::new(),
        page,
        per_page,
        total: Some(0),
        total_pages: Some(0),
        has_previous: page > 1,
        has_next: false,
        set_name,
        set_release_date: None,
        query: None,
        domain: domain.as_str().to_string(),
    }
}

struct PriceRow {
    card_id: String,
    variant_id: i64,
    source: String,
    currency: String,
    amount: f64,
    observed_on: String,
}

async fn price_rows(pool: &PgPool, card_ids: &[String]) -> AppResult<Vec<PriceRow>> {
    if card_ids.is_empty() {
        return Ok(Vec::new());
    }
    let rows = crate::sqlx::query(
        "SELECT card_id, variant_id, source, currency, amount, observed_on
         FROM card_prices WHERE card_id = ANY($1)",
    )
    .bind(card_ids)
    .fetch_all(pool)
    .await?;
    Ok(rows
        .into_iter()
        .map(|row| PriceRow {
            card_id: row.get("card_id"),
            variant_id: row.get("variant_id"),
            source: row.get("source"),
            currency: row.get("currency"),
            amount: row.get("amount"),
            observed_on: row.get("observed_on"),
        })
        .collect())
}

fn better_price(candidate: &PriceRow, current: &PriceRow) -> bool {
    candidate.observed_on > current.observed_on
        || (candidate.observed_on == current.observed_on && candidate.amount > current.amount)
}

async fn cards_from(pool: &PgPool, rows: Vec<CardRow>) -> AppResult<Vec<Card>> {
    if rows.is_empty() {
        return Ok(Vec::new());
    }
    let ids: Vec<String> = rows.iter().map(|card| card.id.clone()).collect();
    let prices = price_rows(pool, &ids).await?;
    let mut latest: HashMap<(String, String), PriceRow> = HashMap::new();
    for price in prices {
        let key = (price.card_id.clone(), price.currency.clone());
        let replace = latest.get(&key).is_none_or(|current| better_price(&price, current));
        if replace {
            latest.insert(key, price);
        }
    }
    Ok(rows
        .into_iter()
        .map(|card| {
            let usd = latest.get(&(card.id.clone(), "USD".to_string()));
            let eur = latest.get(&(card.id.clone(), "EUR".to_string()));
            let price_updated = [usd, eur]
                .into_iter()
                .flatten()
                .map(|price| price.observed_on.clone())
                .max();
            Card {
                id: card.id,
                name: card.name,
                image: card.image,
                set_name: card.set_name,
                set_id: card.set_id,
                rarity: card.rarity,
                category: card.category,
                hp: card.hp.map(|hp| hp as u32),
                types: card.types,
                price_usd: usd.map(|price| price.amount),
                price_eur: eur.map(|price| price.amount),
                price_updated,
            }
        })
        .collect())
}

pub async fn detail(pool: &PgPool, id: &str) -> AppResult<Option<CardDetail>> {
    let row = crate::sqlx::query(
        "SELECT id, set_id, set_name, set_release_date, local_id, number, name, image, rarity, category, hp, types
         FROM cards WHERE id = $1",
    )
    .bind(id)
    .fetch_optional(pool)
    .await?;
    let Some(row) = row else {
        return Ok(None);
    };
    let card = card_row(&row);

    let variant_rows = crate::sqlx::query(
        "SELECT id, variant_key, kind, subtype, size, stamp FROM card_variants
         WHERE card_id = $1 AND active = true ORDER BY id",
    )
    .bind(id)
    .fetch_all(pool)
    .await?;
    let prices = price_rows(pool, &[id.to_string()]).await?;

    let mut latest: HashMap<(i64, String), &PriceRow> = HashMap::new();
    for price in &prices {
        let key = (price.variant_id, price.currency.clone());
        let replace = latest.get(&key).is_none_or(|current| better_price(price, current));
        if replace {
            latest.insert(key, price);
        }
    }

    let variants: Vec<CardVariantDetail> = variant_rows
        .into_iter()
        .map(|row| {
            let variant_id: i64 = row.get("id");
            let prices = ["USD", "EUR"]
                .iter()
                .filter_map(|currency| {
                    latest
                        .get(&(variant_id, (*currency).to_string()))
                        .map(|price| CardVariantPrice {
                            source: price.source.clone(),
                            currency: price.currency.clone(),
                            amount: price.amount,
                            observed_on: price.observed_on.clone(),
                        })
                })
                .collect();
            CardVariantDetail {
                key: row.get("variant_key"),
                kind: row.get("kind"),
                subtype: row.get("subtype"),
                size: row.get("size"),
                stamp: row.get("stamp"),
                prices,
            }
        })
        .collect();

    let mut by_day: BTreeMap<String, (Option<f64>, Option<f64>)> = BTreeMap::new();
    for price in &prices {
        let entry = by_day.entry(price.observed_on.clone()).or_default();
        match price.currency.as_str() {
            "USD" => entry.0 = Some(entry.0.map_or(price.amount, |amount| amount.max(price.amount))),
            "EUR" => entry.1 = Some(entry.1.map_or(price.amount, |amount| amount.max(price.amount))),
            _ => {}
        }
    }
    let usd_history = by_day
        .iter()
        .filter_map(|(day, (usd, _))| {
            usd.map(|amount| CardPricePoint {
                observed_on: day.clone(),
                amount,
            })
        })
        .collect();
    let eur_history = by_day
        .iter()
        .filter_map(|(day, (_, eur))| {
            eur.map(|amount| CardPricePoint {
                observed_on: day.clone(),
                amount,
            })
        })
        .collect();

    let related_rows = crate::sqlx::query(
        "SELECT id, set_id, set_name, set_release_date, local_id, number, name, image, rarity, category, hp, types
         FROM cards WHERE set_id = $1 AND id <> $2 ORDER BY number LIMIT 4",
    )
    .bind(&card.set_id)
    .bind(id)
    .fetch_all(pool)
    .await?;
    let related = cards_from(pool, related_rows.iter().map(card_row).collect()).await?;

    let best = |currency: &str| -> Option<&PriceRow> {
        prices
            .iter()
            .filter(|price| price.currency == currency)
            .max_by(|left, right| {
                left.observed_on
                    .cmp(&right.observed_on)
                    .then(left.amount.total_cmp(&right.amount))
            })
    };
    let usd = best("USD");
    let eur = best("EUR");
    let price_updated = [usd, eur]
        .into_iter()
        .flatten()
        .map(|price| price.observed_on.clone())
        .max();

    Ok(Some(CardDetail {
        id: card.id,
        name: card.name,
        image: card.image,
        set_name: card.set_name,
        set_id: card.set_id,
        set_release_date: card.set_release_date,
        local_id: card.local_id,
        rarity: card.rarity,
        category: card.category,
        hp: card.hp.map(|hp| hp as u32),
        types: card.types,
        price_usd: usd.map(|price| price.amount),
        price_eur: eur.map(|price| price.amount),
        price_updated,
        variants,
        usd_history,
        eur_history,
        related,
    }))
}

pub async fn featured(pool: &PgPool) -> AppResult<Vec<Card>> {
    let rows = crate::sqlx::query(
        "SELECT id, set_id, set_name, set_release_date, local_id, number, name, image, rarity, category, hp, types
         FROM cards WHERE id = ANY($1)",
    )
    .bind(&FEATURED_CARDS[..])
    .fetch_all(pool)
    .await?;
    if rows.is_empty() {
        return Ok(Vec::new());
    }
    let mut cards = cards_from(pool, rows.iter().map(card_row).collect()).await?;
    let mut by_id: HashMap<String, Card> = cards.drain(..).map(|card| (card.id.clone(), card)).collect();
    Ok(FEATURED_CARDS.iter().filter_map(|id| by_id.remove(*id)).collect())
}

pub async fn sets(pool: &PgPool, domain: Domain) -> AppResult<Vec<CardSetSummary>> {
    let rows = crate::sqlx::query(
        "SELECT s.id, s.domain, s.name, s.release_date, s.logo,
                count(c.id) AS card_count,
                COALESCE(s.card_count_total, s.card_count_official, count(c.id)) AS total
         FROM card_sets s
         LEFT JOIN cards c ON c.set_id = s.id
         WHERE s.domain = $1
         GROUP BY s.id, s.domain, s.name, s.release_date, s.logo, s.card_count_total, s.card_count_official
         ORDER BY s.release_date DESC NULLS LAST, s.name",
    )
    .bind(domain.as_str())
    .fetch_all(pool)
    .await?;
    Ok(rows
        .into_iter()
        .map(|row| CardSetSummary {
            id: row.get("id"),
            domain: row.get("domain"),
            name: row.get("name"),
            release_date: row.get("release_date"),
            logo: row.get::<Option<String>, _>("logo").map(|url| {
                if url.ends_with("/logo") {
                    format!("{url}.webp")
                } else {
                    url
                }
            }),
            card_count: row.get("card_count"),
            total: row.get("total"),
        })
        .collect())
}

pub async fn set_listing(
    pool: &PgPool,
    domain: Domain,
    set_id: &str,
    page: u32,
    per_page: u32,
) -> AppResult<CardListing> {
    let page = page.max(1);
    let per_page = per_page.max(1);
    let set = crate::sqlx::query("SELECT id, name, release_date FROM card_sets WHERE id = $1 AND domain = $2")
        .bind(set_id)
        .bind(domain.as_str())
        .fetch_optional(pool)
        .await?;
    let Some(set) = set else {
        return Ok(empty_listing(domain, page, per_page, None));
    };
    let total: i64 = crate::sqlx::query_scalar("SELECT count(*) FROM cards WHERE set_id = $1")
        .bind(set_id)
        .fetch_one(pool)
        .await?;
    let rows = crate::sqlx::query(
        "SELECT id, set_id, set_name, set_release_date, local_id, number, name, image, rarity, category, hp, types
         FROM cards WHERE set_id = $1
         ORDER BY number, local_id
         LIMIT $2 OFFSET $3",
    )
    .bind(set_id)
    .bind(i64::from(per_page))
    .bind(i64::from(page - 1) * i64::from(per_page))
    .fetch_all(pool)
    .await?;
    let items = cards_from(pool, rows.iter().map(card_row).collect()).await?;
    let total = total as u32;
    let total_pages = total.div_ceil(per_page);
    Ok(CardListing {
        items,
        page,
        per_page,
        total: Some(total),
        total_pages: Some(total_pages),
        has_previous: page > 1,
        has_next: page < total_pages,
        set_name: Some(set.get("name")),
        set_release_date: set.get("release_date"),
        query: None,
        domain: domain.as_str().to_string(),
    })
}

pub async fn by_name(pool: &PgPool, name: &str) -> AppResult<Vec<Card>> {
    let rows = crate::sqlx::query(
        "SELECT id, set_id, set_name, set_release_date, local_id, number, name, image, rarity, category, hp, types
         FROM cards WHERE lower(name) = lower($1)
         ORDER BY set_release_date DESC NULLS LAST, number
         LIMIT 12",
    )
    .bind(name.trim())
    .fetch_all(pool)
    .await?;
    cards_from(pool, rows.iter().map(card_row).collect()).await
}

pub async fn previews_for_names(pool: &PgPool, names: &[String]) -> AppResult<HashMap<String, Card>> {
    if names.is_empty() {
        return Ok(HashMap::new());
    }
    let lowered: Vec<String> = names.iter().map(|name| name.trim().to_lowercase()).collect();
    let rows = crate::sqlx::query(
        "SELECT DISTINCT ON (lower(name))
                id, set_id, set_name, set_release_date, local_id, number, name, image, rarity, category, hp, types
         FROM cards
         WHERE lower(name) = ANY($1)
         ORDER BY lower(name), (image IS NULL), set_release_date DESC NULLS LAST, number",
    )
    .bind(&lowered)
    .fetch_all(pool)
    .await?;
    let cards = cards_from(pool, rows.iter().map(card_row).collect()).await?;
    Ok(cards
        .into_iter()
        .map(|card| (card.name.trim().to_lowercase(), card))
        .collect())
}
