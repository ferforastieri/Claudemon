use std::collections::HashMap;

use crate::sqlx::{PgPool, Row};
use chrono::NaiveDateTime;

use crate::db::format_timestamp;
use crate::error::AppResult;
use crate::services::species_key;
use crate::types::{
    CompetitiveDetail, CompetitiveEntry, CompetitiveGroup, CompetitiveIndexData, CompetitivePeriod, CompetitiveUsageRow,
};

struct SnapshotRow {
    id: i64,
    generation: String,
    format: String,
    month: String,
    rating: String,
    cutoff: f64,
    battles: i64,
    source_url: String,
    fetched_at: NaiveDateTime,
}

impl SnapshotRow {
    fn from_row(row: &crate::sqlx::postgres::PgRow) -> Self {
        Self {
            id: row.get("id"),
            generation: row.get("generation"),
            format: row.get("format"),
            month: row.get("month"),
            rating: row.get("rating"),
            cutoff: row.get("cutoff"),
            battles: row.get("battles"),
            source_url: row.get("source_url"),
            fetched_at: row.get("fetched_at"),
        }
    }

    fn period(&self) -> CompetitivePeriod {
        CompetitivePeriod {
            id: self.id,
            generation: self.generation.clone(),
            format: self.format.clone(),
            month: self.month.clone(),
            rating: self.rating.clone(),
            cutoff: self.cutoff,
            battles: self.battles,
            source_url: self.source_url.clone(),
            fetched_at: format_timestamp(self.fetched_at),
        }
    }
}

pub async fn index(
    pool: &PgPool,
    generation: &str,
    format: &str,
    month: &str,
    rating: &str,
) -> AppResult<CompetitiveIndexData> {
    let periods = periods(pool).await?;

    let selected = crate::sqlx::query(
        "SELECT id, generation, format, month, rating, cutoff, battles, source_url, fetched_at
         FROM competitive_snapshots
         WHERE ($1 = '' OR generation = $1)
           AND ($2 = '' OR format = $2)
           AND ($3 = '' OR month = $3)
           AND ($4 = '' OR rating = $4)
         ORDER BY month DESC, format, rating LIMIT 1",
    )
    .bind(generation.trim())
    .bind(format.trim())
    .bind(month.trim())
    .bind(rating.trim())
    .fetch_optional(pool)
    .await?;
    let Some(selected) = selected else {
        return Ok(CompetitiveIndexData {
            periods,
            selected: None,
            usage: Vec::new(),
        });
    };
    let selected = SnapshotRow::from_row(&selected);
    let pokemon_ids = pokemon_ids(pool).await?;
    let previous = previous_snapshot(pool, &selected).await?;
    let previous_usage = match &previous {
        Some(previous) => usage_map(pool, previous.id).await?,
        None => HashMap::new(),
    };
    let rows = crate::sqlx::query(
        "SELECT id, pokemon_name, rank, usage, raw_count FROM competitive_usage
         WHERE snapshot_id = $1 ORDER BY rank",
    )
    .bind(selected.id)
    .fetch_all(pool)
    .await?;
    let usage = rows
        .into_iter()
        .map(|row| {
            let name: String = row.get("pokemon_name");
            let current_usage: f64 = row.get("usage");
            CompetitiveUsageRow {
                id: row.get("id"),
                rank: row.get("rank"),
                pokemon_id: pokemon_ids.get(&species_key(&name)).copied(),
                delta: previous_usage.get(&name).map(|previous| current_usage - previous),
                name,
                usage: current_usage,
                raw_count: row.get("raw_count"),
            }
        })
        .collect();

    Ok(CompetitiveIndexData {
        selected: Some(selected.period()),
        periods,
        usage,
    })
}

