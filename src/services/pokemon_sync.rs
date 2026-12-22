use std::collections::HashMap;
use std::hash::{DefaultHasher, Hash, Hasher};

use crate::sqlx::{PgPool, Row};

use crate::db::now_db;
use crate::error::{AppError, AppResult};
use crate::services::pokeapi::{self, PokemonDetail};

const SOURCE: &str = "pokeapi";

#[derive(Debug, Default)]
pub struct SyncSummary {
    pub created: u32,
    pub updated: u32,
    pub skipped: u32,
    pub failed: u32,
}

impl SyncSummary {
    fn status(&self) -> &'static str {
        if self.failed > 0 { "partial" } else { "succeeded" }
    }
}

enum Outcome {
    Created,
    Updated,
    Skipped,
}

pub async fn run(pool: &PgPool) -> AppResult<SyncSummary> {
    let run_id: i64 = crate::sqlx::query_scalar(
        "INSERT INTO pokemon_sync_runs (source, status, started_at, created_count, updated_count,
         skipped_count, failed_count)
         VALUES ($1, 'running', $2, 0, 0, 0, 0) RETURNING id",
    )
    .bind(SOURCE)
    .bind(now_db())
    .fetch_one(pool)
    .await?;
    match sync_all(pool).await {
        Ok(summary) => {
            crate::sqlx::query(
                "UPDATE pokemon_sync_runs SET status = $1, finished_at = $2, created_count = $3,
                 updated_count = $4, skipped_count = $5, failed_count = $6 WHERE id = $7",
            )
            .bind(summary.status())
            .bind(now_db())
            .bind(summary.created as i32)
            .bind(summary.updated as i32)
            .bind(summary.skipped as i32)
            .bind(summary.failed as i32)
            .bind(run_id)
            .execute(pool)
            .await?;
            Ok(summary)
        }
        Err(error) => {
            crate::sqlx::query(
                "UPDATE pokemon_sync_runs SET status = 'failed', finished_at = $1, error = $2 WHERE id = $3",
            )
            .bind(now_db())
            .bind(&error.message)
            .bind(run_id)
            .execute(pool)
            .await?;
            Err(error)
        }
    }
}

async fn sync_all(pool: &PgPool) -> AppResult<SyncSummary> {
    let names = pokeapi::pokemon_names()
        .await
        .map_err(|message| AppError::new(502, message))?;
    let mut catalog = Catalog::load(pool).await?;
    let mut summary = SyncSummary::default();
    for name in names {
        match pokeapi::fetch_detail(&name).await {
            Ok(Some(detail)) => match persist(pool, &detail, &mut catalog).await {
                Ok(Outcome::Created) => summary.created += 1,
                Ok(Outcome::Updated) => summary.updated += 1,
                Ok(Outcome::Skipped) => summary.skipped += 1,
                Err(error) => {
                    summary.failed += 1;
                    tracing::warn!(pokemon = %name, error = %error.message, "failed to persist pokemon");
                }
            },
            Ok(None) => {
                summary.failed += 1;
                tracing::warn!(pokemon = %name, "pokemon missing from the source");
            }
            Err(message) => {
                summary.failed += 1;
                tracing::warn!(pokemon = %name, error = %message, "failed to fetch pokemon");
            }
        }
    }
    Ok(summary)
}

