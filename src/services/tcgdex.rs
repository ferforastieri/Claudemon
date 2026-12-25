use std::collections::HashSet;

use serde::Deserialize;
use serde::de::DeserializeOwned;
use serde_json::Value;

use crate::error::AppResult;
use crate::services::http::{self, HttpFailure};

const BASE_URL: &str = "https://api.tcgdex.net/v2/en";
const POCKET_SERIES: &str = "tcgp";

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

#[derive(Debug, Clone)]
pub struct SetSummary {
    pub id: String,
    pub name: String,
    pub logo: Option<String>,
}

#[derive(Debug, Clone)]
pub struct SetDetail {
    pub id: String,
    pub name: String,
    pub series_id: Option<String>,
    pub release_date: Option<String>,
    pub logo: Option<String>,
    pub abbreviation: Option<String>,
    pub card_count_official: Option<u32>,
    pub card_count_total: Option<u32>,
    pub cards: Vec<CardStub>,
}

#[derive(Debug, Clone)]
pub struct CardStub {
    pub id: String,
    pub local_id: Option<String>,
}

#[derive(Debug, Clone)]
pub struct CardDetail {
    pub id: String,
    pub set_id: String,
    pub set_name: String,
    pub local_id: Option<String>,
    pub name: String,
    pub image: Option<String>,
    pub rarity: Option<String>,
    pub category: Option<String>,
    pub hp: Option<u32>,
    pub types: Vec<String>,
    pub variants: Vec<VariantDetail>,
}

#[derive(Debug, Clone)]
pub struct VariantDetail {
    pub key: String,
    pub source_id: Option<String>,
    pub kind: Option<String>,
    pub subtype: Option<String>,
    pub size: Option<String>,
    pub stamp: Option<String>,
    pub prices: Vec<PriceQuote>,
}

#[derive(Debug, Clone)]
pub struct PriceQuote {
    pub source: &'static str,
    pub currency: &'static str,
    pub amount: f64,
    pub updated: Option<String>,
}

pub async fn sets(domain: Domain) -> AppResult<Vec<SetSummary>> {
    let pocket = pocket_sets().await?;

    if domain == Domain::Pocket {
        return Ok(pocket);
    }

    let pocket_ids: HashSet<String> = pocket.into_iter().map(|set| set.id).collect();
    let sets: Vec<RawSetSummary> = request("/sets").await?;

    Ok(sets
        .into_iter()
        .filter(|set| !pocket_ids.contains(&set.id))
        .map(|set| SetSummary {
            id: set.id,
            name: set.name,
            logo: set.logo,
        })
        .collect())
}

pub async fn set_detail(id: &str) -> AppResult<SetDetail> {
    let raw: RawSet = request_with_id("/sets/{id}", id).await?;
    let counts = raw.card_count.unwrap_or_default();

    Ok(SetDetail {
        id: raw.id,
        name: raw.name,
        series_id: raw.serie.map(|series| series.id),
        release_date: raw.release_date,
        logo: raw.logo,
        abbreviation: set_abbreviation(raw.abbreviation),
        card_count_official: counts.official,
        card_count_total: counts.total,
        cards: raw
            .cards
            .into_iter()
            .map(|card| CardStub {
                id: card.id,
                local_id: card.local_id,
            })
            .collect(),
    })
}

pub async fn card_detail(id: &str) -> AppResult<Option<CardDetail>> {
    let raw = match request_with_id::<RawCard>("/cards/{id}", id).await {
        Ok(raw) => raw,
        Err(HttpFailure::Status(404)) => return Ok(None),
        Err(error) => return Err(error.into()),
    };

    let set_id = raw.set.as_ref().map(|set| set.id.clone()).unwrap_or_default();
    let set_name = raw.set.as_ref().map(|set| set.name.clone()).unwrap_or_default();
    let variants = variants_from(&raw);

    Ok(Some(CardDetail {
        id: raw.id,
        set_id,
        set_name,
        local_id: raw.local_id,
        name: raw.name,
        image: raw.image.as_deref().map(image_url),
        rarity: raw.rarity,
        category: raw.category,
        hp: raw.hp,
        types: raw.types.unwrap_or_default(),
        variants,
    }))
}

async fn pocket_sets() -> AppResult<Vec<SetSummary>> {
    let series: RawSeries = request(&format!("/series/{POCKET_SERIES}")).await?;

    Ok(series
        .sets
        .into_iter()
        .map(|set| SetSummary {
            id: set.id,
            name: set.name,
            logo: set.logo,
        })
        .collect())
}

