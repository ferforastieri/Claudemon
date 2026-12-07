use std::collections::BTreeSet;

use laravel::db::{self, Json};
use laravel::model::{create, update};
use laravel::time::Timestamp;
use serde::Serialize;

use crate::models::{CompetitiveEntry, CompetitiveSnapshot, Pokemon, StatSpread, Team, TeamPokemon};
use crate::services::species_key;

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
    pub evs: StatSpread,
    pub ivs: StatSpread,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TeamSummary {
    pub id: i64,
    pub name: String,
    pub format: String,
    pub public_token: String,
    pub updated_at: Timestamp,
    pub slot_count: i64,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SlotView {
    pub slot: i32,
    pub species: String,
    pub pokemon_id: Option<i64>,
    pub ability: String,
    pub item: String,
    pub nature: String,
    pub moves: Vec<String>,
    pub evs: StatSpread,
    pub ivs: StatSpread,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TeamView {
    pub id: i64,
    pub name: String,
    pub format: String,
    pub public_token: String,
    pub slots: Vec<SlotView>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PublicTeam {
    pub name: String,
    pub format: String,
    pub slots: Vec<SlotView>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PokemonOption {
    pub id: i64,
    pub name: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TeamOptions {
    pub formats: Vec<String>,
    pub pokemon: Vec<PokemonOption>,
    pub moves: Vec<String>,
    pub items: Vec<String>,
    pub abilities: Vec<String>,
    pub natures: Vec<String>,
}

pub async fn list(user_id: u64) -> laravel::Result<Vec<TeamSummary>> {
    let teams = Team::query()
        .filter(Team::user_id.eq(user_id))
        .order_by(Team::updated_at.desc())
        .get()
        .await?;
    let mut summaries = Vec::with_capacity(teams.len());

    for team in teams {
        let slot_count = TeamPokemon::query()
            .filter(TeamPokemon::team_id.eq(team.id))
            .count()
            .await?;

        summaries.push(TeamSummary {
            id: team.id,
            name: team.name,
            format: team.format,
            public_token: team.public_token,
            updated_at: team.updated_at,
            slot_count: slot_count as i64,
        });
    }

    Ok(summaries)
}

pub async fn view(team: &Team) -> laravel::Result<TeamView> {
    Ok(TeamView {
        id: team.id,
        name: team.name.clone(),
        format: team.format.clone(),
        public_token: team.public_token.clone(),
        slots: slots(team.id).await?,
    })
}

pub async fn public_view(token: &str) -> laravel::Result<Option<PublicTeam>> {
    let Some(team) = Team::query().filter(Team::public_token.eq(token)).first().await? else {
        return Ok(None);
    };

    Ok(Some(PublicTeam {
        name: team.name,
        format: team.format,
        slots: slots(team.id).await?,
    }))
}

pub async fn options() -> laravel::Result<TeamOptions> {
    let formats = CompetitiveSnapshot::query()
        .distinct()
        .pluck(CompetitiveSnapshot::format)
        .await?;
    let pokemon = Pokemon::query()
        .order_by(Pokemon::name)
        .get()
        .await?
        .into_iter()
        .map(|pokemon| PokemonOption {
            id: pokemon.id,
            name: pokemon.name,
        })
        .collect();
    let moves = entries("moves").await?;
    let items = entries("items").await?;
    let abilities = entries("abilities").await?;
    let spreads = entries("spreads").await?;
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

pub async fn create(user_id: u64, draft: &TeamDraft) -> laravel::Result<Team> {
    db::transaction(async |_| {
        let team = create!(Team {
            user_id,
            name: &draft.name,
            format: &draft.format,
            public_token: crate::models::new_public_token(),
        })
        .await?;

        write_slots(team.id, &draft.slots).await?;

        Ok(team)
    })
    .await
}

pub async fn update(team: &mut Team, draft: &TeamDraft) -> laravel::Result<()> {
    db::transaction(async |_| {
        update!(team {
            name: &draft.name,
            format: &draft.format,
        })
        .await?;

        TeamPokemon::query()
            .filter(TeamPokemon::team_id.eq(team.id))
            .delete()
            .await?;
        write_slots(team.id, &draft.slots).await?;

        Ok(())
    })
    .await
}

pub async fn banned(format: &str) -> laravel::Result<Vec<crate::models::TeamFormatBan>> {
    crate::models::TeamFormatBan::query()
        .filter(crate::models::TeamFormatBan::format.eq(format))
        .get()
        .await
}

async fn write_slots(team_id: i64, slots: &[SlotDraft]) -> laravel::Result<()> {
    for (index, slot) in slots.iter().enumerate() {
        create!(TeamPokemon {
            team_id,
            slot: index as i32,
            species: &slot.species,
            ability: &slot.ability,
            item: &slot.item,
            nature: &slot.nature,
            moves: Json(slot.moves.clone()),
            evs: slot.evs.clone(),
            ivs: slot.ivs.clone(),
        })
        .await?;
    }

    Ok(())
}

async fn slots(team_id: i64) -> laravel::Result<Vec<SlotView>> {
    let pokemon_ids: std::collections::HashMap<String, i64> = Pokemon::query()
        .get()
        .await?
        .into_iter()
        .map(|pokemon| (species_key(&pokemon.name), pokemon.id))
        .collect();

    Ok(TeamPokemon::query()
        .filter(TeamPokemon::team_id.eq(team_id))
        .order_by(TeamPokemon::slot)
        .get()
        .await?
        .into_iter()
        .map(|slot| SlotView {
            slot: slot.slot,
            pokemon_id: pokemon_ids.get(&species_key(&slot.species)).copied(),
            species: slot.species,
            ability: slot.ability,
            item: slot.item,
            nature: slot.nature,
            moves: slot.moves.0,
            evs: slot.evs,
            ivs: slot.ivs,
        })
        .collect())
}

async fn entries(kind: &str) -> laravel::Result<Vec<String>> {
    CompetitiveEntry::query()
        .filter(CompetitiveEntry::kind.eq(kind))
        .distinct()
        .pluck(CompetitiveEntry::name)
        .await
}
