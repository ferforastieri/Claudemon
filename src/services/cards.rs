use std::collections::{BTreeMap, HashMap};

use serde::Serialize;

use crate::models::{Card as CardRow, CardPrice, CardSet, CardVariant};

pub use crate::services::tcgdex::Domain;

const FEATURED_CARDS: [&str; 6] = ["base1-4", "base1-58", "base1-2", "base1-10", "base1-15", "base1-16"];

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Card {
    pub id: String,
    pub name: String,
    pub image: Option<String>,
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

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CardPricePoint {
    pub observed_on: String,
    pub amount: f64,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CardVariantPrice {
    pub source: String,
    pub currency: String,
    pub amount: f64,
    pub observed_on: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CardVariantDetail {
    pub key: String,
    pub kind: Option<String>,
    pub subtype: Option<String>,
    pub size: Option<String>,
    pub stamp: Option<String>,
    pub prices: Vec<CardVariantPrice>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CardDetail {
    pub id: String,
    pub name: String,
    pub image: Option<String>,
    pub set_name: String,
    pub set_id: String,
    pub set_release_date: Option<String>,
    pub local_id: Option<String>,
    pub rarity: Option<String>,
    pub category: Option<String>,
    pub hp: Option<u32>,
    pub types: Vec<String>,
    pub price_usd: Option<f64>,
    pub price_eur: Option<f64>,
    pub price_updated: Option<String>,
    pub variants: Vec<CardVariantDetail>,
    pub usd_history: Vec<CardPricePoint>,
    pub eur_history: Vec<CardPricePoint>,
    pub related: Vec<Card>,
}

#[derive(Debug, Clone, Serialize)]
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
    pub domain: String,
}

pub async fn listing(domain: Domain, query: &str, page: u32, per_page: u32) -> laravel::Result<CardListing> {
    let query = query.trim();
    let page = page.max(1);
    let per_page = per_page.max(1);

    if query.is_empty() {
        let set = CardSet::query()
            .filter(CardSet::domain.eq(domain.as_str()))
            .filter(CardSet::release_date.is_not_null())
            .order_by(CardSet::release_date.desc())
            .first()
            .await?;

        let Some(set) = set else {
            return Ok(empty_listing(domain, page, per_page, None));
        };

        let total = CardRow::query().filter(CardRow::set_id.eq(&set.id)).count().await?;
        let rows = CardRow::query()
            .filter(CardRow::set_id.eq(&set.id))
            .order_by(CardRow::number)
            .order_by(CardRow::local_id)
            .for_page(page as u64, per_page as u64)
            .get()
            .await?;
        let items = cards_from(rows).await?;

        return Ok(CardListing {
            items,
            page,
            per_page,
            total: Some(total as u32),
            total_pages: Some((total as u32).div_ceil(per_page)),
            has_previous: page > 1,
            has_next: page < (total as u32).div_ceil(per_page),
            set_name: Some(set.name),
            set_release_date: set.release_date,
            query: None,
            domain: domain.as_str().to_string(),
        });
    }

    let needle = query.to_lowercase();
    let builder = CardRow::query()
        .filter(CardRow::domain.eq(domain.as_str()))
        .filter(CardRow::name.contains(&needle));
    let total = builder.clone().count().await?;
    let rows = builder
        .order_by(CardRow::set_release_date.desc())
        .order_by(CardRow::number)
        .for_page(page as u64, per_page as u64)
        .get()
        .await?;
    let items = cards_from(rows).await?;
    let total = total as u32;

    Ok(CardListing {
        items,
        page,
        per_page,
        total: Some(total),
        total_pages: Some(total.div_ceil(per_page)),
        has_previous: page > 1,
        has_next: page < total.div_ceil(per_page),
        set_name: None,
        set_release_date: None,
        query: Some(query.to_string()),
        domain: domain.as_str().to_string(),
    })
}

pub async fn detail(id: &str) -> laravel::Result<Option<CardDetail>> {
    let card = CardRow::query().filter(CardRow::id.eq(id)).first().await?;

    let Some(card) = card else {
        return Ok(None);
    };

    let variant_rows = CardVariant::query()
        .filter(CardVariant::card_id.eq(id))
        .filter(CardVariant::active.eq(true))
        .order_by(CardVariant::id)
        .get()
        .await?;
    let prices = CardPrice::query().filter(CardPrice::card_id.eq(id)).get().await?;

    let mut latest: HashMap<(i64, String), &CardPrice> = HashMap::new();
    for price in &prices {
        let key = (price.variant_id, price.currency.clone());
        let better = match latest.get(&key) {
            None => true,
            Some(current) => {
                price.observed_on > current.observed_on
                    || (price.observed_on == current.observed_on && price.amount > current.amount)
            }
        };

        if better {
            latest.insert(key, price);
        }
    }

    let variants = variant_rows
        .into_iter()
        .map(|variant| {
            let prices = ["USD", "EUR"]
                .iter()
                .filter_map(|currency| {
                    latest
                        .get(&(variant.id, (*currency).to_string()))
                        .map(|price| CardVariantPrice {
                            source: price.source.clone(),
                            currency: price.currency.clone(),
                            amount: price.amount,
                            observed_on: price.observed_on.clone(),
                        })
                })
                .collect();

            CardVariantDetail {
                key: variant.variant_key,
                kind: variant.kind,
                subtype: variant.subtype,
                size: variant.size,
                stamp: variant.stamp,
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
        .filter_map(|(observed_on, (usd, _))| {
            usd.map(|amount| CardPricePoint {
                observed_on: observed_on.clone(),
                amount,
            })
        })
        .collect();
    let eur_history = by_day
        .iter()
        .filter_map(|(observed_on, (_, eur))| {
            eur.map(|amount| CardPricePoint {
                observed_on: observed_on.clone(),
                amount,
            })
        })
        .collect();

    let related_rows = CardRow::query()
        .filter(CardRow::set_id.eq(&card.set_id))
        .filter(CardRow::id.ne(card.id.clone()))
        .order_by(CardRow::number)
        .limit(4)
        .get()
        .await?;
    let related = cards_from(related_rows).await?;

    let usd = best_price(&prices, "USD");
    let eur = best_price(&prices, "EUR");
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
        types: card
            .types
            .as_array()
            .map(|types| {
                types
                    .iter()
                    .filter_map(|value| value.as_str().map(str::to_string))
                    .collect()
            })
            .unwrap_or_default(),
        price_usd: usd.map(|price| price.amount),
        price_eur: eur.map(|price| price.amount),
        price_updated,
        variants,
        usd_history,
        eur_history,
        related,
    }))
}

fn best_price<'a>(prices: &'a [CardPrice], currency: &str) -> Option<&'a CardPrice> {
    prices
        .iter()
        .filter(|price| price.currency == currency)
        .max_by(|left, right| {
            left.observed_on
                .cmp(&right.observed_on)
                .then(left.amount.total_cmp(&right.amount))
        })
}

pub async fn featured() -> laravel::Result<Vec<Card>> {
    let rows = CardRow::query()
        .filter(CardRow::id.is_in(FEATURED_CARDS.map(str::to_string).to_vec()))
        .get()
        .await?;

    if rows.is_empty() {
        return Ok(Vec::new());
    }

    let mut cards = cards_from(rows).await?;
    let mut by_id: HashMap<String, Card> = cards.drain(..).map(|card| (card.id.clone(), card)).collect();

    Ok(FEATURED_CARDS.iter().filter_map(|id| by_id.remove(*id)).collect())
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

async fn cards_from(rows: Vec<CardRow>) -> laravel::Result<Vec<Card>> {
    if rows.is_empty() {
        return Ok(Vec::new());
    }

    let ids: Vec<String> = rows.iter().map(|card| card.id.clone()).collect();
    let mut prices: HashMap<(String, String), CardPrice> = HashMap::new();

    for price in CardPrice::query()
        .filter(CardPrice::card_id.is_in(ids.clone()))
        .get()
        .await?
    {
        let key = (price.card_id.clone(), price.currency.clone());
        let better = match prices.get(&key) {
            None => true,
            Some(current) => {
                price.observed_on > current.observed_on
                    || (price.observed_on == current.observed_on && price.amount > current.amount)
            }
        };

        if better {
            prices.insert(key, price);
        }
    }

    Ok(rows
        .into_iter()
        .map(|card| {
            let usd = prices.get(&(card.id.clone(), "USD".to_string()));
            let eur = prices.get(&(card.id.clone(), "EUR".to_string()));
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
                types: card
                    .types
                    .as_array()
                    .map(|types| {
                        types
                            .iter()
                            .filter_map(|value| value.as_str().map(str::to_string))
                            .collect()
                    })
                    .unwrap_or_default(),
                price_usd: usd.map(|price| price.amount),
                price_eur: eur.map(|price| price.amount),
                price_updated,
            }
        })
        .collect())
}
