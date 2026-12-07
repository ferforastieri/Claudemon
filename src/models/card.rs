use laravel::model::model;
use laravel::time::Timestamp;

#[model(table = "card_sets")]
pub struct CardSet {
    pub id: String,
    pub domain: String,
    pub name: String,
    pub series_id: Option<String>,
    pub release_date: Option<String>,
    pub logo: Option<String>,
    pub card_count_official: Option<i32>,
    pub card_count_total: Option<i32>,
    pub source: String,
    pub source_updated_at: Timestamp,
    pub content_hash: String,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

#[model]
pub struct Card {
    pub id: String,
    pub set_id: String,
    pub set_name: String,
    pub set_release_date: Option<String>,
    pub domain: String,
    pub local_id: Option<String>,
    pub number: Option<i32>,
    pub name: String,
    pub image: Option<String>,
    pub rarity: Option<String>,
    pub category: Option<String>,
    pub hp: Option<i32>,
    pub types: serde_json::Value,
    pub source: String,
    pub source_updated_at: Timestamp,
    pub content_hash: String,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

#[model]
pub struct CardVariant {
    pub id: i64,
    pub card_id: String,
    pub variant_key: String,
    pub source_variant_id: Option<String>,
    pub kind: Option<String>,
    pub subtype: Option<String>,
    pub size: Option<String>,
    pub stamp: Option<String>,
    pub active: bool,
}

#[model]
pub struct CardPrice {
    pub id: i64,
    pub card_id: String,
    pub variant_id: i64,
    pub source: String,
    pub currency: String,
    pub amount: f64,
    pub observed_on: String,
    pub source_updated: Option<String>,
}

#[model]
pub struct CardSyncRun {
    pub id: i64,
    pub domain: String,
    pub status: String,
    pub started_at: Timestamp,
    pub finished_at: Option<Timestamp>,
    pub sets_created: i32,
    pub sets_updated: i32,
    pub cards_created: i32,
    pub cards_updated: i32,
    pub cards_skipped: i32,
    pub snapshots_created: i32,
    pub failed_count: i32,
    pub error: Option<String>,
}
