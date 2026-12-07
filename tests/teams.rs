use app::models::{CompetitiveSnapshot, Pokemon, StatSpread, Team, TeamFormatBan, User};
use app::services::teams::{self, SlotDraft, TeamDraft};
use laravel::model::create;
use laravel::prelude::*;
use laravel::testing::prelude::*;
use serde_json::json;

async fn seed() -> laravel::Result<()> {
    create!(Pokemon {
        id: 25,
        name: "pikachu",
        image: "https://images.test/pikachu.png",
        shiny_image: None,
        height_m: 0.4,
        weight_kg: 6.0,
        base_experience: Some(112),
        source: "test",
        source_updated_at: laravel::now(),
        content_hash: "seed",
    })
    .await?;
    create!(Pokemon {
        id: 6,
        name: "charizard",
        image: "https://images.test/charizard.png",
        shiny_image: None,
        height_m: 1.7,
        weight_kg: 90.5,
        base_experience: Some(240),
        source: "test",
        source_updated_at: laravel::now(),
        content_hash: "seed",
    })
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
    create!(CompetitiveSnapshot {
        generation: "gen9",
        format: "gen9vgc2024",
        month: "2024-01",
        rating: "0",
        cutoff: 0.0,
        battles: 1000,
        source_url: "https://smogon.test/gen9vgc.json",
        checksum: "seed-vgc",
        fetched_at: laravel::now(),
    })
    .await?;

    Ok(())
}

fn spread(value: i32) -> StatSpread {
    StatSpread {
        hp: value,
        atk: value,
        def: value,
        spa: value,
        spd: value,
        spe: value,
    }
}

fn slot(species: &str, item: &str) -> SlotDraft {
    SlotDraft {
        species: species.to_string(),
        ability: "static".to_string(),
        item: item.to_string(),
        nature: "jolly".to_string(),
        moves: vec!["thunderbolt".to_string()],
        evs: spread(0),
        ivs: spread(31),
    }
}

async fn create_team(user: &User) -> laravel::Result<Team> {
    teams::create(
        user.id,
        &TeamDraft {
            name: "Time".to_string(),
            format: "gen9ou".to_string(),
            slots: vec![slot("pikachu", "leftovers")],
        },
    )
    .await
}

#[laravel::test]
async fn users_can_create_and_update_a_team(app: Application) -> laravel::Result<()> {
    seed().await?;
    let user = User::factory().create().await?;

    let response = app
        .post("/times")
        .acting_as(&user)
        .json(json!({
            "name": "Meu time",
            "format": "gen9ou",
            "slots": [{
                "species": "pikachu",
                "ability": "static",
                "item": "leftovers",
                "nature": "jolly",
                "moves": ["thunderbolt", "voltswitch"],
                "evs": { "hp": 0, "atk": 0, "def": 0, "spa": 252, "spd": 4, "spe": 252 },
                "ivs": { "hp": 31, "atk": 31, "def": 31, "spa": 31, "spd": 31, "spe": 31 }
            }]
        }))
        .await;

    let location = response
        .assert_redirect()
        .header("location")
        .expect("location")
        .to_string();
    app.assert_database_count("teams", 1).await;
    app.assert_database_count("team_pokemon", 1).await;

    let team = Team::query().first().await?.expect("team");
    app.put(format!("/times/{}", team.id))
        .acting_as(&user)
        .json(json!({
            "name": "Time atualizado",
            "format": "gen9ou",
            "slots": [{
                "species": "charizard",
                "ability": "blaze",
                "item": "heavydutyboots",
                "nature": "timid",
                "moves": ["flamethrower"],
                "evs": { "hp": 0, "atk": 0, "def": 0, "spa": 252, "spd": 4, "spe": 252 },
                "ivs": { "hp": 31, "atk": 31, "def": 31, "spa": 31, "spd": 31, "spe": 31 }
            }]
        }))
        .await
        .assert_redirect_to(format!("/times/{}", team.id));

    let updated = Team::find(team.id).await?.expect("team");
    assert_eq!(updated.name, "Time atualizado");
    app.assert_database_has("team_pokemon", json!({ "species": "charizard" }))
        .await;
    assert!(location.contains("/times/"));

    Ok(())
}

#[laravel::test]
async fn invalid_evs_are_rejected(app: Application) -> laravel::Result<()> {
    seed().await?;
    let user = User::factory().create().await?;

    app.post("/times")
        .acting_as(&user)
        .json(json!({
            "name": "Inválido",
            "format": "gen9ou",
            "slots": [{
                "species": "pikachu",
                "ability": "static",
                "item": "leftovers",
                "nature": "jolly",
                "moves": ["thunderbolt"],
                "evs": { "hp": 252, "atk": 252, "def": 252, "spa": 0, "spd": 0, "spe": 0 },
                "ivs": { "hp": 31, "atk": 31, "def": 31, "spa": 31, "spd": 31, "spe": 31 }
            }]
        }))
        .await
        .assert_status(422)
        .assert_invalid(&["slots.0.evs"]);

    Ok(())
}

