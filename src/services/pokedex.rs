use std::collections::{HashMap, HashSet};

use crate::models::{
    Ability, ElementType, Pokemon, PokemonAbility as PokemonAbilityRow, PokemonSpecies, PokemonStat as PokemonStatRow,
    PokemonType, Stat,
};
use crate::services::pokeapi::{PokemonAbility, PokemonDetail, PokemonListing, PokemonStat, PokemonSummary};

const FEATURED: [i64; 8] = [25, 6, 150, 133, 94, 448, 445, 149];

pub async fn listing(query: &str, page: u32, per_page: u32) -> laravel::Result<PokemonListing> {
    let needle = query.trim().to_lowercase();
    let page = page.max(1);
    let per_page = per_page.max(1);

    let mut builder = Pokemon::query();
    if !needle.is_empty() {
        builder = builder.filter(Pokemon::name.contains(&needle));
    }

    let total = builder.clone().count().await?;
    let rows = builder
        .order_by(Pokemon::id)
        .for_page(page as u64, per_page as u64)
        .get()
        .await?;
    let items = summaries(rows).await?;

    let total = total as u32;
    let total_pages = total.div_ceil(per_page).max(1);

    Ok(PokemonListing {
        items,
        page,
        per_page,
        total,
        total_pages,
        has_previous: page > 1,
        has_next: page < total_pages,
    })
}

pub async fn find(key: &str) -> laravel::Result<Option<PokemonDetail>> {
    let key = key.trim();
    let pokemon = match key.parse::<i64>() {
        Ok(id) => Pokemon::find(id).await?,
        Err(_) => {
            Pokemon::query()
                .filter(Pokemon::name.eq(key.to_lowercase()))
                .first()
                .await?
        }
    };

    let Some(pokemon) = pokemon else {
        return Ok(None);
    };

    let types = types_for(&[pokemon.id]).await?;
    let species = PokemonSpecies::query()
        .filter(PokemonSpecies::pokemon_id.eq(pokemon.id))
        .first()
        .await?;

    Ok(Some(PokemonDetail {
        id: pokemon.id as u32,
        name: pokemon.name,
        image: pokemon.image,
        shiny_image: pokemon.shiny_image,
        types: types.get(&pokemon.id).cloned().unwrap_or_default(),
        abilities: abilities_for(pokemon.id).await?,
        stats: stats_for(pokemon.id).await?,
        height_m: pokemon.height_m as f32,
        weight_kg: pokemon.weight_kg as f32,
        base_experience: pokemon.base_experience.map(|value| value as u32),
        genus: species.as_ref().and_then(|species| species.genus.clone()),
        flavor_text: species.as_ref().and_then(|species| species.flavor_text.clone()),
    }))
}

pub async fn featured() -> laravel::Result<Vec<PokemonSummary>> {
    let rows = Pokemon::query()
        .filter(Pokemon::id.is_in(FEATURED.to_vec()))
        .get()
        .await?;

    if rows.is_empty() {
        return Ok(Vec::new());
    }

    let mut summaries = summaries(rows).await?;
    let mut by_id: HashMap<u32, PokemonSummary> = summaries.drain(..).map(|summary| (summary.id, summary)).collect();

    Ok(FEATURED.iter().filter_map(|id| by_id.remove(&(*id as u32))).collect())
}

async fn summaries(rows: Vec<Pokemon>) -> laravel::Result<Vec<PokemonSummary>> {
    let ids: Vec<i64> = rows.iter().map(|pokemon| pokemon.id).collect();
    let types = types_for(&ids).await?;

    Ok(rows
        .into_iter()
        .map(|pokemon| PokemonSummary {
            id: pokemon.id as u32,
            name: pokemon.name,
            image: pokemon.image,
            types: types.get(&pokemon.id).cloned().unwrap_or_default(),
        })
        .collect())
}

async fn types_for(ids: &[i64]) -> laravel::Result<HashMap<i64, Vec<String>>> {
    if ids.is_empty() {
        return Ok(HashMap::new());
    }

    let pivots = PokemonType::query()
        .filter(PokemonType::pokemon_id.is_in(ids.to_vec()))
        .order_by(PokemonType::slot)
        .get()
        .await?;

    if pivots.is_empty() {
        return Ok(HashMap::new());
    }

    let type_ids: Vec<i64> = pivots
        .iter()
        .map(|pivot| pivot.type_id)
        .collect::<HashSet<_>>()
        .into_iter()
        .collect();
    let names: HashMap<i64, String> = ElementType::query()
        .filter(ElementType::id.is_in(type_ids))
        .get()
        .await?
        .into_iter()
        .map(|kind| (kind.id, kind.name))
        .collect();

    let mut by_pokemon: HashMap<i64, Vec<String>> = HashMap::new();
    for pivot in pivots {
        if let Some(name) = names.get(&pivot.type_id) {
            by_pokemon.entry(pivot.pokemon_id).or_default().push(name.clone());
        }
    }

    Ok(by_pokemon)
}

async fn abilities_for(pokemon_id: i64) -> laravel::Result<Vec<PokemonAbility>> {
    let pivots = PokemonAbilityRow::query()
        .filter(PokemonAbilityRow::pokemon_id.eq(pokemon_id))
        .order_by(PokemonAbilityRow::slot)
        .get()
        .await?;

    if pivots.is_empty() {
        return Ok(Vec::new());
    }

    let ability_ids: Vec<i64> = pivots
        .iter()
        .map(|pivot| pivot.ability_id)
        .collect::<HashSet<_>>()
        .into_iter()
        .collect();
    let names: HashMap<i64, String> = Ability::query()
        .filter(Ability::id.is_in(ability_ids))
        .get()
        .await?
        .into_iter()
        .map(|ability| (ability.id, ability.name))
        .collect();

    Ok(pivots
        .into_iter()
        .filter_map(|pivot| {
            names.get(&pivot.ability_id).map(|name| PokemonAbility {
                name: name.clone(),
                is_hidden: pivot.is_hidden,
            })
        })
        .collect())
}

async fn stats_for(pokemon_id: i64) -> laravel::Result<Vec<PokemonStat>> {
    let pivots = PokemonStatRow::query()
        .filter(PokemonStatRow::pokemon_id.eq(pokemon_id))
        .order_by(PokemonStatRow::sort_order)
        .get()
        .await?;

    if pivots.is_empty() {
        return Ok(Vec::new());
    }

    let stat_ids: Vec<i64> = pivots
        .iter()
        .map(|pivot| pivot.stat_id)
        .collect::<HashSet<_>>()
        .into_iter()
        .collect();
    let names: HashMap<i64, String> = Stat::query()
        .filter(Stat::id.is_in(stat_ids))
        .get()
        .await?
        .into_iter()
        .map(|stat| (stat.id, stat.name))
        .collect();

    Ok(pivots
        .into_iter()
        .filter_map(|pivot| {
            names.get(&pivot.stat_id).map(|name| PokemonStat {
                name: name.clone(),
                value: pivot.value as u32,
            })
        })
        .collect())
}
