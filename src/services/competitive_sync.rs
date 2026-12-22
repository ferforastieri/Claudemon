use std::collections::HashMap;

use crate::sqlx::{PgPool, Row};
use serde::Deserialize;
use sha2::{Digest, Sha256};

use crate::db::now_db;
use crate::error::{AppError, AppResult};
use crate::services::http::{self, HttpFailure};

const BASE_URL: &str = "https://www.smogon.com/stats";

#[derive(Debug)]
pub struct SyncOutcome {
    pub snapshot_id: i64,
    pub skipped: bool,
    pub usage: usize,
    pub entries: usize,
}

#[derive(Debug, Deserialize)]
struct Chaos {
    info: ChaosInfo,
    data: HashMap<String, PokemonChaos>,
}

#[derive(Debug, Deserialize)]
struct ChaosInfo {
    cutoff: f64,
    #[serde(rename = "number of battles")]
    battles: i64,
}

#[derive(Debug, Deserialize)]
struct PokemonChaos {
    usage: f64,
    #[serde(rename = "Raw count", default)]
    raw_count: i64,
    #[serde(rename = "Moves", default)]
    moves: HashMap<String, f64>,
    #[serde(rename = "Items", default)]
    items: HashMap<String, f64>,
    #[serde(rename = "Abilities", default)]
    abilities: HashMap<String, f64>,
    #[serde(rename = "Teammates", default)]
    teammates: HashMap<String, f64>,
    #[serde(rename = "Spreads", default)]
    spreads: HashMap<String, f64>,
}