async fn persist(pool: &PgPool, detail: &PokemonDetail, catalog: &mut Catalog) -> AppResult<Outcome> {
    let fingerprint = fingerprint(detail);
    let id = i64::from(detail.id);
    let existing_hash: Option<String> = crate::sqlx::query_scalar("SELECT content_hash FROM pokemon WHERE id = $1")
        .bind(id)
        .fetch_optional(pool)
        .await?;
    let existed = existing_hash.is_some();
    if existing_hash.as_deref() == Some(fingerprint.as_str()) {
        return Ok(Outcome::Skipped);
    }
    let now = now_db();
    let mut tx = pool.begin().await?;
    if existed {
        crate::sqlx::query(
            "UPDATE pokemon SET name = $1, image = $2, shiny_image = $3, height_m = $4, weight_kg = $5,
             base_experience = $6, source = $7, source_updated_at = $8, content_hash = $9, updated_at = $8
             WHERE id = $10",
        )
        .bind(&detail.name)
        .bind(&detail.image)
        .bind(&detail.shiny_image)
        .bind(f64::from(detail.height_m))
        .bind(f64::from(detail.weight_kg))
        .bind(detail.base_experience.map(|value| value as i32))
        .bind(SOURCE)
        .bind(now)
        .bind(&fingerprint)
        .bind(id)
        .execute(&mut *tx)
        .await?;
    } else {
        crate::sqlx::query(
            "INSERT INTO pokemon (id, name, image, shiny_image, height_m, weight_kg, base_experience,
             source, source_updated_at, content_hash, created_at, updated_at)
             VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $9, $9)",
        )
        .bind(id)
        .bind(&detail.name)
        .bind(&detail.image)
        .bind(&detail.shiny_image)
        .bind(f64::from(detail.height_m))
        .bind(f64::from(detail.weight_kg))
        .bind(detail.base_experience.map(|value| value as i32))
        .bind(SOURCE)
        .bind(now)
        .bind(&fingerprint)
        .execute(&mut *tx)
        .await?;
    }
    let species_exists: i64 = crate::sqlx::query_scalar("SELECT count(*) FROM pokemon_species WHERE pokemon_id = $1")
        .bind(id)
        .fetch_one(&mut *tx)
        .await?;
    if species_exists > 0 {
        crate::sqlx::query("UPDATE pokemon_species SET genus = $1, flavor_text = $2 WHERE pokemon_id = $3")
            .bind(&detail.genus)
            .bind(&detail.flavor_text)
            .bind(id)
            .execute(&mut *tx)
            .await?;
    } else {
        crate::sqlx::query("INSERT INTO pokemon_species (pokemon_id, genus, flavor_text) VALUES ($1, $2, $3)")
            .bind(id)
            .bind(&detail.genus)
            .bind(&detail.flavor_text)
            .execute(&mut *tx)
            .await?;
    }
    crate::sqlx::query("DELETE FROM pokemon_types WHERE pokemon_id = $1")
        .bind(id)
        .execute(&mut *tx)
        .await?;
    for (slot, name) in detail.types.iter().enumerate() {
        let type_id = catalog.type_id(&mut tx, pool, name).await?;
        crate::sqlx::query("INSERT INTO pokemon_types (pokemon_id, type_id, slot) VALUES ($1, $2, $3)")
            .bind(id)
            .bind(type_id)
            .bind(slot as i32)
            .execute(&mut *tx)
            .await?;
    }
    crate::sqlx::query("DELETE FROM pokemon_abilities WHERE pokemon_id = $1")
        .bind(id)
        .execute(&mut *tx)
        .await?;
    for (slot, ability) in detail.abilities.iter().enumerate() {
        let ability_id = catalog.ability_id(&mut tx, pool, &ability.name).await?;
        crate::sqlx::query(
            "INSERT INTO pokemon_abilities (pokemon_id, ability_id, is_hidden, slot) VALUES ($1, $2, $3, $4)",
        )
        .bind(id)
        .bind(ability_id)
        .bind(ability.is_hidden)
        .bind(slot as i32)
        .execute(&mut *tx)
        .await?;
    }
    crate::sqlx::query("DELETE FROM pokemon_stats WHERE pokemon_id = $1")
        .bind(id)
        .execute(&mut *tx)
        .await?;
    for (sort_order, stat) in detail.stats.iter().enumerate() {
        let stat_id = catalog.stat_id(&mut tx, pool, &stat.name).await?;
        crate::sqlx::query(
            "INSERT INTO pokemon_stats (pokemon_id, stat_id, value, sort_order) VALUES ($1, $2, $3, $4)",
        )
        .bind(id)
        .bind(stat_id)
        .bind(stat.value as i32)
        .bind(sort_order as i32)
        .execute(&mut *tx)
        .await?;
    }
    tx.commit().await?;
    Ok(if existed { Outcome::Updated } else { Outcome::Created })
}

