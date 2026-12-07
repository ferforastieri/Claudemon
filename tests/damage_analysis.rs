use app::models::{CompetitiveSnapshot, ElementType, Pokemon, PokemonStat, PokemonType, Stat, StatSpread, Team, User};
use app::services::teams::{self, SlotDraft, TeamDraft};
use laravel::model::create;
use laravel::prelude::*;
use laravel::testing::prelude::*;
use serde_json::json;

async fn seed_type(name: &str) -> laravel::Result<i64> {
    Ok(create!(ElementType { name }).await?.id)
}

async fn seed_stat(name: &str, order: i32) -> laravel::Result<i64> {
    let _ = order;
    Ok(create!(Stat { name }).await?.id)
}

async fn seed_pokemon(id: i64, name: &str, types: Vec<i64>, stats: Vec<(i64, i32)>) -> laravel::Result<()> {
    create!(Pokemon {
        id,
        name,
        image: "",
        shiny_image: None,
        height_m: 1.0,
        weight_kg: 1.0,
        base_experience: None,
        source: "test",
        source_updated_at: laravel::now(),
        content_hash: "seed",
    })
    .await?;

    for (slot, type_id) in types.into_iter().enumerate() {
        create!(PokemonType {
            pokemon_id: id,
            type_id,
            slot: slot as i32,
        })
        .await?;
    }
    for (sort_order, (stat_id, value)) in stats.into_iter().enumerate() {
        create!(PokemonStat {
            pokemon_id: id,
            stat_id,
            value,
            sort_order: sort_order as i32,
        })
        .await?;
    }

    Ok(())
}

async fn seed() -> laravel::Result<()> {
    let ground = seed_type("ground").await?;
    let dragon = seed_type("dragon").await?;
    let fire = seed_type("fire").await?;
    let steel = seed_type("steel").await?;
    let hp = seed_stat("hp", 0).await?;
    let atk = seed_stat("attack", 1).await?;
    let def = seed_stat("defense", 2).await?;
    let spa = seed_stat("special-attack", 3).await?;
    let spd = seed_stat("special-defense", 4).await?;
    let spe = seed_stat("speed", 5).await?;

    seed_pokemon(
        445,
        "garchomp",
        vec![dragon, ground],
        vec![(hp, 108), (atk, 130), (def, 95), (spa, 80), (spd, 85), (spe, 102)],
    )
    .await?;
    seed_pokemon(
        485,
        "heatran",
        vec![fire, steel],
        vec![(hp, 91), (atk, 90), (def, 106), (spa, 130), (spd, 106), (spe, 77)],
    )
    .await?;
    create!(CompetitiveSnapshot {
        generation: "gen9",
        format: "gen9ou",
        month: "2024-01",
        rating: "1825",
        cutoff: 1825.0,
        battles: 1000,
        source_url: "https://smogon.test/gen9ou.json",
        checksum: "seed",
        fetched_at: laravel::now(),
    })
    .await?;

    Ok(())
}

async fn team(user: &User) -> laravel::Result<Team> {
    teams::create(
        user.id,
        &TeamDraft {
            name: "Análise".to_string(),
            format: "gen9ou".to_string(),
            slots: vec![SlotDraft {
                species: "garchomp".to_string(),
                ability: "roughskin".to_string(),
                item: "lifeorb".to_string(),
                nature: "adamant".to_string(),
                moves: vec!["earthquake".to_string()],
                evs: StatSpread {
                    hp: 0,
                    atk: 252,
                    def: 0,
                    spa: 0,
                    spd: 4,
                    spe: 252,
                },
                ivs: StatSpread {
                    hp: 31,
                    atk: 31,
                    def: 31,
                    spa: 31,
                    spd: 31,
                    spe: 31,
                },
            }],
        },
    )
    .await
}

#[laravel::test]
async fn the_analysis_page_shows_weaknesses_speed_and_coverage(app: Application) -> laravel::Result<()> {
    seed().await?;
    let user = User::factory().create().await?;
    let team = team(&user).await?;

    app.get(format!("/times/{}/analise", team.id))
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_inertia()
        .component("Teams/Analysis")
        .satisfies("analysis.slots", |slots: Vec<serde_json::Value>| slots.len() == 1)
        .satisfies("analysis.slots.0.weaknesses", |weaknesses: Vec<String>| {
            weaknesses.iter().any(|kind| kind == "ice")
        })
        .satisfies("analysis.speedTiers.0.speed", |speed: i32| speed > 0)
        .satisfies("analysis.coverage", |coverage: Vec<String>| {
            coverage.iter().any(|kind| kind == "fire")
        });

    Ok(())
}

#[laravel::test]
async fn the_damage_calculator_returns_a_deterministic_result(app: Application) -> laravel::Result<()> {
    seed().await?;
    let user = User::factory().create().await?;
    let team = team(&user).await?;

    app.post(format!("/times/{}/analise", team.id))
        .acting_as(&user)
        .json(json!({
            "slot": 0,
            "move_name": "earthquake",
            "defender": "heatran",
            "weather": "none",
            "terrain": "none",
            "critical": false
        }))
        .await
        .assert_ok()
        .assert_inertia()
        .component("Teams/Analysis")
        .satisfies("result.effectiveness", |effectiveness: f64| effectiveness == 4.0)
        .satisfies("result.damageMax", |damage: i32| damage > 0)
        .satisfies("result.ko", |ko: bool| ko);

    Ok(())
}

#[laravel::test]
async fn invalid_damage_inputs_are_rejected(app: Application) -> laravel::Result<()> {
    seed().await?;
    let user = User::factory().create().await?;
    let team = team(&user).await?;

    app.post(format!("/times/{}/analise", team.id))
        .acting_as(&user)
        .json(json!({
            "slot": 0,
            "move_name": "notamove",
            "defender": "heatran",
            "weather": "none",
            "terrain": "none",
            "critical": false
        }))
        .await
        .assert_status(422)
        .assert_invalid(&["move_name"]);

    app.post(format!("/times/{}/analise", team.id))
        .acting_as(&user)
        .json(json!({
            "slot": 0,
            "move_name": "earthquake",
            "defender": "heatran",
            "weather": "lava",
            "terrain": "none",
            "critical": false
        }))
        .await
        .assert_status(422)
        .assert_invalid(&["weather"]);

    Ok(())
}

#[laravel::test]
async fn analysis_is_private_to_the_owner(app: Application) -> laravel::Result<()> {
    seed().await?;
    let owner = User::factory().create().await?;
    let other = User::factory().create().await?;
    let team = team(&owner).await?;

    app.get(format!("/times/{}/analise", team.id))
        .acting_as(&other)
        .await
        .assert_forbidden();

    Ok(())
}