pub async fn run(pool: &PgPool, month: &str, format: &str, rating: &str) -> AppResult<SyncOutcome> {
    let month = month.trim();
    let format = format.trim();
    let rating = rating.trim();
    if !valid_month(month) {
        return Err(AppError::new(422, "Use o mês no formato AAAA-MM."));
    }
    if !valid_format(format) {
        return Err(AppError::new(
            422,
            "Formato inválido. Use o código do Smogon, como gen9ou.",
        ));
    }
    if rating.is_empty() || !rating.chars().all(|character| character.is_ascii_digit()) {
        return Err(AppError::new(422, "Rating inválido. Use o cutoff numérico, como 1825."));
    }
    let source_url = format!("{BASE_URL}/{month}/chaos/{format}-{rating}.json");
    let body = match http::get_text(&source_url, Some("Claudemon Competitive Bot/1.0")).await {
        Ok(body) => body,
        Err(HttpFailure::Status(404)) => {
            return Err(AppError::new(
                404,
                "Estatísticas indisponíveis para esse mês, formato e rating.",
            ));
        }
        Err(error) => return Err(error.into()),
    };
    let checksum = hex::encode(Sha256::digest(body.as_bytes()));
    let existing = crate::sqlx::query(
        "SELECT id, checksum FROM competitive_snapshots WHERE format = $1 AND month = $2 AND rating = $3",
    )
    .bind(format)
    .bind(month)
    .bind(rating)
    .fetch_optional(pool)
    .await?;
    if let Some(row) = &existing {
        let stored: String = row.get("checksum");
        if stored == checksum {
            return Ok(SyncOutcome {
                snapshot_id: row.get("id"),
                skipped: true,
                usage: 0,
                entries: 0,
            });
        }
    }
    let chaos: Chaos = serde_json::from_str(&body)
        .map_err(|error| AppError::new(502, format!("Falha ao interpretar as estatísticas: {error}")))?;
    let generation = generation(format);
    let mut pokemon: Vec<(String, PokemonChaos)> = chaos.data.into_iter().collect();
    pokemon.sort_by(|left, right| right.1.usage.total_cmp(&left.1.usage));
    let fetched_at = now_db();
    let mut tx = pool.begin().await?;
    let snapshot_id: i64 = match existing {
        Some(row) => {
            let id: i64 = row.get("id");
            crate::sqlx::query("DELETE FROM competitive_usage WHERE snapshot_id = $1")
                .bind(id)
                .execute(&mut *tx)
                .await?;
            crate::sqlx::query(
                "UPDATE competitive_snapshots SET generation = $1, cutoff = $2, battles = $3, source_url = $4,
                 checksum = $5, fetched_at = $6, updated_at = $6 WHERE id = $7",
            )
            .bind(&generation)
            .bind(chaos.info.cutoff)
            .bind(chaos.info.battles)
            .bind(&source_url)
            .bind(&checksum)
            .bind(fetched_at)
            .bind(id)
            .execute(&mut *tx)
            .await?;
            id
        }
        None => {
            crate::sqlx::query_scalar(
                "INSERT INTO competitive_snapshots (generation, format, month, rating, cutoff, battles,
             source_url, checksum, fetched_at, created_at, updated_at)
             VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $9, $9) RETURNING id",
            )
            .bind(&generation)
            .bind(format)
            .bind(month)
            .bind(rating)
            .bind(chaos.info.cutoff)
            .bind(chaos.info.battles)
            .bind(&source_url)
            .bind(&checksum)
            .bind(fetched_at)
            .fetch_one(&mut *tx)
            .await?
        }
    };
    let mut entry_count = 0;
    for (rank, (name, pokemon)) in pokemon.iter().enumerate() {
        let usage: f64 = pokemon.usage * 100.0;
        let usage_id: i64 = crate::sqlx::query_scalar(
            "INSERT INTO competitive_usage (snapshot_id, pokemon_name, rank, usage, raw_count)
             VALUES ($1, $2, $3, $4, $5) RETURNING id",
        )
        .bind(snapshot_id)
        .bind(name)
        .bind(rank as i32 + 1)
        .bind(usage)
        .bind(pokemon.raw_count)
        .fetch_one(&mut *tx)
        .await?;
        for (kind, values) in [
            ("moves", &pokemon.moves),
            ("items", &pokemon.items),
            ("abilities", &pokemon.abilities),
            ("partners", &pokemon.teammates),
            ("spreads", &pokemon.spreads),
        ] {
            let mut values: Vec<(&String, &f64)> = values
                .iter()
                .filter(|(name, percent)| !name.is_empty() && **percent > 0.0)
                .collect();
            values.sort_by(|left, right| right.1.total_cmp(left.1).then_with(|| left.0.cmp(right.0)));
            for (index, (name, percent)) in values.into_iter().enumerate() {
                let value = if usage > 0.0 { *percent / usage } else { 0.0 };
                crate::sqlx::query(
                    "INSERT INTO competitive_entries (usage_id, kind, name, percent, sort_order)
                     VALUES ($1, $2, $3, $4, $5)",
                )
                .bind(usage_id)
                .bind(kind)
                .bind(name)
                .bind(value)
                .bind(index as i32)
                .execute(&mut *tx)
                .await?;
                entry_count += 1;
            }
        }
    }
    tx.commit().await?;
    Ok(SyncOutcome {
        snapshot_id,
        skipped: false,
        usage: pokemon.len(),
        entries: entry_count,
    })
}

fn generation(format: &str) -> String {
    let digits: String = format
        .strip_prefix("gen")
        .unwrap_or(format)
        .chars()
        .take_while(|character| character.is_ascii_digit())
        .collect();
    if digits.is_empty() {
        format.to_string()
    } else {
        format!("gen{digits}")
    }
}

fn valid_month(month: &str) -> bool {
    month.len() == 7
        && month.as_bytes()[4] == b'-'
        && month
            .chars()
            .enumerate()
            .all(|(index, character)| index == 4 || character.is_ascii_digit())
}

fn valid_format(format: &str) -> bool {
    format.starts_with("gen")
        && format.len() > 3
        && format
            .chars()
            .all(|character| character.is_ascii_alphanumeric() || character == '-')
}