fn fingerprint(detail: &PokemonDetail) -> String {
    let mut hasher = DefaultHasher::new();
    detail.id.hash(&mut hasher);
    detail.name.hash(&mut hasher);
    detail.image.hash(&mut hasher);
    detail.shiny_image.hash(&mut hasher);
    detail.types.hash(&mut hasher);
    detail.height_m.to_bits().hash(&mut hasher);
    detail.weight_kg.to_bits().hash(&mut hasher);
    detail.base_experience.hash(&mut hasher);
    detail.genus.hash(&mut hasher);
    detail.flavor_text.hash(&mut hasher);
    for ability in &detail.abilities {
        ability.name.hash(&mut hasher);
        ability.is_hidden.hash(&mut hasher);
    }
    for stat in &detail.stats {
        stat.name.hash(&mut hasher);
        stat.value.hash(&mut hasher);
    }
    format!("{:016x}", hasher.finish())
}

struct Catalog {
    types: HashMap<String, i64>,
    abilities: HashMap<String, i64>,
    stats: HashMap<String, i64>,
}

impl Catalog {
    async fn load(pool: &PgPool) -> AppResult<Self> {
        let load = async |table: &str| -> AppResult<HashMap<String, i64>> {
            let sql = format!("SELECT id, name FROM {table}");
            Ok(crate::sqlx::query(&sql)
                .fetch_all(pool)
                .await?
                .into_iter()
                .map(|row| (row.get("name"), row.get("id")))
                .collect())
        };
        Ok(Self {
            types: load("types").await?,
            abilities: load("abilities").await?,
            stats: load("stats").await?,
        })
    }

    async fn type_id(
        &mut self,
        tx: &mut crate::sqlx::Transaction<'_, crate::sqlx::Postgres>,
        pool: &PgPool,
        name: &str,
    ) -> AppResult<i64> {
        if let Some(id) = self.types.get(name) {
            return Ok(*id);
        }
        let _ = pool;
        let id: i64 = crate::sqlx::query_scalar("INSERT INTO types (name) VALUES ($1) RETURNING id")
            .bind(name)
            .fetch_one(&mut **tx)
            .await?;
        self.types.insert(name.to_string(), id);
        Ok(id)
    }

    async fn ability_id(
        &mut self,
        tx: &mut crate::sqlx::Transaction<'_, crate::sqlx::Postgres>,
        pool: &PgPool,
        name: &str,
    ) -> AppResult<i64> {
        if let Some(id) = self.abilities.get(name) {
            return Ok(*id);
        }
        let _ = pool;
        let id: i64 = crate::sqlx::query_scalar("INSERT INTO abilities (name) VALUES ($1) RETURNING id")
            .bind(name)
            .fetch_one(&mut **tx)
            .await?;
        self.abilities.insert(name.to_string(), id);
        Ok(id)
    }

    async fn stat_id(
        &mut self,
        tx: &mut crate::sqlx::Transaction<'_, crate::sqlx::Postgres>,
        pool: &PgPool,
        name: &str,
    ) -> AppResult<i64> {
        if let Some(id) = self.stats.get(name) {
            return Ok(*id);
        }
        let _ = pool;
        let id: i64 = crate::sqlx::query_scalar("INSERT INTO stats (name) VALUES ($1) RETURNING id")
            .bind(name)
            .fetch_one(&mut **tx)
            .await?;
        self.stats.insert(name.to_string(), id);
        Ok(id)
    }
}