pub async fn detail(pool: &PgPool, id: i64) -> AppResult<Option<CompetitiveDetail>> {
    let usage = crate::sqlx::query(
        "SELECT id, snapshot_id, pokemon_name, rank, usage, raw_count FROM competitive_usage WHERE id = $1",
    )
    .bind(id)
    .fetch_optional(pool)
    .await?;
    let Some(usage) = usage else {
        return Ok(None);
    };
    let snapshot_id: i64 = usage.get("snapshot_id");
    let snapshot = crate::sqlx::query(
        "SELECT id, generation, format, month, rating, cutoff, battles, source_url, fetched_at
         FROM competitive_snapshots WHERE id = $1",
    )
    .bind(snapshot_id)
    .fetch_optional(pool)
    .await?;
    let Some(snapshot) = snapshot else {
        return Ok(None);
    };
    let snapshot = SnapshotRow::from_row(&snapshot);
    let previous = previous_snapshot(pool, &snapshot).await?;
    let pokemon_name: String = usage.get("pokemon_name");
    let pokemon_id = crate::sqlx::query("SELECT id, name FROM pokemon")
        .fetch_all(pool)
        .await?
        .into_iter()
        .find(|row| species_key(&row.get::<String, _>("name")) == species_key(&pokemon_name))
        .map(|row| row.get::<i64, _>("id"));
    let delta = match previous {
        Some(previous) => crate::sqlx::query_scalar::<_, f64>(
            "SELECT usage FROM competitive_usage WHERE snapshot_id = $1 AND pokemon_name = $2 LIMIT 1",
        )
        .bind(previous.id)
        .bind(&pokemon_name)
        .fetch_optional(pool)
        .await?
        .map(|previous_usage| usage.get::<f64, _>("usage") - previous_usage),
        None => None,
    };

    let rows = crate::sqlx::query(
        "SELECT kind, name, percent FROM competitive_entries
         WHERE usage_id = $1 ORDER BY kind, sort_order",
    )
    .bind(id)
    .fetch_all(pool)
    .await?;
    let mut grouped: HashMap<String, Vec<CompetitiveEntry>> = HashMap::new();
    for row in rows {
        grouped.entry(row.get("kind")).or_default().push(CompetitiveEntry {
            name: row.get("name"),
            percent: row.get("percent"),
        });
    }
    let mut groups = Vec::new();
    for kind in ["moves", "items", "abilities", "partners", "spreads"] {
        if let Some(entries) = grouped.remove(kind) {
            groups.push(CompetitiveGroup {
                kind: kind.to_string(),
                entries,
            });
        }
    }
    let mut rest: Vec<_> = grouped.into_iter().collect();
    rest.sort_by(|left, right| left.0.cmp(&right.0));
    for (kind, entries) in rest {
        groups.push(CompetitiveGroup { kind, entries });
    }

    Ok(Some(CompetitiveDetail {
        id,
        rank: usage.get("rank"),
        name: pokemon_name,
        pokemon_id,
        usage: usage.get("usage"),
        raw_count: usage.get("raw_count"),
        delta,
        snapshot: snapshot.period(),
        groups,
    }))
}

async fn pokemon_ids(pool: &PgPool) -> AppResult<HashMap<String, i64>> {
    Ok(crate::sqlx::query("SELECT id, name FROM pokemon")
        .fetch_all(pool)
        .await?
        .into_iter()
        .map(|row| (species_key(&row.get::<String, _>("name")), row.get("id")))
        .collect())
}

// Build examples from public usage statistics. User teams are private by link.
pub async fn partner_groups(pool: &PgPool) -> AppResult<Vec<crate::types::PartnerGroup>> {
    let rows = crate::sqlx::query(
        "WITH leaders AS (
            SELECT u.id, u.pokemon_name, s.format, p.id AS lead, u.rank
            FROM competitive_usage u JOIN competitive_snapshots s ON s.id = u.snapshot_id
            JOIN pokemon p ON p.name = lower(u.pokemon_name)
            WHERE s.id = (SELECT id FROM competitive_snapshots ORDER BY month DESC, battles DESC, id DESC LIMIT 1)
            ORDER BY u.rank LIMIT 2
         )
         SELECT l.*, array_prepend(l.lead, ARRAY(
            SELECT p.id FROM competitive_entries e JOIN pokemon p ON p.name = lower(e.name)
            WHERE e.usage_id = l.id AND e.kind = 'partners' AND p.id <> l.lead
            ORDER BY e.sort_order LIMIT 5
         )) AS members FROM leaders l ORDER BY l.rank",
    )
    .fetch_all(pool)
    .await?;
    Ok(rows
        .into_iter()
        .map(|row| crate::types::PartnerGroup {
            usage_id: row.get("id"),
            name: row.get("pokemon_name"),
            format: row.get("format"),
            members: row.get("members"),
        })
        .filter(|group| group.members.len() > 1)
        .collect())
}

async fn periods(pool: &PgPool) -> AppResult<Vec<CompetitivePeriod>> {
    let rows = crate::sqlx::query(
        "SELECT id, generation, format, month, rating, cutoff, battles, source_url, fetched_at
         FROM competitive_snapshots ORDER BY month DESC, format, rating",
    )
    .fetch_all(pool)
    .await?;
    Ok(rows.iter().map(|row| SnapshotRow::from_row(row).period()).collect())
}

async fn previous_snapshot(pool: &PgPool, snapshot: &SnapshotRow) -> AppResult<Option<SnapshotRow>> {
    let row = crate::sqlx::query(
        "SELECT id, generation, format, month, rating, cutoff, battles, source_url, fetched_at
         FROM competitive_snapshots
         WHERE format = $1 AND rating = $2 AND month < $3
         ORDER BY month DESC LIMIT 1",
    )
    .bind(&snapshot.format)
    .bind(&snapshot.rating)
    .bind(&snapshot.month)
    .fetch_optional(pool)
    .await?;
    Ok(row.as_ref().map(SnapshotRow::from_row))
}

async fn usage_map(pool: &PgPool, snapshot_id: i64) -> AppResult<HashMap<String, f64>> {
    Ok(
        crate::sqlx::query("SELECT pokemon_name, usage FROM competitive_usage WHERE snapshot_id = $1")
            .bind(snapshot_id)
            .fetch_all(pool)
            .await?
            .into_iter()
            .map(|row| (row.get("pokemon_name"), row.get("usage")))
            .collect(),
    )
}
