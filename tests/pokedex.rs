use app::models::{Pokemon, PokemonSyncRun};
use laravel::http::client::{self, Request};
use laravel::testing::prelude::*;
use serde_json::{Value, json};

fn id_for(name: &str) -> u32 {
    match name {
        "bulbasaur" => 1,
        "ivysaur" => 2,
        "charmander" => 4,
        "charizard" => 6,
        "pikachu" => 25,
        _ => 25,
    }
}

fn pokemon(request: &Request) -> Value {
    let url = request.url();
    let segment = url.rsplit('/').next().unwrap_or("pikachu");
    let id = id_for(segment);

    json!({
        "id": id,
        "name": segment,
        "height": 4,
        "weight": 60,
        "base_experience": 112,
        "types": [{ "type": { "name": "electric" } }],
        "abilities": [{ "is_hidden": false, "ability": { "name": "static" } }],
        "stats": [{ "base_stat": 35, "stat": { "name": "hp" } }],
        "sprites": {
            "front_default": "https://images.test/front.png",
            "front_shiny": "https://images.test/shiny.png",
            "other": {
                "official-artwork": {
                    "front_default": "https://images.test/art.png",
                    "front_shiny": "https://images.test/art-shiny.png"
                }
            }
        }
    })
}

fn species(_request: &Request) -> Value {
    json!({
        "genera": [{ "genus": "Mouse Pokémon", "language": { "name": "en" } }],
        "flavor_text_entries": [{
            "flavor_text": "When several of these Pokémon gather,\ntheir electricity can cause lightning storms.",
            "language": { "name": "en" }
        }]
    })
}

