use std::collections::{BTreeSet, HashMap};

use serde::Serialize;

use crate::models::{ElementType, Pokemon, PokemonStat, PokemonType, Stat, StatSpread};
use crate::services::teams::{SlotView, TeamView};

const TYPE_NAMES: [&str; 18] = [
    "normal", "fire", "water", "electric", "grass", "ice", "fighting", "poison", "ground", "flying", "psychic", "bug",
    "rock", "ghost", "dragon", "dark", "steel", "fairy",
];

const CHART: [[f64; 18]; 18] = [
    [
        1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 0.5, 0.0, 1.0, 1.0, 0.5, 1.0,
    ],
    [
        1.0, 0.5, 0.5, 1.0, 2.0, 2.0, 1.0, 1.0, 1.0, 1.0, 1.0, 2.0, 0.5, 1.0, 0.5, 1.0, 2.0, 1.0,
    ],
    [
        1.0, 2.0, 0.5, 1.0, 0.5, 1.0, 1.0, 1.0, 2.0, 1.0, 1.0, 1.0, 2.0, 1.0, 0.5, 1.0, 1.0, 1.0,
    ],
    [
        1.0, 1.0, 2.0, 0.5, 0.5, 1.0, 1.0, 1.0, 0.0, 2.0, 1.0, 1.0, 1.0, 1.0, 0.5, 1.0, 1.0, 1.0,
    ],
    [
        1.0, 0.5, 2.0, 1.0, 0.5, 1.0, 1.0, 0.5, 2.0, 0.5, 1.0, 0.5, 2.0, 1.0, 0.5, 1.0, 0.5, 1.0,
    ],
    [
        1.0, 0.5, 0.5, 1.0, 2.0, 0.5, 1.0, 1.0, 2.0, 2.0, 1.0, 1.0, 1.0, 1.0, 2.0, 1.0, 0.5, 1.0,
    ],
    [
        2.0, 1.0, 1.0, 1.0, 1.0, 2.0, 1.0, 0.5, 1.0, 0.5, 0.5, 0.5, 2.0, 0.0, 1.0, 2.0, 2.0, 0.5,
    ],
    [
        1.0, 1.0, 1.0, 1.0, 2.0, 1.0, 1.0, 0.5, 0.5, 1.0, 1.0, 1.0, 0.5, 0.5, 1.0, 1.0, 0.0, 2.0,
    ],
    [
        1.0, 2.0, 1.0, 2.0, 0.5, 1.0, 1.0, 2.0, 1.0, 0.0, 1.0, 0.5, 2.0, 1.0, 1.0, 1.0, 2.0, 1.0,
    ],
    [
        1.0, 1.0, 1.0, 0.5, 2.0, 1.0, 2.0, 1.0, 1.0, 1.0, 1.0, 2.0, 0.5, 1.0, 1.0, 1.0, 0.5, 1.0,
    ],
    [
        1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 2.0, 2.0, 1.0, 1.0, 0.5, 1.0, 1.0, 1.0, 1.0, 0.0, 0.5, 1.0,
    ],
    [
        1.0, 0.5, 1.0, 1.0, 2.0, 1.0, 0.5, 0.5, 1.0, 0.5, 2.0, 1.0, 1.0, 0.5, 1.0, 2.0, 0.5, 0.5,
    ],
    [
        1.0, 2.0, 1.0, 1.0, 1.0, 2.0, 0.5, 1.0, 0.5, 2.0, 1.0, 2.0, 1.0, 1.0, 1.0, 1.0, 0.5, 1.0,
    ],
    [
        0.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 2.0, 1.0, 1.0, 2.0, 1.0, 0.5, 1.0, 1.0,
    ],
    [
        1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 2.0, 1.0, 0.5, 0.0,
    ],
    [
        1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 0.5, 1.0, 1.0, 1.0, 2.0, 1.0, 1.0, 2.0, 1.0, 0.5, 1.0, 0.5,
    ],
    [
        1.0, 0.5, 0.5, 0.5, 1.0, 2.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 2.0, 1.0, 1.0, 1.0, 0.5, 2.0,
    ],
    [
        1.0, 0.5, 1.0, 1.0, 1.0, 1.0, 2.0, 0.5, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 2.0, 2.0, 0.5, 1.0,
    ],
];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MoveCategory {
    Physical,
    Special,
}

#[derive(Debug, Clone)]
pub struct MoveSpec {
    pub name: &'static str,
    pub move_type: &'static str,
    pub category: MoveCategory,
    pub power: u32,
}

