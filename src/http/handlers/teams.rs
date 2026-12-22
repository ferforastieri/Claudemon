use std::collections::HashSet;

use laravel::prelude::*;
use laravel::validation::InvalidInput;
use serde_json::{Value, json};

use crate::models::{CompetitiveSnapshot, Pokemon, StatSpread, Team, TeamPolicy};
use crate::services::damage::{self as damage_engine, DamageResult, TeamAnalysis};
use crate::services::teams::{self, SlotDraft, TeamDraft};

#[laravel::input]
pub struct EvInput {
    #[validate(min_value(0), max_value(252))]
    hp: i32,
    #[validate(min_value(0), max_value(252))]
    atk: i32,
    #[validate(min_value(0), max_value(252))]
    def: i32,
    #[validate(min_value(0), max_value(252))]
    spa: i32,
    #[validate(min_value(0), max_value(252))]
    spd: i32,
    #[validate(min_value(0), max_value(252))]
    spe: i32,
}

#[laravel::input]
pub struct IvInput {
    #[validate(min_value(0), max_value(31))]
    hp: i32,
    #[validate(min_value(0), max_value(31))]
    atk: i32,
    #[validate(min_value(0), max_value(31))]
    def: i32,
    #[validate(min_value(0), max_value(31))]
    spa: i32,
    #[validate(min_value(0), max_value(31))]
    spd: i32,
    #[validate(min_value(0), max_value(31))]
    spe: i32,
}

#[laravel::input]
pub struct TeamSlotInput {
    #[validate(required, exists(Pokemon::name))]
    species: String,
    #[validate(required, max_length(80))]
    ability: String,
    #[validate(required, max_length(80))]
    item: String,
    #[validate(required, max_length(40))]
    nature: String,
    #[validate(required, min_items(1), max_items(4), each(required, max_length(60)))]
    moves: Vec<String>,
    evs: EvInput,
    ivs: IvInput,
}

#[laravel::input]
#[validate(authenticated)]
pub struct TeamInput {
    #[validate(required, max_length(80))]
    name: String,
    #[validate(required, exists(CompetitiveSnapshot::format))]
    format: String,
    #[validate(required, min_items(1), max_items(6))]
    slots: Vec<TeamSlotInput>,
}

pub async fn index(user: Authenticated<crate::models::User>) -> laravel::Result<Json<Value>> {
    let teams = teams::list(user.id).await?;

    Ok(Json(json!({ "teams": teams })))
}

pub async fn create_form() -> laravel::Result<Json<Value>> {
    let options = teams::options().await?;

    Ok(Json(json!({
        "options": options,
        "team": Option::<serde_json::Value>::None,
    })))
}

pub async fn store(
    user: Authenticated<crate::models::User>,
    Valid(form): Valid<TeamInput>,
) -> laravel::Result<Json<Value>> {
    let draft = draft(form);
    validate_draft(&draft).await?;
    let team = teams::create(user.id, &draft).await?;

    Ok(Json(json!({
        "status": "Time criado.",
        "redirect": format!("/times/{}", team.id),
    })))
}

pub async fn show(user: Authenticated<crate::models::User>, team: Team) -> laravel::Result<Json<Value>> {
    user.authorize(TeamPolicy::view, &team).await?;
    let team = teams::view(&team).await?;

    Ok(Json(json!({ "team": team })))
}

pub async fn edit(user: Authenticated<crate::models::User>, team: Team) -> laravel::Result<Json<Value>> {
    user.authorize(TeamPolicy::update, &team).await?;
    let options = teams::options().await?;
    let team = teams::view(&team).await?;

    Ok(Json(json!({
        "options": options,
        "team": team,
    })))
}

pub async fn update(
    user: Authenticated<crate::models::User>,
    mut team: Team,
    Valid(form): Valid<TeamInput>,
) -> laravel::Result<Json<Value>> {
    user.authorize(TeamPolicy::update, &team).await?;
    let draft = draft(form);
    validate_draft(&draft).await?;
    teams::update(&mut team, &draft).await?;

    Ok(Json(json!({
        "status": "Time atualizado.",
        "redirect": format!("/times/{}", team.id),
    })))
}

pub async fn destroy(user: Authenticated<crate::models::User>, team: Team) -> laravel::Result<Json<Value>> {
    user.authorize(TeamPolicy::delete, &team).await?;
    team.delete().await?;

    Ok(Json(json!({
        "status": "Time excluído.",
        "redirect": "/times",
    })))
}

#[laravel::input]
#[validate(authenticated)]
pub struct DamageInput {
    #[validate(required, min_value(0), max_value(5))]
    slot: i32,
    #[validate(required, max_length(60))]
    move_name: String,
    #[validate(required, exists(Pokemon::name))]
    defender: String,
    #[serde(default)]
    weather: String,
    #[serde(default)]
    terrain: String,
    #[serde(default)]
    critical: bool,
}

pub async fn analysis(user: Authenticated<crate::models::User>, team: Team) -> laravel::Result<Json<Value>> {
    user.authorize(TeamPolicy::view, &team).await?;
    analysis_page(&team, None).await
}

