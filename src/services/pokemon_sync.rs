use std::collections::HashMap;
use std::hash::{DefaultHasher, Hash, Hasher};

use laravel::db;
use laravel::model::{create, row, update};
use laravel::stream::{self, StreamExt};

use crate::models::{
    Ability, ElementType, Pokemon, PokemonAbility as PokemonAbilityRow, PokemonSpecies, PokemonStat as PokemonStatRow,
    PokemonSyncRun, PokemonType, Stat,
};
use crate::services::pokeapi::{self, PokemonDetail};

const SOURCE: &str = "pokeapi";
const BATCH_SIZE: usize = 50;
const CONCURRENCY: usize = 8;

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

pub async fn run() -> laravel::Result<SyncSummary> {
    let mut run = create!(PokemonSyncRun {
        source: SOURCE,
        status: "running",
        started_at: laravel::now(),
        finished_at: None,
        created_count: 0,
        updated_count: 0,
        skipped_count: 0,
        failed_count: 0,
        error: None,
    })
    .await?;

    match sync_all().await {
        Ok(summary) => {
            update!(run {
                status: summary.status(),
                finished_at: Some(laravel::now()),
                created_count: summary.created as i32,
                updated_count: summary.updated as i32,
                skipped_count: summary.skipped as i32,
                failed_count: summary.failed as i32,
            })
            .await?;

            Ok(summary)
        }
        Err(error) => {
            let message = error.to_string();

            update!(run {
                status: "failed",
                finished_at: Some(laravel::now()),
                error: Some(message),
            })
            .await?;

            Err(error)
        }
    }
}

async fn sync_all() -> laravel::Result<SyncSummary> {
    let names = pokeapi::pokemon_names().await?;
    let mut catalog = Catalog::load().await?;
    let mut summary = SyncSummary::default();

    for batch in names.chunks(BATCH_SIZE) {
        let batch = batch.to_vec();
        let fetched = stream::iter(batch)
            .map(|name| async move {
                let key = name.clone();

                (name, pokeapi::fetch_detail(&key).await)
            })
            .buffered(CONCURRENCY)
            .collect::<Vec<_>>()
            .await;

        for (name, result) in fetched {
            match result {
                Ok(Some(detail)) => match persist(&detail, &mut catalog).await {
                    Ok(Outcome::Created) => summary.created += 1,
                    Ok(Outcome::Updated) => summary.updated += 1,
                    Ok(Outcome::Skipped) => summary.skipped += 1,
                    Err(error) => {
                        summary.failed += 1;
                        tracing::warn!(pokemon = %name, error = %error, "failed to persist pokemon");
                    }
                },
                Ok(None) => {
                    summary.failed += 1;
                    tracing::warn!(pokemon = %name, "pokemon missing from the source");
                }
                Err(error) => {
                    summary.failed += 1;
                    tracing::warn!(pokemon = %name, error = %error, "failed to fetch pokemon");
                }
            }
        }
    }

    Ok(summary)
}

