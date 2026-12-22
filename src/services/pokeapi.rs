use std::time::Duration;

use serde::{Deserialize, Serialize};

use crate::services::http::{self, HttpFailure};

const BASE_URL: &str = "https://pokeapi.co/api/v2";

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PokemonAbility {
    pub name: String,
    pub is_hidden: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PokemonStat {
    pub name: String,
    pub value: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PokemonMoveInfo {
    pub name: String,
    pub level: Option<u32>,
    pub method: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PokemonDetail {
    pub id: u32,
    pub name: String,
    pub image: String,
    pub shiny_image: Option<String>,
    pub types: Vec<String>,
    pub abilities: Vec<PokemonAbility>,
    pub stats: Vec<PokemonStat>,
    pub height_m: f32,
    pub weight_kg: f32,
    pub base_experience: Option<u32>,
    pub genus: Option<String>,
    pub flavor_text: Option<String>,
}

pub async fn pokemon_names() -> Result<Vec<String>, String> {
    let list: RawList = http::get_json(&format!("{BASE_URL}/pokemon?limit=100000&offset=0"))
        .await
        .map_err(|_| "Falha ao listar Pokémon na PokéAPI.".to_string())?;
    Ok(list.results.into_iter().map(|resource| resource.name).collect())
}

pub async fn fetch_detail(key: &str) -> Result<Option<PokemonDetail>, String> {
    let key = key.trim().to_lowercase();
    let raw = match http::get_json::<RawPokemon>(&format!("{BASE_URL}/pokemon/{key}")).await {
        Ok(raw) => raw,
        Err(HttpFailure::Status(404)) => return Ok(None),
        Err(_) => return Err(format!("Falha ao buscar {key} na PokéAPI.")),
    };
    let species = http::get_json::<RawSpecies>(&format!("{BASE_URL}/pokemon-species/{}", raw.id))
        .await
        .ok();
    Ok(Some(detail_from(raw, species)))
}

pub async fn fetch_moves(key: &str) -> Vec<PokemonMoveInfo> {
    let url = format!("{BASE_URL}/pokemon/{}", key.trim().to_lowercase());
    let Ok(client) = reqwest::Client::builder().timeout(Duration::from_secs(8)).build() else {
        return Vec::new();
    };
    let Ok(response) = client.get(&url).send().await else {
        return Vec::new();
    };
    if !response.status().is_success() {
        return Vec::new();
    }
    let Ok(raw) = response.json::<RawPokemon>().await else {
        return Vec::new();
    };
    moves_from(&raw)
}

fn moves_from(raw: &RawPokemon) -> Vec<PokemonMoveInfo> {
    let mut by_name: std::collections::HashMap<String, PokemonMoveInfo> = std::collections::HashMap::new();
    for slot in &raw.moves {
        let Some(detail) = slot
            .version_group_details
            .iter()
            .max_by_key(|detail| detail.level_learned_at)
            .or_else(|| slot.version_group_details.first())
        else {
            continue;
        };
        let name = slot.kind.name.replace('-', " ");
        let level = (detail.level_learned_at > 0).then_some(detail.level_learned_at);
        let method = detail.move_learn_method.name.replace('-', " ");
        let entry = by_name.entry(name.clone()).or_insert_with(|| PokemonMoveInfo {
            name,
            level,
            method: method.clone(),
        });
        if level.is_some() && (entry.level.is_none() || level < entry.level) {
            entry.level = level;
            entry.method = method;
        }
    }
    let mut moves: Vec<PokemonMoveInfo> = by_name.into_values().collect();
    moves.sort_by(|left, right| {
        left.level
            .unwrap_or(u32::MAX)
            .cmp(&right.level.unwrap_or(u32::MAX))
            .then(left.name.cmp(&right.name))
    });
    moves
}

fn detail_from(raw: RawPokemon, species: Option<RawSpecies>) -> PokemonDetail {
    let image = official_artwork(&raw)
        .or_else(|| raw.sprites.front_default.clone())
        .unwrap_or_default();
    let shiny_image = official_shiny_artwork(&raw).or_else(|| raw.sprites.front_shiny.clone());
    PokemonDetail {
        id: raw.id,
        name: raw.name,
        image,
        shiny_image,
        types: raw.types.into_iter().map(|slot| slot.kind.name).collect(),
        abilities: raw
            .abilities
            .into_iter()
            .map(|slot| PokemonAbility {
                name: slot.ability.name,
                is_hidden: slot.is_hidden,
            })
            .collect(),
        stats: raw
            .stats
            .into_iter()
            .map(|slot| PokemonStat {
                name: slot.stat.name,
                value: slot.base_stat,
            })
            .collect(),
        height_m: raw.height as f32 / 10.0,
        weight_kg: raw.weight as f32 / 10.0,
        base_experience: raw.base_experience,
        genus: species.as_ref().and_then(english_genus),
        flavor_text: species.as_ref().and_then(english_flavor_text),
    }
}

fn official_artwork(raw: &RawPokemon) -> Option<String> {
    raw.sprites
        .other
        .as_ref()
        .and_then(|other| other.official_artwork.as_ref())
        .and_then(|artwork| artwork.front_default.clone())
}

fn official_shiny_artwork(raw: &RawPokemon) -> Option<String> {
    raw.sprites
        .other
        .as_ref()
        .and_then(|other| other.official_artwork.as_ref())
        .and_then(|artwork| artwork.front_shiny.clone())
}

fn english_genus(species: &RawSpecies) -> Option<String> {
    species
        .genera
        .iter()
        .find(|entry| entry.language.name == "en")
        .map(|entry| entry.genus.clone())
}

fn english_flavor_text(species: &RawSpecies) -> Option<String> {
    species
        .flavor_text_entries
        .iter()
        .find(|entry| entry.language.name == "en")
        .map(|entry| clean_text(&entry.flavor_text))
}

fn clean_text(text: &str) -> String {
    text.replace(['\n', '\u{0c}'], " ")
        .replace('\u{ad}', "")
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

#[derive(Debug, Deserialize)]
struct RawNamedResource {
    name: String,
}

#[derive(Debug, Deserialize)]
struct RawList {
    results: Vec<RawNamedResource>,
}

#[derive(Debug, Deserialize)]
struct RawPokemon {
    id: u32,
    name: String,
    height: u32,
    weight: u32,
    base_experience: Option<u32>,
    types: Vec<RawTypeSlot>,
    abilities: Vec<RawAbilitySlot>,
    stats: Vec<RawStatSlot>,
    #[serde(default)]
    moves: Vec<RawMoveSlot>,
    sprites: RawSprites,
}

#[derive(Debug, Deserialize)]
struct RawTypeSlot {
    #[serde(rename = "type")]
    kind: RawNamedResource,
}

#[derive(Debug, Deserialize)]
struct RawAbilitySlot {
    is_hidden: bool,
    ability: RawNamedResource,
}

#[derive(Debug, Deserialize)]
struct RawStatSlot {
    base_stat: u32,
    stat: RawNamedResource,
}

#[derive(Debug, Deserialize)]
struct RawSprites {
    front_default: Option<String>,
    front_shiny: Option<String>,
    other: Option<RawOtherSprites>,
}

#[derive(Debug, Deserialize)]
struct RawOtherSprites {
    #[serde(rename = "official-artwork")]
    official_artwork: Option<RawArtwork>,
}

#[derive(Debug, Deserialize)]
struct RawArtwork {
    front_default: Option<String>,
    front_shiny: Option<String>,
}

#[derive(Debug, Deserialize)]
struct RawMoveSlot {
    #[serde(rename = "move")]
    kind: RawNamedResource,
    #[serde(default)]
    version_group_details: Vec<RawMoveVersion>,
}

#[derive(Debug, Deserialize)]
struct RawMoveVersion {
    level_learned_at: u32,
    move_learn_method: RawNamedResource,
}

#[derive(Debug, Deserialize)]
struct RawSpecies {
    genera: Vec<RawGenus>,
    flavor_text_entries: Vec<RawFlavorText>,
}

#[derive(Debug, Deserialize)]
struct RawGenus {
    genus: String,
    language: RawNamedResource,
}

#[derive(Debug, Deserialize)]
struct RawFlavorText {
    flavor_text: String,
    language: RawNamedResource,
}
