use std::collections::HashMap;

use laravel::db;
use laravel::http::client::{self, Backoff, Error};
use laravel::model::{create, row, update};
use laravel::prelude::*;
use serde::Deserialize;
use sha2::{Digest, Sha256};

use crate::models::{CompetitiveEntry, CompetitiveSnapshot, CompetitiveUsage};

const BASE_URL: &str = "https://www.smogon.com/stats";
const RETRIES: u32 = 3;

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

pub async fn run(month: &str, format: &str, rating: &str) -> laravel::Result<SyncOutcome> {
    let month = month.trim();
    let format = format.trim();
    let rating = rating.trim();

    if !valid_month(month) {
        return Err(laravel::abort_with(422, "Use o mês no formato AAAA-MM."));
    }

    if !valid_format(format) {
        return Err(laravel::abort_with(
            422,
            "Formato inválido. Use o código do Smogon, como gen9ou.",
        ));
    }

    if rating.is_empty() || !rating.chars().all(|character| character.is_ascii_digit()) {
        return Err(laravel::abort_with(
            422,
            "Rating inválido. Use o cutoff numérico, como 1825.",
        ));
    }

    let source_url = format!("{BASE_URL}/{month}/chaos/{format}-{rating}.json");
    let body = fetch(&source_url).await?;
    let checksum = hex::encode(Sha256::digest(body.as_bytes()));
    let existing = CompetitiveSnapshot::query()
        .filter(CompetitiveSnapshot::format.eq(format))
        .filter(CompetitiveSnapshot::month.eq(month))
        .filter(CompetitiveSnapshot::rating.eq(rating))
        .first()
        .await?;

    if existing.as_ref().is_some_and(|snapshot| snapshot.checksum == checksum) {
        return Ok(SyncOutcome {
            snapshot_id: existing.expect("checked above").id,
            skipped: true,
            usage: 0,
            entries: 0,
        });
    }

    let chaos: Chaos = serde_json::from_str(&body)
        .map_err(|error| laravel::abort_with(502, format!("Falha ao interpretar as estatísticas: {error}")))?;
    let generation = generation(format);
    let mut pokemon: Vec<(String, PokemonChaos)> = chaos.data.into_iter().collect();
    pokemon.sort_by(|left, right| right.1.usage.total_cmp(&left.1.usage));

    let fetched_at = laravel::now();
    let source_url = source_url.clone();
    let month = month.to_string();
    let format = format.to_string();
    let rating = rating.to_string();

    let outcome = db::transaction(async |_| {
        let snapshot_id = match existing {
            Some(mut snapshot) => {
                CompetitiveUsage::query()
                    .filter(CompetitiveUsage::snapshot_id.eq(snapshot.id))
                    .delete()
                    .await?;

                update!(snapshot {
                    generation: generation.clone(),
                    cutoff: chaos.info.cutoff,
                    battles: chaos.info.battles,
                    source_url: source_url.clone(),
                    checksum: checksum.clone(),
                    fetched_at,
                })
                .await?;

                snapshot.id
            }
            None => {
                create!(CompetitiveSnapshot {
                    generation: generation.clone(),
                    format: format.clone(),
                    month: month.clone(),
                    rating: rating.clone(),
                    cutoff: chaos.info.cutoff,
                    battles: chaos.info.battles,
                    source_url: source_url.clone(),
                    checksum: checksum.clone(),
                    fetched_at,
                })
                .await?
                .id
            }
        };

        let mut entry_count = 0;

        for (rank, (name, pokemon)) in pokemon.iter().enumerate() {
            let usage = create!(CompetitiveUsage {
                snapshot_id,
                pokemon_name: name.clone(),
                rank: rank as i32 + 1,
                usage: pokemon.usage * 100.0,
                raw_count: pokemon.raw_count,
            })
            .await?;

            let usage_percent = pokemon.usage * 100.0;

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

                if values.is_empty() {
                    continue;
                }

                let rows = values
                    .into_iter()
                    .enumerate()
                    .map(|(index, (name, percent))| {
                        row!(CompetitiveEntry {
                            usage_id: usage.id,
                            kind: kind.to_string(),
                            name: name.clone(),
                            percent: if usage_percent > 0.0 {
                                *percent / usage_percent
                            } else {
                                0.0
                            },
                            sort_order: index as i32,
                        })
                    })
                    .collect::<Vec<_>>();
                entry_count += rows.len();
                CompetitiveEntry::insert(rows).await?;
            }
        }

        Ok((snapshot_id, entry_count))
    })
    .await?;

    Ok(SyncOutcome {
        snapshot_id: outcome.0,
        skipped: false,
        usage: pokemon.len(),
        entries: outcome.1,
    })
}

async fn fetch(url: &str) -> laravel::Result<String> {
    match client::get(url)
        .header("user-agent", "Claudemon Competitive Bot/1.0")
        .retry(RETRIES, Backoff::exponential(200.milliseconds()))
        .ensure_successful()
        .await
    {
        Ok(response) => Ok(response.text().into_owned()),
        Err(Error::Status(response)) if response.status() == 404 => Err(laravel::abort_with(
            404,
            "Estatísticas indisponíveis para esse mês, formato e rating.",
        )),
        Err(error) => Err(error.into()),
    }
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
