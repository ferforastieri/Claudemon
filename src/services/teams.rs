use std::collections::{BTreeSet, HashMap};

use crate::sqlx::types::Json;
use crate::sqlx::{PgPool, Row};
use chrono::NaiveDateTime;
use uuid::Uuid;

use crate::db::{format_timestamp, now_db};
use crate::error::AppResult;
use crate::services::species_key;
use crate::types::{PokemonOption, PublicTeam, Spread, TeamOptions, TeamSlot, TeamSummary, TeamView};

#[derive(Debug, Clone)]
pub struct TeamDraft {
    pub name: String,
    pub format: String,
    pub slots: Vec<SlotDraft>,
}

#[derive(Debug, Clone)]
pub struct SlotDraft {
    pub species: String,
    pub ability: String,
    pub item: String,
    pub nature: String,
    pub moves: Vec<String>,
    pub evs: Spread,
    pub ivs: Spread,
}

#[derive(Debug, Clone)]
pub struct BanRow {
    pub kind: String,
    pub name: String,
}

pub fn new_public_token() -> String {
    Uuid::new_v4().to_string()
}

pub async fn list(pool: &PgPool, user_id: i64) -> AppResult<Vec<TeamSummary>> {
    let rows = crate::sqlx::query(
        "SELECT t.id, t.name, t.format, t.public_token, t.updated_at,
                (SELECT count(*) FROM team_pokemon p WHERE p.team_id = t.id) AS slot_count
         FROM teams t WHERE t.user_id = $1 ORDER BY t.updated_at DESC",
    )
    .bind(user_id)
    .fetch_all(pool)
    .await?;
    Ok(rows
        .into_iter()
        .map(|row| TeamSummary {
            id: row.get("id"),
            name: row.get("name"),
            format: row.get("format"),
            public_token: row.get("public_token"),
            updated_at: row
                .get::<Option<NaiveDateTime>, _>("updated_at")
                .map(format_timestamp)
                .unwrap_or_else(|| format_timestamp(now_db())),
            slot_count: row.get("slot_count"),
        })
        .collect())
}

pub async fn trending(pool: &PgPool) -> AppResult<Vec<TeamSummary>> {
    let rows = crate::sqlx::query(
        "SELECT t.id, t.name, t.format, t.public_token, t.updated_at,
                (SELECT count(*) FROM team_pokemon p WHERE p.team_id = t.id) AS slot_count
         FROM teams t ORDER BY t.updated_at DESC NULLS LAST LIMIT 3",
    )
    .fetch_all(pool)
    .await?;
    Ok(rows
        .into_iter()
        .map(|row| TeamSummary {
            id: row.get("id"),
            name: row.get("name"),
            format: row.get("format"),
            public_token: row.get("public_token"),
            updated_at: row
                .get::<Option<NaiveDateTime>, _>("updated_at")
                .map(format_timestamp)
                .unwrap_or_else(|| format_timestamp(now_db())),
            slot_count: row.get("slot_count"),
        })
        .collect())
}

pub async fn view(pool: &PgPool, team: &TeamView) -> AppResult<TeamView> {
    Ok(TeamView {
        id: team.id,
        name: team.name.clone(),
        format: team.format.clone(),
        public_token: team.public_token.clone(),
        slots: slots(pool, team.id).await?,
    })
}

pub async fn view_by_id(pool: &PgPool, team_id: i64) -> AppResult<Option<TeamView>> {
    let row = crate::sqlx::query("SELECT id, name, format, public_token, user_id FROM teams WHERE id = $1")
        .bind(team_id)
        .fetch_optional(pool)
        .await?;
    let Some(row) = row else {
        return Ok(None);
    };
    let id: i64 = row.get("id");
    Ok(Some(TeamView {
        id,
        name: row.get("name"),
        format: row.get("format"),
        public_token: row.get("public_token"),
        slots: slots(pool, id).await?,
    }))
}

pub async fn view_for_request(pool: &PgPool, team_id: i64) -> AppResult<Option<(TeamView, i64)>> {
    let row = crate::sqlx::query("SELECT id, name, format, public_token, user_id FROM teams WHERE id = $1")
        .bind(team_id)
        .fetch_optional(pool)
        .await?;
    let Some(row) = row else {
        return Ok(None);
    };
    let user_id: i64 = row.get("user_id");
    let id: i64 = row.get("id");
    Ok(Some((
        TeamView {
            id,
            name: row.get("name"),
            format: row.get("format"),
            public_token: row.get("public_token"),
            slots: slots(pool, id).await?,
        },
        user_id,
    )))
}

pub async fn public_view(pool: &PgPool, token: &str) -> AppResult<Option<PublicTeam>> {
    let row = crate::sqlx::query("SELECT id, name, format FROM teams WHERE public_token = $1")
        .bind(token)
        .fetch_optional(pool)
        .await?;
    let Some(row) = row else {
        return Ok(None);
    };
    let id: i64 = row.get("id");
    Ok(Some(PublicTeam {
        name: row.get("name"),
        format: row.get("format"),
        slots: slots(pool, id).await?,
    }))
}

pub async fn options(pool: &PgPool) -> AppResult<TeamOptions> {
    let formats =
        crate::sqlx::query_scalar::<_, String>("SELECT DISTINCT format FROM competitive_snapshots ORDER BY format")
            .fetch_all(pool)
            .await?;
    let pokemon = crate::sqlx::query("SELECT id, name FROM pokemon ORDER BY name")
        .fetch_all(pool)
        .await?
        .into_iter()
        .map(|row| PokemonOption {
            id: row.get("id"),
            name: row.get("name"),
        })
        .collect();
    let moves = entries(pool, "moves").await?;
    let items = entries(pool, "items").await?;
    let abilities = entries(pool, "abilities").await?;
    let spreads = entries(pool, "spreads").await?;
    let natures = spreads
        .iter()
        .filter_map(|spread| spread.split(':').next())
        .map(str::to_string)
        .collect::<BTreeSet<_>>()
        .into_iter()
        .collect();
    Ok(TeamOptions {
        formats,
        pokemon,
        moves,
        items,
        abilities,
        natures,
    })
}