async fn request<T: DeserializeOwned>(path: &str) -> Result<T, HttpFailure> {
    http::get_json(&format!("{BASE_URL}{path}")).await
}

async fn request_with_id<T: DeserializeOwned>(path: &str, id: &str) -> Result<T, HttpFailure> {
    let path = path.replace("{id}", id);
    http::get_json(&format!("{BASE_URL}{path}")).await
}

fn image_url(base: &str) -> String {
    format!("{}/high.webp", base.trim_end_matches('/'))
}

fn variants_from(raw: &RawCard) -> Vec<VariantDetail> {
    if let Some(detailed) = raw.variants_detailed.as_ref().filter(|variants| !variants.is_empty()) {
        return detailed
            .iter()
            .enumerate()
            .map(|(index, variant)| {
                let source_id = variant
                    .variant_id
                    .clone()
                    .filter(|id| !id.is_empty() && id != "generated");
                let key = source_id.clone().unwrap_or_else(|| format!("generated-{index}"));
                let pricing = variant.pricing.as_ref().or(raw.pricing.as_ref());

                VariantDetail {
                    key,
                    source_id,
                    kind: variant.kind.clone(),
                    subtype: variant.subtype.clone(),
                    size: variant.size.clone(),
                    stamp: variant.stamp.as_ref().map(|stamp| stamp.join(",")),
                    prices: price_quotes(pricing, variant.kind.as_deref()),
                }
            })
            .collect();
    }

    let mut variants = Vec::new();
    if let Some(flags) = &raw.variants {
        let entries = [
            ("normal", flags.normal),
            ("holo", flags.holo),
            ("reverse", flags.reverse),
            ("firstEdition", flags.first_edition),
            ("promo", flags.w_promo),
        ];

        for (kind, present) in entries {
            if present {
                variants.push(VariantDetail {
                    key: kind.to_string(),
                    source_id: None,
                    kind: Some(kind.to_string()),
                    subtype: None,
                    size: None,
                    stamp: None,
                    prices: price_quotes(raw.pricing.as_ref(), Some(kind)),
                });
            }
        }
    }

    if variants.is_empty() {
        let prices = price_quotes(raw.pricing.as_ref(), None);
        if !prices.is_empty() {
            variants.push(VariantDetail {
                key: "default".to_string(),
                source_id: None,
                kind: None,
                subtype: None,
                size: None,
                stamp: None,
                prices,
            });
        }
    }

    variants
}

fn price_quotes(pricing: Option<&Value>, kind: Option<&str>) -> Vec<PriceQuote> {
    let Some(pricing) = pricing else {
        return Vec::new();
    };

    let mut quotes = Vec::new();

    if let Some(tcgplayer) = pricing.get("tcgplayer").and_then(Value::as_object)
        && let Some(amount) = tcgplayer_amount(tcgplayer, kind)
    {
        quotes.push(PriceQuote {
            source: "tcgplayer",
            currency: "USD",
            amount,
            updated: tcgplayer.get("updated").and_then(Value::as_str).map(str::to_string),
        });
    }

    if let Some(cardmarket) = pricing.get("cardmarket").and_then(Value::as_object)
        && let Some(amount) = cardmarket_amount(cardmarket, kind)
    {
        quotes.push(PriceQuote {
            source: "cardmarket",
            currency: "EUR",
            amount,
            updated: cardmarket.get("updated").and_then(Value::as_str).map(str::to_string),
        });
    }

    quotes
}

fn tcgplayer_amount(tcgplayer: &serde_json::Map<String, Value>, kind: Option<&str>) -> Option<f64> {
    for key in tcgplayer_keys(kind) {
        if let Some(price) = tcgplayer.get(key).and_then(variant_price) {
            return Some(price);
        }
    }

    tcgplayer
        .iter()
        .filter(|(key, _)| !matches!(key.as_str(), "updated" | "unit"))
        .find_map(|(_, value)| variant_price(value))
}

fn tcgplayer_keys(kind: Option<&str>) -> Vec<&'static str> {
    let kind = kind.unwrap_or_default().to_lowercase();

    if kind.contains("reverse") {
        vec!["reverse-holofoil", "reverseHolofoil"]
    } else if kind.contains("first") {
        vec!["1st-edition-holofoil", "1st-edition"]
    } else if kind.contains("holo") {
        vec!["holofoil", "holo"]
    } else if kind.contains("normal") {
        vec!["normal"]
    } else if kind.contains("promo") {
        vec!["promo"]
    } else {
        Vec::new()
    }
}