#[laravel::test]
async fn species_and_item_clauses_are_enforced(app: Application) -> laravel::Result<()> {
    seed().await?;
    let user = User::factory().create().await?;

    app.post("/times")
        .acting_as(&user)
        .json(json!({
            "name": "Duplicado",
            "format": "gen9ou",
            "slots": [
                { "species": "pikachu", "ability": "static", "item": "leftovers", "nature": "jolly", "moves": ["thunderbolt"], "evs": { "hp": 0, "atk": 0, "def": 0, "spa": 0, "spd": 0, "spe": 0 }, "ivs": { "hp": 31, "atk": 31, "def": 31, "spa": 31, "spd": 31, "spe": 31 } },
                { "species": "pikachu", "ability": "static", "item": "leftovers", "nature": "jolly", "moves": ["voltswitch"], "evs": { "hp": 0, "atk": 0, "def": 0, "spa": 0, "spd": 0, "spe": 0 }, "ivs": { "hp": 31, "atk": 31, "def": 31, "spa": 31, "spd": 31, "spe": 31 } }
            ]
        }))
        .await
        .assert_status(422)
        .assert_invalid(&["slots.1.species"]);

    app.post("/times")
        .acting_as(&user)
        .json(json!({
            "name": "Item clause",
            "format": "gen9vgc2024",
            "slots": [
                { "species": "pikachu", "ability": "static", "item": "leftovers", "nature": "jolly", "moves": ["thunderbolt"], "evs": { "hp": 0, "atk": 0, "def": 0, "spa": 0, "spd": 0, "spe": 0 }, "ivs": { "hp": 31, "atk": 31, "def": 31, "spa": 31, "spd": 31, "spe": 31 } },
                { "species": "charizard", "ability": "blaze", "item": "leftovers", "nature": "timid", "moves": ["flamethrower"], "evs": { "hp": 0, "atk": 0, "def": 0, "spa": 0, "spd": 0, "spe": 0 }, "ivs": { "hp": 31, "atk": 31, "def": 31, "spa": 31, "spd": 31, "spe": 31 } }
            ]
        }))
        .await
        .assert_status(422)
        .assert_invalid(&["slots.1.item"]);

    Ok(())
}

#[laravel::test]
async fn format_bans_are_enforced(app: Application) -> laravel::Result<()> {
    seed().await?;
    create!(TeamFormatBan {
        format: "gen9ou",
        kind: "pokemon",
        name: "pikachu",
    })
    .await?;
    let user = User::factory().create().await?;

    app.post("/times")
        .acting_as(&user)
        .json(json!({
            "name": "Banido",
            "format": "gen9ou",
            "slots": [{
                "species": "pikachu",
                "ability": "static",
                "item": "leftovers",
                "nature": "jolly",
                "moves": ["thunderbolt"],
                "evs": { "hp": 0, "atk": 0, "def": 0, "spa": 0, "spd": 0, "spe": 0 },
                "ivs": { "hp": 31, "atk": 31, "def": 31, "spa": 31, "spd": 31, "spe": 31 }
            }]
        }))
        .await
        .assert_status(422)
        .assert_invalid(&["slots.0.species"]);

    Ok(())
}

#[laravel::test]
async fn teams_are_private_to_their_owner_but_share_a_public_link(app: Application) -> laravel::Result<()> {
    seed().await?;
    let owner = User::factory().create().await?;
    let other = User::factory().create().await?;
    let team = create_team(&owner).await?;

    app.get(format!("/times/{}", team.id))
        .acting_as(&other)
        .await
        .assert_forbidden();
    app.get(format!("/times/{}/editar", team.id))
        .acting_as(&other)
        .await
        .assert_forbidden();
    app.delete(format!("/times/{}", team.id))
        .acting_as(&other)
        .await
        .assert_forbidden();

    app.get(format!("/times/publico/{}", team.public_token))
        .await
        .assert_ok()
        .assert_inertia()
        .component("Teams/Public")
        .satisfies("team.name", |name: String| name == "Time")
        .satisfies("team.slots", |slots: Vec<serde_json::Value>| slots.len() == 1);

    app.get("/times/publico/inexistente").await.assert_not_found();

    Ok(())
}

#[laravel::test]
async fn users_can_delete_their_team(app: Application) -> laravel::Result<()> {
    seed().await?;
    let user = User::factory().create().await?;
    let team = create_team(&user).await?;

    app.delete(format!("/times/{}", team.id))
        .acting_as(&user)
        .await
        .assert_redirect_to("/times");

    app.assert_database_count("teams", 0).await;
    app.assert_database_count("team_pokemon", 0).await;

    Ok(())
}
