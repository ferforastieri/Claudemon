use laravel::model::model;
use laravel::time::Timestamp;

#[model]
pub struct Pokemon {
    pub id: i64,
    pub name: String,
    pub image: String,
    pub shiny_image: Option<String>,
    pub height_m: f64,
    pub weight_kg: f64,
    pub base_experience: Option<i32>,
    pub source: String,
    pub source_updated_at: Timestamp,
    pub content_hash: String,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

#[model]
pub struct PokemonSpecies {
    pub id: i64,
    pub pokemon_id: i64,
    pub genus: Option<String>,
    pub flavor_text: Option<String>,
}

#[model(table = "types")]
pub struct ElementType {
    pub id: i64,
    pub name: String,
}

#[model]
pub struct Ability {
    pub id: i64,
    pub name: String,
}

#[model]
pub struct Stat {
    pub id: i64,
    pub name: String,
}

#[model]
pub struct PokemonType {
    pub id: i64,
    pub pokemon_id: i64,
    pub type_id: i64,
    pub slot: i32,
}

#[model]
pub struct PokemonAbility {
    pub id: i64,
    pub pokemon_id: i64,
    pub ability_id: i64,
    pub is_hidden: bool,
    pub slot: i32,
}

#[model]
pub struct PokemonStat {
    pub id: i64,
    pub pokemon_id: i64,
    pub stat_id: i64,
    pub value: i32,
    pub sort_order: i32,
}

#[model]
pub struct PokemonSyncRun {
    pub id: i64,
    pub source: String,
    pub status: String,
    pub started_at: Timestamp,
    pub finished_at: Option<Timestamp>,
    pub created_count: i32,
    pub updated_count: i32,
    pub skipped_count: i32,
    pub failed_count: i32,
    pub error: Option<String>,
}