pub async fn damage(
    user: Authenticated<crate::models::User>,
    team: Team,
    Valid(form): Valid<DamageInput>,
) -> laravel::Result<Json<Value>> {
    user.authorize(TeamPolicy::view, &team).await?;
    let view = teams::view(&team).await?;
    let Some(slot) = view.slots.iter().find(|slot| slot.slot == form.slot) else {
        laravel::validation::invalid!(slot => "Escolha um slot válido do time.");
    };

    if !slot
        .moves
        .iter()
        .any(|move_name| move_name.eq_ignore_ascii_case(&form.move_name))
    {
        laravel::validation::invalid!(move_name => "Escolha um move que esteja no slot selecionado.");
    }

    let weather = form.weather.trim().to_lowercase();
    let terrain = form.terrain.trim().to_lowercase();

    if !matches!(weather.as_str(), "" | "none" | "sun" | "rain" | "sand" | "snow") {
        laravel::validation::invalid!(weather => "Clima inválido.");
    }
    if !matches!(
        terrain.as_str(),
        "" | "none" | "electric" | "grassy" | "psychic" | "misty"
    ) {
        laravel::validation::invalid!(terrain => "Terreno inválido.");
    }

    let result = damage_engine::calculate(
        slot,
        &form.defender,
        &form.move_name,
        if weather.is_empty() { "none" } else { &weather },
        if terrain.is_empty() { "none" } else { &terrain },
        form.critical,
    )
    .await?;

    analysis_page(&team, Some(result)).await
}

pub async fn public_show(Params(token): Params<String>) -> laravel::Result<Json<Value>> {
    let team = teams::public_view(&token).await?.ok_or_else(|| laravel::abort(404))?;

    Ok(Json(json!({ "team": team })))
}

fn draft(form: TeamInput) -> TeamDraft {
    TeamDraft {
        name: form.name,
        format: form.format,
        slots: form
            .slots
            .into_iter()
            .map(|slot| SlotDraft {
                species: slot.species,
                ability: slot.ability,
                item: slot.item,
                nature: slot.nature,
                moves: slot.moves,
                evs: StatSpread {
                    hp: slot.evs.hp,
                    atk: slot.evs.atk,
                    def: slot.evs.def,
                    spa: slot.evs.spa,
                    spd: slot.evs.spd,
                    spe: slot.evs.spe,
                },
                ivs: StatSpread {
                    hp: slot.ivs.hp,
                    atk: slot.ivs.atk,
                    def: slot.ivs.def,
                    spa: slot.ivs.spa,
                    spd: slot.ivs.spd,
                    spe: slot.ivs.spe,
                },
            })
            .collect(),
    }
}

async fn validate_draft(draft: &TeamDraft) -> laravel::Result<()> {
    let mut errors = InvalidInput::new();
    let bans = teams::banned(&draft.format).await?;
    let banned_species: HashSet<String> = bans
        .iter()
        .filter(|ban| ban.kind == "pokemon")
        .map(|ban| ban.name.to_lowercase())
        .collect();
    let banned_items: HashSet<String> = bans
        .iter()
        .filter(|ban| ban.kind == "item")
        .map(|ban| ban.name.to_lowercase())
        .collect();
    let item_clause = draft.format.to_lowercase().contains("vgc") || draft.format.to_lowercase().contains("doubles");
    let mut species_seen = HashSet::new();
    let mut items_seen = HashSet::new();

    for (index, slot) in draft.slots.iter().enumerate() {
        let species = slot.species.to_lowercase();
        let item = slot.item.to_lowercase();

        if !species_seen.insert(species.clone()) {
            errors.add(
                format!("slots.{index}.species"),
                "Cláusula de espécie: use no máximo um Pokémon de cada espécie.",
            );
        }

        if banned_species.contains(&species) {
            errors.add(
                format!("slots.{index}.species"),
                format!("{} está banido neste formato.", slot.species),
            );
        }

        if item_clause && !items_seen.insert(item.clone()) {
            errors.add(
                format!("slots.{index}.item"),
                "Cláusula de item: cada item pode aparecer uma única vez.",
            );
        }

        if banned_items.contains(&item) {
            errors.add(
                format!("slots.{index}.item"),
                format!("{} está banido neste formato.", slot.item),
            );
        }

        if slot.evs.total() > 508 {
            errors.add(format!("slots.{index}.evs"), "A soma dos EVs deve ser no máximo 508.");
        }
    }

    if errors.is_empty() { Ok(()) } else { Err(errors.into()) }
}

async fn analysis_page(team: &Team, result: Option<DamageResult>) -> laravel::Result<Json<Value>> {
    let view = teams::view(team).await?;
    let analysis: TeamAnalysis = damage_engine::analyze(&view).await?;
    let options = teams::options().await?;

    Ok(Json(json!({
        "team": view,
        "analysis": analysis,
        "pokemon": options.pokemon,
        "result": result,
    })))
}