fn variant_price(value: &Value) -> Option<f64> {
    ["marketPrice", "midPrice", "lowPrice"]
        .iter()
        .find_map(|key| value.get(*key).and_then(Value::as_f64))
        .filter(|price| *price > 0.0)
}

fn cardmarket_amount(cardmarket: &serde_json::Map<String, Value>, kind: Option<&str>) -> Option<f64> {
    let kind = kind.unwrap_or_default().to_lowercase();
    let keys: &[&str] = if kind.contains("holo") {
        &["trend-holo", "avg-holo", "avg30-holo", "trend", "avg", "avg30"]
    } else {
        &["trend", "avg", "avg30", "trend-holo"]
    };

    for key in keys {
        if let Some(price) = cardmarket
            .get(*key)
            .and_then(Value::as_f64)
            .filter(|price| *price > 0.0)
        {
            return Some(price);
        }
    }

    cardmarket
        .iter()
        .filter(|(key, _)| !matches!(key.as_str(), "updated" | "unit" | "idProduct"))
        .find_map(|(_, value)| value.as_f64().filter(|price| *price > 0.0))
}

#[derive(Debug, Deserialize)]
struct RawSeries {
    sets: Vec<RawSetSummary>,
}

#[derive(Debug, Deserialize)]
struct RawSetSummary {
    id: String,
    name: String,
    logo: Option<String>,
}

#[derive(Debug, Deserialize)]
struct RawSet {
    id: String,
    name: String,
    #[serde(rename = "releaseDate")]
    release_date: Option<String>,
    logo: Option<String>,
    serie: Option<RawSeriesRef>,
    abbreviation: Option<RawSetAbbreviation>,
    #[serde(rename = "cardCount")]
    card_count: Option<RawCardCount>,
    cards: Vec<RawCardStub>,
}

#[derive(Debug, Deserialize)]
struct RawSetAbbreviation {
    official: Option<String>,
}

fn set_abbreviation(abbreviation: Option<RawSetAbbreviation>) -> Option<String> {
    abbreviation
        .and_then(|value| value.official)
        .map(|value| value.trim().to_string())
        .filter(|value| !value.is_empty())
}

#[derive(Debug, Deserialize)]
struct RawSeriesRef {
    id: String,
}

#[derive(Debug, Default, Deserialize)]
struct RawCardCount {
    official: Option<u32>,
    total: Option<u32>,
}

#[derive(Debug, Deserialize)]
struct RawCardStub {
    id: String,
    #[serde(rename = "localId")]
    local_id: Option<String>,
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
    #[serde(rename = "localId")]
    local_id: Option<String>,
    pricing: Option<Value>,
    variants: Option<RawVariants>,
    #[serde(rename = "variants_detailed")]
    variants_detailed: Option<Vec<RawVariantDetail>>,
}

#[derive(Debug, Deserialize)]
struct RawCardSet {
    id: String,
    name: String,
}

#[derive(Debug, Deserialize)]
struct RawVariants {
    #[serde(rename = "firstEdition")]
    first_edition: bool,
    holo: bool,
    normal: bool,
    reverse: bool,
    #[serde(rename = "wPromo")]
    w_promo: bool,
}

#[derive(Debug, Deserialize)]
struct RawVariantDetail {
    #[serde(rename = "type")]
    kind: Option<String>,
    subtype: Option<String>,
    size: Option<String>,
    stamp: Option<Vec<String>>,
    #[serde(rename = "variantId")]
    variant_id: Option<String>,
    pricing: Option<Value>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn raw_set_reads_official_abbreviation() {
        let raw: RawSet = serde_json::from_value(serde_json::json!({
            "id": "me06",
            "name": "Delta Reign",
            "abbreviation": { "official": " DLR " },
            "cards": []
        }))
        .expect("raw set");
        assert_eq!(set_abbreviation(raw.abbreviation).as_deref(), Some("DLR"));

        let pocket: RawSet = serde_json::from_value(serde_json::json!({
            "id": "A2a",
            "name": "Triumphant Light",
            "cards": []
        }))
        .expect("pocket set");
        assert_eq!(set_abbreviation(pocket.abbreviation), None);
    }
}