#[derive(Debug, Clone, Default)]
struct BaseStats {
    hp: i32,
    atk: i32,
    def: i32,
    spa: i32,
    spd: i32,
    spe: i32,
}

#[derive(Debug, Clone)]
struct Profile {
    id: i64,
    name: String,
    types: Vec<String>,
    stats: BaseStats,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SlotAnalysis {
    pub slot: i32,
    pub species: String,
    pub pokemon_id: Option<i64>,
    pub types: Vec<String>,
    pub weaknesses: Vec<String>,
    pub resistances: Vec<String>,
    pub immunities: Vec<String>,
    pub speed: i32,
    pub offensive_coverage: Vec<String>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SpeedTier {
    pub species: String,
    pub pokemon_id: Option<i64>,
    pub speed: i32,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TeamAnalysis {
    pub slots: Vec<SlotAnalysis>,
    pub speed_tiers: Vec<SpeedTier>,
    pub coverage: Vec<String>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DamageResult {
    pub attacker: String,
    pub defender: String,
    pub move_name: String,
    pub move_type: String,
    pub category: String,
    pub power: u32,
    pub effectiveness: f64,
    pub stab: f64,
    pub critical: bool,
    pub damage_min: i32,
    pub damage_max: i32,
    pub defender_hp: i32,
    pub percent_min: f64,
    pub percent_max: f64,
    pub ko: bool,
    pub notes: Vec<String>,
}

pub async fn analyze(team: &TeamView) -> laravel::Result<TeamAnalysis> {
    let mut slots = Vec::with_capacity(team.slots.len());
    let mut speed_tiers = Vec::with_capacity(team.slots.len());
    let mut team_coverage = BTreeSet::new();

    for slot in &team.slots {
        let profile = profile(&slot.species).await?;
        let speed = stat(&profile.stats, &slot.evs, &slot.ivs, &slot.nature, StatKind::Spe);
        let mut weaknesses = Vec::new();
        let mut resistances = Vec::new();
        let mut immunities = Vec::new();

        for attack_type in TYPE_NAMES {
            let multiplier = effectiveness(attack_type, &profile.types);

            if multiplier > 1.0 {
                weaknesses.push(attack_type.to_string());
            } else if multiplier == 0.0 {
                immunities.push(attack_type.to_string());
            } else if multiplier < 1.0 {
                resistances.push(attack_type.to_string());
            }
        }

        let mut coverage = BTreeSet::new();
        for move_name in &slot.moves {
            if let Some(spec) = move_spec(move_name) {
                for defend_type in TYPE_NAMES {
                    if effectiveness(spec.move_type, &[defend_type.to_string()]) > 1.0 {
                        coverage.insert(defend_type.to_string());
                    }
                }
            }
        }
        team_coverage.extend(coverage.iter().cloned());

        speed_tiers.push(SpeedTier {
            species: slot.species.clone(),
            pokemon_id: Some(profile.id),
            speed,
        });
        slots.push(SlotAnalysis {
            slot: slot.slot,
            species: slot.species.clone(),
            pokemon_id: Some(profile.id),
            types: profile.types,
            weaknesses,
            resistances,
            immunities,
            speed,
            offensive_coverage: coverage.into_iter().collect(),
        });
    }

    speed_tiers.sort_by_key(|tier| std::cmp::Reverse(tier.speed));

    Ok(TeamAnalysis {
        slots,
        speed_tiers,
        coverage: team_coverage.into_iter().collect(),
    })
}

pub async fn calculate(
    attacker: &SlotView,
    defender_name: &str,
    move_name: &str,
    weather: &str,
    terrain: &str,
    critical: bool,
) -> laravel::Result<DamageResult> {
    let Some(spec) = move_spec(move_name) else {
        return Err(laravel::abort_with(
            422,
            "Move não suportado pelo cálculo determinístico.",
        ));
    };
    let attacker_profile = profile(&attacker.species).await?;
    let defender_profile = profile(defender_name).await?;
    let attack = stat(
        &attacker_profile.stats,
        &attacker.evs,
        &attacker.ivs,
        &attacker.nature,
        match spec.category {
            MoveCategory::Physical => StatKind::Atk,
            MoveCategory::Special => StatKind::Spa,
        },
    );
    let defense = match spec.category {
        MoveCategory::Physical => defender_profile.stats.def,
        MoveCategory::Special => defender_profile.stats.spd,
    };
    let defender_hp = hp(&defender_profile.stats);
    let effectiveness = effectiveness(spec.move_type, &defender_profile.types);
    let stab = if attacker_profile.types.iter().any(|kind| kind == spec.move_type) {
        if attacker.ability.eq_ignore_ascii_case("adaptability") {
            2.0
        } else {
            1.5
        }
    } else {
        1.0
    };
    let attack = attack as f64;
    let mut attack_modifier = 1.0;
    let mut notes = Vec::new();

    if attacker.ability.eq_ignore_ascii_case("hugepower") || attacker.ability.eq_ignore_ascii_case("purepower") {
        attack_modifier *= 2.0;
        notes.push("Habilidade Huge Power/Pure Power dobrou o Ataque.".to_string());
    }
    if attacker.ability.eq_ignore_ascii_case("guts") {
        attack_modifier *= 1.5;
        notes.push("Habilidade Guts aumentou o Ataque em 1,5x.".to_string());
    }
    if attacker.item.eq_ignore_ascii_case("lifeorb") {
        attack_modifier *= 1.3;
        notes.push("Life Orb aumentou o dano em 1,3x.".to_string());
    }
    if attacker.item.eq_ignore_ascii_case("choiceband") && spec.category == MoveCategory::Physical {
        attack_modifier *= 1.5;
        notes.push("Choice Band aumentou o Ataque em 1,5x.".to_string());
    }
    if attacker.item.eq_ignore_ascii_case("choicespecs") && spec.category == MoveCategory::Special {
        attack_modifier *= 1.5;
        notes.push("Choice Specs aumentou o Ataque Especial em 1,5x.".to_string());
    }
    if attacker.item.eq_ignore_ascii_case("expertbelt") && effectiveness > 1.0 {
        attack_modifier *= 1.2;
        notes.push("Expert Belt aumentou o dano em 1,2x por ser super efetivo.".to_string());
    }
    if attacker.ability.eq_ignore_ascii_case("technician") && spec.power <= 60 {
        attack_modifier *= 1.5;
        notes.push("Technician aumentou o poder em 1,5x.".to_string());
    }
    if attacker.ability.eq_ignore_ascii_case("tintedlens") && effectiveness < 1.0 {
        attack_modifier *= 2.0;
        notes.push("Tinted Lens dobrou o dano contra resistência.".to_string());
    }
    if attacker.ability.eq_ignore_ascii_case("solarpower") && weather.eq_ignore_ascii_case("sun") {
        attack_modifier *= 1.5;
        notes.push("Solar Power aumentou o Ataque Especial no sol.".to_string());
    }

    let weather_modifier = match (weather.to_lowercase().as_str(), spec.move_type) {
        ("sun", "fire") => 1.5,
        ("sun", "water") => 0.5,
        ("rain", "water") => 1.5,
        ("rain", "fire") => 0.5,
        _ => 1.0,
    };
    let terrain_modifier = match (terrain.to_lowercase().as_str(), spec.move_type) {
        ("electric", "electric") | ("grassy", "grass") | ("psychic", "psychic") => 1.3,
        _ => 1.0,
    };

    let base = base_damage(spec.power, attack, defense);
    let critical_modifier = if critical { 1.5 } else { 1.0 };
    let max = (base * stab * effectiveness * weather_modifier * terrain_modifier * attack_modifier * critical_modifier)
        .floor() as i32;
    let min = ((max as f64) * 0.85).floor() as i32;
    let percent_min = (min as f64 / defender_hp as f64) * 100.0;
    let percent_max = (max as f64 / defender_hp as f64) * 100.0;

    if critical {
        notes.push("Crítico aplicado (1,5x).".to_string());
    }
    if weather_modifier != 1.0 {
        notes.push(format!("Clima {} aplicado ({weather_modifier}x).", weather));
    }
    if terrain_modifier != 1.0 {
        notes.push(format!("Terreno {} aplicado ({terrain_modifier}x).", terrain));
    }

    Ok(DamageResult {
        attacker: attacker.species.clone(),
        defender: defender_profile.name,
        move_name: spec.name.to_string(),
        move_type: spec.move_type.to_string(),
        category: match spec.category {
            MoveCategory::Physical => "physical".to_string(),
            MoveCategory::Special => "special".to_string(),
        },
        power: spec.power,
        effectiveness,
        stab,
        critical,
        damage_min: min,
        damage_max: max,
        defender_hp,
        percent_min,
        percent_max,
        ko: max >= defender_hp,
        notes,
    })
}

pub fn move_spec(name: &str) -> Option<MoveSpec> {
    let key = name.to_lowercase().replace([' ', '-'], "");
    let (name, move_type, category, power) = match key.as_str() {
        "earthquake" => ("Earthquake", "ground", MoveCategory::Physical, 100),
        "closecombat" => ("Close Combat", "fighting", MoveCategory::Physical, 120),
        "suckerpunch" => ("Sucker Punch", "dark", MoveCategory::Physical, 70),
        "knockoff" => ("Knock Off", "dark", MoveCategory::Physical, 65),
        "uturn" => ("U-turn", "bug", MoveCategory::Physical, 70),
        "flareblitz" => ("Flare Blitz", "fire", MoveCategory::Physical, 120),
        "flamethrower" => ("Flamethrower", "fire", MoveCategory::Special, 90),
        "thunderbolt" => ("Thunderbolt", "electric", MoveCategory::Special, 90),
        "icebeam" => ("Ice Beam", "ice", MoveCategory::Special, 90),
        "moonblast" => ("Moonblast", "fairy", MoveCategory::Special, 95),
        "dracometeor" => ("Draco Meteor", "dragon", MoveCategory::Special, 130),
        "hydropump" => ("Hydro Pump", "water", MoveCategory::Special, 110),
        "surf" => ("Surf", "water", MoveCategory::Special, 90),
        "leafstorm" => ("Leaf Storm", "grass", MoveCategory::Special, 130),
        "energyball" => ("Energy Ball", "grass", MoveCategory::Special, 90),
        "psychic" => ("Psychic", "psychic", MoveCategory::Special, 90),
        "shadowball" => ("Shadow Ball", "ghost", MoveCategory::Special, 80),
        "sludgebomb" => ("Sludge Bomb", "poison", MoveCategory::Special, 90),
        "flashcannon" => ("Flash Cannon", "steel", MoveCategory::Special, 80),
        "dazzlinggleam" => ("Dazzling Gleam", "fairy", MoveCategory::Special, 80),
        "rockslide" => ("Rock Slide", "rock", MoveCategory::Physical, 75),
        "stoneedge" => ("Stone Edge", "rock", MoveCategory::Physical, 100),
        "ironhead" => ("Iron Head", "steel", MoveCategory::Physical, 80),
        "gunkshot" => ("Gunk Shot", "poison", MoveCategory::Physical, 120),
        "bravebird" => ("Brave Bird", "flying", MoveCategory::Physical, 120),
        "dragonclaw" => ("Dragon Claw", "dragon", MoveCategory::Physical, 80),
        "outrage" => ("Outrage", "dragon", MoveCategory::Physical, 120),
        "playrough" => ("Play Rough", "fairy", MoveCategory::Physical, 90),
        "liquidation" => ("Liquidation", "water", MoveCategory::Physical, 85),
        "wickedblow" => ("Wicked Blow", "dark", MoveCategory::Physical, 75),
        _ => return None,
    };

    Some(MoveSpec {
        name,
        move_type,
        category,
        power,
    })
}

fn effectiveness(attack: &str, defenders: &[String]) -> f64 {
    let Some(attack_index) = TYPE_NAMES.iter().position(|kind| *kind == attack) else {
        return 1.0;
    };

    defenders
        .iter()
        .map(|defender| {
            TYPE_NAMES
                .iter()
                .position(|kind| *kind == defender)
                .map(|index| CHART[attack_index][index])
                .unwrap_or(1.0)
        })
        .product()
}

#[derive(Clone, Copy)]
enum StatKind {
    Atk,
    Spa,
    Spe,
}

fn stat(base: &BaseStats, evs: &StatSpread, ivs: &StatSpread, nature: &str, kind: StatKind) -> i32 {
    let (base_value, ev, iv, nature_modifier) = match kind {
        StatKind::Atk => (base.atk, evs.atk, ivs.atk, nature_modifier(nature, "atk")),
        StatKind::Spa => (base.spa, evs.spa, ivs.spa, nature_modifier(nature, "spa")),
        StatKind::Spe => (base.spe, evs.spe, ivs.spe, nature_modifier(nature, "spe")),
    };

    ((((2 * base_value + iv + ev / 4) * 100) / 100 + 5) as f64 * nature_modifier) as i32
}

fn hp(base: &BaseStats) -> i32 {
    (2 * base.hp + 31) + 100 + 10
}

fn nature_modifier(nature: &str, stat: &str) -> f64 {
    let nature = nature.to_lowercase();
    let (up, down) = match nature.as_str() {
        "adamant" => ("atk", "spa"),
        "jolly" => ("spe", "spa"),
        "timid" => ("spe", "atk"),
        "modest" => ("spa", "atk"),
        "bold" => ("def", "atk"),
        "calm" => ("spd", "atk"),
        "impish" => ("def", "spa"),
        "careful" => ("spd", "spa"),
        "naughty" => ("atk", "spd"),
        "lonely" => ("atk", "def"),
        "hasty" => ("spe", "def"),
        "naive" => ("spe", "spd"),
        "mild" => ("spa", "def"),
        "rash" => ("spa", "spd"),
        "quiet" => ("spa", "spe"),
        "sassy" => ("spd", "spe"),
        "relaxed" => ("def", "spe"),
        _ => return 1.0,
    };

    if stat == up {
        1.1
    } else if stat == down {
        0.9
    } else {
        1.0
    }
}

async fn profile(name: &str) -> laravel::Result<Profile> {
    let Some(pokemon) = Pokemon::query()
        .filter(Pokemon::name.eq(name.to_lowercase()))
        .first()
        .await?
    else {
        return Err(laravel::abort_with(
            422,
            format!("Pokémon `{name}` não está na Pokédex."),
        ));
    };

    let types = PokemonType::query()
        .filter(PokemonType::pokemon_id.eq(pokemon.id))
        .order_by(PokemonType::slot)
        .get()
        .await?;
    let type_names = ElementType::query().get().await?;
    let type_map: HashMap<i64, String> = type_names.into_iter().map(|kind| (kind.id, kind.name)).collect();
    let types = types
        .into_iter()
        .filter_map(|slot| type_map.get(&slot.type_id).cloned())
        .collect::<Vec<_>>();

    let stats = PokemonStat::query()
        .filter(PokemonStat::pokemon_id.eq(pokemon.id))
        .get()
        .await?;
    let stat_names = Stat::query().get().await?;
    let stat_map: HashMap<i64, String> = stat_names.into_iter().map(|stat| (stat.id, stat.name)).collect();
    let values: HashMap<String, i32> = stats
        .into_iter()
        .filter_map(|stat| stat_map.get(&stat.stat_id).cloned().map(|name| (name, stat.value)))
        .collect();

    Ok(Profile {
        id: pokemon.id,
        name: pokemon.name,
        types,
        stats: BaseStats {
            hp: *values.get("hp").unwrap_or(&0),
            atk: *values.get("attack").unwrap_or(&0),
            def: *values.get("defense").unwrap_or(&0),
            spa: *values.get("special-attack").unwrap_or(&0),
            spd: *values.get("special-defense").unwrap_or(&0),
            spe: *values.get("speed").unwrap_or(&0),
        },
    })
}

fn base_damage(power: u32, attack: f64, defense: i32) -> f64 {
    (((2.0 * 100.0 / 5.0 + 2.0) * power as f64 * attack / defense as f64) / 50.0) + 2.0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn type_chart_matches_known_matchups() {
        assert_eq!(effectiveness("ground", &["fire".to_string(), "steel".to_string()]), 4.0);
        assert_eq!(effectiveness("ground", &["flying".to_string()]), 0.0);
        assert_eq!(effectiveness("water", &["grass".to_string()]), 0.5);
        assert_eq!(effectiveness("dragon", &["fairy".to_string()]), 0.0);
    }

    #[test]
    fn stats_apply_evs_ivs_and_nature() {
        let base = BaseStats {
            hp: 100,
            atk: 100,
            def: 100,
            spa: 100,
            spd: 100,
            spe: 100,
        };
        let evs = StatSpread {
            hp: 0,
            atk: 252,
            def: 0,
            spa: 0,
            spd: 4,
            spe: 252,
        };
        let ivs = StatSpread {
            hp: 31,
            atk: 31,
            def: 31,
            spa: 31,
            spd: 31,
            spe: 31,
        };

        assert_eq!(stat(&base, &evs, &ivs, "adamant", StatKind::Atk), 328);
        assert_eq!(stat(&base, &evs, &ivs, "adamant", StatKind::Spa), 212);
        assert_eq!(hp(&base), 341);
    }

    #[test]
    fn damage_formula_matches_known_vector() {
        assert_eq!(base_damage(100, 100.0, 100), 86.0);
    }

    #[test]
    fn move_catalog_normalizes_names() {
        assert!(move_spec("Close Combat").is_some());
        assert!(move_spec("close-combat").is_some());
        assert!(move_spec("nope").is_none());
    }
}