async fn persist(detail: &PokemonDetail, catalog: &mut Catalog) -> laravel::Result<Outcome> {
    let fingerprint = fingerprint(detail);
    let existed = Pokemon::find(detail.id as i64).await?;

    if existed
        .as_ref()
        .is_some_and(|pokemon| pokemon.content_hash == fingerprint)
    {
        return Ok(Outcome::Skipped);
    }

    let updating = existed.is_some();
    let id = detail.id as i64;

    db::transaction(async |_| {
        if let Some(mut pokemon) = existed {
            update!(pokemon {
                name: detail.name.clone(),
                image: detail.image.clone(),
                shiny_image: detail.shiny_image.clone(),
                height_m: detail.height_m as f64,
                weight_kg: detail.weight_kg as f64,
                base_experience: detail.base_experience.map(|value| value as i32),
                source: SOURCE,
                source_updated_at: laravel::now(),
                content_hash: fingerprint.clone(),
            })
            .await?;
        } else {
            create!(Pokemon {
                id,
                name: detail.name.clone(),
                image: detail.image.clone(),
                shiny_image: detail.shiny_image.clone(),
                height_m: detail.height_m as f64,
                weight_kg: detail.weight_kg as f64,
                base_experience: detail.base_experience.map(|value| value as i32),
                source: SOURCE,
                source_updated_at: laravel::now(),
                content_hash: fingerprint.clone(),
            })
            .await?;
        }

        let species = PokemonSpecies::query()
            .filter(PokemonSpecies::pokemon_id.eq(id))
            .first()
            .await?;

        match species {
            Some(mut species) => {
                update!(species {
                    genus: detail.genus.clone(),
                    flavor_text: detail.flavor_text.clone(),
                })
                .await?;
            }
            None => {
                create!(PokemonSpecies {
                    pokemon_id: id,
                    genus: detail.genus.clone(),
                    flavor_text: detail.flavor_text.clone(),
                })
                .await?;
            }
        }

        PokemonType::query()
            .filter(PokemonType::pokemon_id.eq(id))
            .delete()
            .await?;
        let mut type_rows = Vec::with_capacity(detail.types.len());
        for (slot, name) in detail.types.iter().enumerate() {
            let type_id = catalog.type_id(name).await?;
            type_rows.push(row!(PokemonType {
                pokemon_id: id,
                type_id,
                slot: slot as i32,
            }));
        }
        if !type_rows.is_empty() {
            PokemonType::insert(type_rows).await?;
        }

        PokemonAbilityRow::query()
            .filter(PokemonAbilityRow::pokemon_id.eq(id))
            .delete()
            .await?;
        let mut ability_rows = Vec::with_capacity(detail.abilities.len());
        for (slot, ability) in detail.abilities.iter().enumerate() {
            let ability_id = catalog.ability_id(&ability.name).await?;
            ability_rows.push(row!(PokemonAbilityRow {
                pokemon_id: id,
                ability_id,
                is_hidden: ability.is_hidden,
                slot: slot as i32,
            }));
        }
        if !ability_rows.is_empty() {
            PokemonAbilityRow::insert(ability_rows).await?;
        }

        PokemonStatRow::query()
            .filter(PokemonStatRow::pokemon_id.eq(id))
            .delete()
            .await?;
        let mut stat_rows = Vec::with_capacity(detail.stats.len());
        for (sort_order, stat) in detail.stats.iter().enumerate() {
            let stat_id = catalog.stat_id(&stat.name).await?;
            stat_rows.push(row!(PokemonStatRow {
                pokemon_id: id,
                stat_id,
                value: stat.value as i32,
                sort_order: sort_order as i32,
            }));
        }
        if !stat_rows.is_empty() {
            PokemonStatRow::insert(stat_rows).await?;
        }

        Ok(())
    })
    .await?;

    Ok(if updating { Outcome::Updated } else { Outcome::Created })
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
    async fn load() -> laravel::Result<Self> {
        Ok(Self {
            types: ElementType::query()
                .get()
                .await?
                .into_iter()
                .map(|kind| (kind.name, kind.id))
                .collect(),
            abilities: Ability::query()
                .get()
                .await?
                .into_iter()
                .map(|ability| (ability.name, ability.id))
                .collect(),
            stats: Stat::query()
                .get()
                .await?
                .into_iter()
                .map(|stat| (stat.name, stat.id))
                .collect(),
        })
    }

    async fn type_id(&mut self, name: &str) -> laravel::Result<i64> {
        if let Some(id) = self.types.get(name) {
            return Ok(*id);
        }

        let kind = create!(ElementType { name }).await?;
        self.types.insert(name.to_string(), kind.id);

        Ok(kind.id)
    }

    async fn ability_id(&mut self, name: &str) -> laravel::Result<i64> {
        if let Some(id) = self.abilities.get(name) {
            return Ok(*id);
        }

        let ability = create!(Ability { name }).await?;
        self.abilities.insert(name.to_string(), ability.id);

        Ok(ability.id)
    }

    async fn stat_id(&mut self, name: &str) -> laravel::Result<i64> {
        if let Some(id) = self.stats.get(name) {
            return Ok(*id);
        }

        let stat = create!(Stat { name }).await?;
        self.stats.insert(name.to_string(), stat.id);

        Ok(stat.id)
    }
}
