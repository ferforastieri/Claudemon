use laravel::http::client::{self, Request};
use laravel::testing::prelude::*;
use serde_json::{Value, json};

fn pokemon(request: &Request) -> Value {
    let url = request.url();
    let segment = url.rsplit('/').next().unwrap_or("25");
    let id: u32 = segment.parse().unwrap_or(25);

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

#[laravel::test]
async fn the_pokedex_lists_pokemon(app: Application) {
    let _http = client::fake().with("pokeapi.co/api/v2/pokemon/*", pokemon).with(
        "pokeapi.co/api/v2/pokemon?*",
        |_request: &Request| {
            json!({
                "count": 2,
                "results": [{ "name": "bulbasaur" }, { "name": "ivysaur" }]
            })
        },
    );

    app.get("/pokedex")
        .await
        .assert_ok()
        .assert_inertia()
        .component("Pokedex/Index")
        .has_count("listing.items", 2)
        .satisfies("listing.total", |total: u32| total == 2)
        .first("listing.items", |pokemon| {
            pokemon.satisfies("name", |name: String| name == "bulbasaur").etc()
        });
}

#[laravel::test]
async fn the_pokedex_searches_pokemon_by_name(app: Application) {
    let _http = client::fake().with("pokeapi.co/api/v2/pokemon/*", pokemon).with(
        "pokeapi.co/api/v2/pokemon?*",
        |_request: &Request| {
            json!({
                "count": 3,
                "results": [{ "name": "charmander" }, { "name": "charizard" }, { "name": "pikachu" }]
            })
        },
    );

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
async fn the_pokedex_shows_a_pokemon(app: Application) {
    let _http = client::fake()
        .with("pokeapi.co/api/v2/pokemon/*", pokemon)
        .with("pokeapi.co/api/v2/pokemon-species/*", species);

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
async fn the_pokedex_returns_not_found_for_unknown_pokemon(app: Application) {
    let _http = client::fake().with("pokeapi.co/api/v2/pokemon/*", |_request: &Request| {
        client::response().status(404)
    });

    app.get("/pokedex/missingno").await.assert_not_found();
}