fn list(names: &[&'static str]) -> Value {
    json!({
        "results": names.iter().map(|name| json!({ "name": name })).collect::<Vec<_>>()
    })
}

#[laravel::test]
async fn the_sync_persists_pokemon_and_the_pokedex_reads_it(app: Application) -> laravel::Result<()> {
    let _http = client::fake()
        .with("pokeapi.co/api/v2/pokemon-species/*", species)
        .with("pokeapi.co/api/v2/pokemon/*", pokemon)
        .with("pokeapi.co/api/v2/pokemon?*", |_request: &Request| {
            list(&["bulbasaur", "ivysaur"])
        });

    app.command("pokemon:sync").await.assert_successful();

    app.assert_database_count("pokemon", 2).await;
    app.assert_database_count("pokemon_types", 2).await;
    app.assert_database_count("pokemon_species", 2).await;
    app.assert_database_has(
        "pokemon",
        json!({
            "id": 1,
            "name": "bulbasaur",
            "source": "pokeapi",
            "image": "https://images.test/art.png",
        }),
    )
    .await;
    app.assert_database_has("pokemon_species", json!({ "pokemon_id": 1, "genus": "Mouse Pokémon" }))
        .await;
    app.assert_database_has(
        "pokemon_sync_runs",
        json!({
            "status": "succeeded",
            "created_count": 2,
            "updated_count": 0,
            "skipped_count": 0,
            "failed_count": 0,
        }),
    )
    .await;

    let stored = Pokemon::find(1).await?.expect("pokemon should be persisted");
    assert_eq!(stored.source, "pokeapi");
    assert!(stored.source_updated_at <= laravel::now().into());
    assert_eq!(stored.shiny_image.as_deref(), Some("https://images.test/art-shiny.png"));

    app.get("/pokedex")
        .await
        .assert_ok()
        .assert_inertia()
        .component("Pokedex/Index")
        .has_count("listing.items", 2)
        .satisfies("listing.total", |total: u32| total == 2)
        .first("listing.items", |pokemon| {
            pokemon
                .satisfies("name", |name: String| name == "bulbasaur")
                .satisfies("types", |types: Vec<String>| types == vec!["electric"])
                .etc()
        });

    Ok(())
}

#[laravel::test]
async fn the_pokedex_searches_the_persisted_pokemon(app: Application) {
    let _http = client::fake()
        .with("pokeapi.co/api/v2/pokemon-species/*", species)
        .with("pokeapi.co/api/v2/pokemon/*", pokemon)
        .with("pokeapi.co/api/v2/pokemon?*", |_request: &Request| {
            list(&["charmander", "charizard", "pikachu"])
        });

    app.command("pokemon:sync").await.assert_successful();

    app.get("/pokedex?q=char")
        .await
        .assert_ok()
        .assert_inertia()
        .component("Pokedex/Index")
        .satisfies("q", |q: String| q == "char")
        .has_count("listing.items", 2)
        .satisfies("listing.total", |total: u32| total == 2);
}

#[laravel::test]
async fn the_pokedex_shows_a_persisted_pokemon(app: Application) {
    let _http = client::fake()
        .with("pokeapi.co/api/v2/pokemon-species/*", species)
        .with("pokeapi.co/api/v2/pokemon/*", pokemon)
        .with("pokeapi.co/api/v2/pokemon?*", |_request: &Request| list(&["pikachu"]));

    app.command("pokemon:sync").await.assert_successful();

    app.get("/pokedex/pikachu")
        .await
        .assert_ok()
        .assert_inertia()
        .component("Pokedex/Show")
        .satisfies("pokemon.name", |name: String| name == "pikachu")
        .satisfies("pokemon.types", |types: Vec<String>| types == vec!["electric"])
        .satisfies("pokemon.genus", |genus: String| genus == "Mouse Pokémon")
        .satisfies("pokemon.flavorText", |text: String| text.contains("lectricity"));
}

#[laravel::test]
async fn syncing_twice_is_idempotent(app: Application) -> laravel::Result<()> {
    let _http = client::fake()
        .with("pokeapi.co/api/v2/pokemon-species/*", species)
        .with("pokeapi.co/api/v2/pokemon/*", pokemon)
        .with("pokeapi.co/api/v2/pokemon?*", |_request: &Request| {
            list(&["bulbasaur", "ivysaur"])
        });

    app.command("pokemon:sync").await.assert_successful();
    app.command("pokemon:sync").await.assert_successful();

    app.assert_database_count("pokemon", 2).await;
    app.assert_database_count("pokemon_types", 2).await;
    app.assert_database_count("pokemon_abilities", 2).await;
    app.assert_database_count("pokemon_stats", 2).await;
    app.assert_database_count("pokemon_sync_runs", 2).await;

    let last = PokemonSyncRun::query()
        .order_by(PokemonSyncRun::id.desc())
        .first()
        .await?
        .expect("a sync run should exist");

    assert_eq!(last.status, "succeeded");
    assert_eq!(last.created_count, 0);
    assert_eq!(last.updated_count, 0);
    assert_eq!(last.skipped_count, 2);
    assert_eq!(last.failed_count, 0);

    Ok(())
}

#[laravel::test]
async fn a_partial_failure_keeps_existing_pokemon(app: Application) -> laravel::Result<()> {
    {
        let _http = client::fake()
            .with("pokeapi.co/api/v2/pokemon-species/*", species)
            .with("pokeapi.co/api/v2/pokemon/*", pokemon)
            .with("pokeapi.co/api/v2/pokemon?*", |_request: &Request| {
                list(&["bulbasaur", "ivysaur"])
            });

        app.command("pokemon:sync").await.assert_successful();
    }

    let _http = client::fake()
        .with("pokeapi.co/api/v2/pokemon-species/*", species)
        .with("pokeapi.co/api/v2/pokemon?*", |_request: &Request| {
            list(&["bulbasaur", "ivysaur"])
        })
        .with("pokeapi.co/api/v2/pokemon/*", |request: &Request| {
            if request.url().ends_with("/ivysaur") {
                client::response().status(500)
            } else {
                client::response().json(pokemon(request))
            }
        });

    app.command("pokemon:sync").await.assert_successful();

    app.assert_database_count("pokemon", 2).await;
    app.assert_database_has("pokemon", json!({ "id": 1, "name": "bulbasaur" }))
        .await;
    app.assert_database_has("pokemon", json!({ "id": 2, "name": "ivysaur" }))
        .await;

    let last = PokemonSyncRun::query()
        .order_by(PokemonSyncRun::id.desc())
        .first()
        .await?
        .expect("a sync run should exist");

    assert_eq!(last.status, "partial");
    assert_eq!(last.failed_count, 1);
    assert_eq!(last.skipped_count, 1);

    Ok(())
}

#[laravel::test]
async fn an_empty_database_renders_the_pokedex_without_calling_the_api(app: Application) {
    let http = client::fake();

    app.get("/pokedex")
        .await
        .assert_ok()
        .assert_inertia()
        .component("Pokedex/Index")
        .has_count("listing.items", 0)
        .satisfies("listing.total", |total: u32| total == 0);

    app.get("/pokedex/pikachu").await.assert_not_found();

    http.assert_nothing_sent();
}
