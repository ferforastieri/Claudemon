use std::collections::HashMap;

use laravel::time::Timestamp;
use serde::Serialize;

use crate::models::{CompetitiveEntry, CompetitiveSnapshot, CompetitiveUsage, Pokemon};
use crate::services::species_key;

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PeriodOption {
    pub id: i64,
    pub generation: String,
    pub format: String,
    pub month: String,
    pub rating: String,
    pub cutoff: f64,
    pub battles: i64,
    pub source_url: String,
    pub fetched_at: Timestamp,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct UsageRow {
    pub id: i64,
    pub rank: i32,
    pub name: String,
    pub pokemon_id: Option<i64>,
    pub usage: f64,
    pub raw_count: i64,
    pub delta: Option<f64>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct EntryRow {
    pub name: String,
    pub percent: f64,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct EntryGroup {
    pub kind: String,
    pub entries: Vec<EntryRow>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct IndexData {
    pub periods: Vec<PeriodOption>,
    pub selected: Option<PeriodOption>,
    pub usage: Vec<UsageRow>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DetailData {
    pub id: i64,
    pub rank: i32,
    pub name: String,
    pub pokemon_id: Option<i64>,
    pub usage: f64,
    pub raw_count: i64,
    pub delta: Option<f64>,
    pub snapshot: PeriodOption,
    pub groups: Vec<EntryGroup>,
}

pub async fn index(generation: &str, format: &str, month: &str, rating: &str) -> laravel::Result<IndexData> {
    let periods = periods().await?;
    let mut builder = CompetitiveSnapshot::query();

    if !generation.trim().is_empty() {
        builder = builder.filter(CompetitiveSnapshot::generation.eq(generation.trim()));
    }

    if !format.trim().is_empty() {
        builder = builder.filter(CompetitiveSnapshot::format.eq(format.trim()));
    }

    if !month.trim().is_empty() {
        builder = builder.filter(CompetitiveSnapshot::month.eq(month.trim()));
    }

    if !rating.trim().is_empty() {
        builder = builder.filter(CompetitiveSnapshot::rating.eq(rating.trim()));
    }

    let selected = builder
        .order_by(CompetitiveSnapshot::month.desc())
        .order_by(CompetitiveSnapshot::format)
        .order_by(CompetitiveSnapshot::rating)
        .first()
        .await?;

    let Some(selected) = selected else {
        return Ok(IndexData {
            periods,
            selected: None,
            usage: Vec::new(),
        });
    };

    let pokemon_ids = pokemon_ids().await?;
    let previous = previous_snapshot(&selected).await?;
    let previous_usage = match &previous {
        Some(previous) => usage_map(previous.id).await?,
        None => HashMap::new(),
    };
    let usage = CompetitiveUsage::query()
        .filter(CompetitiveUsage::snapshot_id.eq(selected.id))
        .order_by(CompetitiveUsage::rank)
        .get()
        .await?
        .into_iter()
        .map(|usage| UsageRow {
            id: usage.id,
            rank: usage.rank,
            name: usage.pokemon_name.clone(),
            pokemon_id: pokemon_ids.get(&species_key(&usage.pokemon_name)).copied(),
            usage: usage.usage,
            raw_count: usage.raw_count,
            delta: previous_usage
                .get(&usage.pokemon_name)
                .map(|previous| usage.usage - previous),
        })
        .collect();

    Ok(IndexData {
        selected: Some(period(&selected)),
        periods,
        usage,
    })
}

pub async fn detail(id: i64) -> laravel::Result<Option<DetailData>> {
    let Some(usage) = CompetitiveUsage::find(id).await? else {
        return Ok(None);
    };
    let Some(snapshot) = CompetitiveSnapshot::find(usage.snapshot_id).await? else {
        return Ok(None);
    };
    let previous = previous_snapshot(&snapshot).await?;
    let pokemon_id = Pokemon::query()
        .get()
        .await?
        .into_iter()
        .find(|pokemon| species_key(&pokemon.name) == species_key(&usage.pokemon_name))
        .map(|pokemon| pokemon.id);
    let delta = match previous {
        Some(previous) => CompetitiveUsage::query()
            .filter(CompetitiveUsage::snapshot_id.eq(previous.id))
            .filter(CompetitiveUsage::pokemon_name.eq(&usage.pokemon_name))
            .first()
            .await?
            .map(|previous| usage.usage - previous.usage),
        None => None,
    };

    let rows = CompetitiveEntry::query()
        .filter(CompetitiveEntry::usage_id.eq(usage.id))
        .order_by(CompetitiveEntry::kind)
        .order_by(CompetitiveEntry::sort_order)
        .get()
        .await?;
    let mut grouped: HashMap<String, Vec<EntryRow>> = HashMap::new();
    for row in rows {
        grouped.entry(row.kind).or_default().push(EntryRow {
            name: row.name,
            percent: row.percent,
        });
    }

    let mut groups = Vec::new();
    for kind in ["moves", "items", "abilities", "partners", "spreads"] {
        if let Some(entries) = grouped.remove(kind) {
            groups.push(EntryGroup {
                kind: kind.to_string(),
                entries,
            });
        }
    }
    for (kind, entries) in grouped {
        groups.push(EntryGroup { kind, entries });
    }

    Ok(Some(DetailData {
        id: usage.id,
        rank: usage.rank,
        name: usage.pokemon_name,
        pokemon_id,
        usage: usage.usage,
        raw_count: usage.raw_count,
        delta,
        snapshot: period(&snapshot),
        groups,
    }))
}

async fn pokemon_ids() -> laravel::Result<std::collections::HashMap<String, i64>> {
    Ok(Pokemon::query()
        .get()
        .await?
        .into_iter()
        .map(|pokemon| (species_key(&pokemon.name), pokemon.id))
        .collect())
}

async fn periods() -> laravel::Result<Vec<PeriodOption>> {
    Ok(CompetitiveSnapshot::query()
        .order_by(CompetitiveSnapshot::month.desc())
        .order_by(CompetitiveSnapshot::format)
        .order_by(CompetitiveSnapshot::rating)
        .get()
        .await?
        .into_iter()
        .map(|snapshot| period(&snapshot))
        .collect())
}

async fn previous_snapshot(snapshot: &CompetitiveSnapshot) -> laravel::Result<Option<CompetitiveSnapshot>> {
    CompetitiveSnapshot::query()
        .filter(CompetitiveSnapshot::format.eq(&snapshot.format))
        .filter(CompetitiveSnapshot::rating.eq(&snapshot.rating))
        .filter(CompetitiveSnapshot::month.lt(&snapshot.month))
        .order_by(CompetitiveSnapshot::month.desc())
        .first()
        .await
}

async fn usage_map(snapshot_id: i64) -> laravel::Result<HashMap<String, f64>> {
    Ok(CompetitiveUsage::query()
        .filter(CompetitiveUsage::snapshot_id.eq(snapshot_id))
        .get()
        .await?
        .into_iter()
        .map(|usage| (usage.pokemon_name, usage.usage))
        .collect())
}

fn period(snapshot: &CompetitiveSnapshot) -> PeriodOption {
    PeriodOption {
        id: snapshot.id,
        generation: snapshot.generation.clone(),
        format: snapshot.format.clone(),
        month: snapshot.month.clone(),
        rating: snapshot.rating.clone(),
        cutoff: snapshot.cutoff,
        battles: snapshot.battles,
        source_url: snapshot.source_url.clone(),
        fetched_at: snapshot.fetched_at,
    }
}
