use laravel::model::model;
use laravel::time::Timestamp;

#[model]
pub struct CompetitiveSnapshot {
    pub id: i64,
    pub generation: String,
    pub format: String,
    pub month: String,
    pub rating: String,
    pub cutoff: f64,
    pub battles: i64,
    pub source_url: String,
    pub checksum: String,
    pub fetched_at: Timestamp,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

#[model(table = "competitive_usage")]
pub struct CompetitiveUsage {
    pub id: i64,
    pub snapshot_id: i64,
    pub pokemon_name: String,
    pub rank: i32,
    pub usage: f64,
    pub raw_count: i64,
}

#[model]
pub struct CompetitiveEntry {
    pub id: i64,
    pub usage_id: i64,
    pub kind: String,
    pub name: String,
    pub percent: f64,
    pub sort_order: i32,
}