pub async fn banned(pool: &PgPool, format: &str) -> AppResult<Vec<BanRow>> {
    let rows = crate::sqlx::query("SELECT kind, name FROM team_format_bans WHERE format = $1")
        .bind(format)
        .fetch_all(pool)
        .await?;
    Ok(rows
        .into_iter()
        .map(|row| BanRow {
            kind: row.get("kind"),
            name: row.get("name"),
        })
        .collect())
}

pub async fn format_exists(pool: &PgPool, format: &str) -> AppResult<bool> {
    let count: i64 = crate::sqlx::query_scalar("SELECT count(*) FROM competitive_snapshots WHERE format = $1")
        .bind(format)
        .fetch_one(pool)
        .await?;
    Ok(count > 0)
}

pub async fn pokemon_exists(pool: &PgPool, name: &str) -> AppResult<bool> {
    let count: i64 = crate::sqlx::query_scalar("SELECT count(*) FROM pokemon WHERE lower(name) = lower($1)")
        .bind(name.trim())
        .fetch_one(pool)
        .await?;
    Ok(count > 0)
}

pub async fn create(pool: &PgPool, user_id: i64, draft: &TeamDraft) -> AppResult<i64> {
    let now = now_db();
    let mut tx = pool.begin().await?;
    let team_id: i64 = crate::sqlx::query_scalar(
        "INSERT INTO teams (user_id, name, format, public_token, created_at, updated_at)
         VALUES ($1, $2, $3, $4, $5, $5) RETURNING id",
    )
    .bind(user_id)
    .bind(&draft.name)
    .bind(&draft.format)
    .bind(new_public_token())
    .bind(now)
    .fetch_one(&mut *tx)
    .await?;
    write_slots(&mut tx, team_id, &draft.slots).await?;
    tx.commit().await?;
    Ok(team_id)
}

pub async fn update(pool: &PgPool, team_id: i64, draft: &TeamDraft) -> AppResult<()> {
    let mut tx = pool.begin().await?;
    crate::sqlx::query("UPDATE teams SET name = $1, format = $2, updated_at = $3 WHERE id = $4")
        .bind(&draft.name)
        .bind(&draft.format)
        .bind(now_db())
        .bind(team_id)
        .execute(&mut *tx)
        .await?;
    crate::sqlx::query("DELETE FROM team_pokemon WHERE team_id = $1")
        .bind(team_id)
        .execute(&mut *tx)
        .await?;
    write_slots(&mut tx, team_id, &draft.slots).await?;
    tx.commit().await?;
    Ok(())
}

pub async fn delete(pool: &PgPool, team_id: i64) -> AppResult<()> {
    crate::sqlx::query("DELETE FROM teams WHERE id = $1")
        .bind(team_id)
        .execute(pool)
        .await?;
    Ok(())
}

async fn write_slots(
    tx: &mut crate::sqlx::Transaction<'_, crate::sqlx::Postgres>,
    team_id: i64,
    slots: &[SlotDraft],
) -> AppResult<()> {
    for (index, slot) in slots.iter().enumerate() {
        crate::sqlx::query(
            "INSERT INTO team_pokemon (team_id, slot, species, ability, item, nature, moves, evs, ivs)
             VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9)",
        )
        .bind(team_id)
        .bind(index as i32)
        .bind(&slot.species)
        .bind(&slot.ability)
        .bind(&slot.item)
        .bind(&slot.nature)
        .bind(Json(&slot.moves))
        .bind(Json(&slot.evs))
        .bind(Json(&slot.ivs))
        .execute(&mut **tx)
        .await?;
    }
    Ok(())
}

async fn slots(pool: &PgPool, team_id: i64) -> AppResult<Vec<TeamSlot>> {
    let pokemon_ids: HashMap<String, i64> = crate::sqlx::query("SELECT id, name FROM pokemon")
        .fetch_all(pool)
        .await?
        .into_iter()
        .map(|row| (species_key(&row.get::<String, _>("name")), row.get("id")))
        .collect();
    let rows = crate::sqlx::query(
        "SELECT slot, species, ability, item, nature, moves, evs, ivs
         FROM team_pokemon WHERE team_id = $1 ORDER BY slot",
    )
    .bind(team_id)
    .fetch_all(pool)
    .await?;
    Ok(rows
        .into_iter()
        .map(|row| {
            let species: String = row.get("species");
            let moves: Json<Vec<String>> = row.get("moves");
            let evs: Json<Spread> = row.get("evs");
            let ivs: Json<Spread> = row.get("ivs");
            TeamSlot {
                slot: row.get("slot"),
                pokemon_id: pokemon_ids.get(&species_key(&species)).copied(),
                species,
                ability: row.get("ability"),
                item: row.get("item"),
                nature: row.get("nature"),
                moves: moves.0,
                evs: evs.0,
                ivs: ivs.0,
            }
        })
        .collect())
}

async fn entries(pool: &PgPool, kind: &str) -> AppResult<Vec<String>> {
    Ok(
        crate::sqlx::query_scalar("SELECT DISTINCT name FROM competitive_entries WHERE kind = $1 ORDER BY name")
            .bind(kind)
            .fetch_all(pool)
            .await?,
    )
}
