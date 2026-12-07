use laravel::http::client::{self, Request};
use laravel::testing::prelude::*;
use serde_json::{Value, json};

fn featured_id(name: &str) -> u32 {
    match name {
        "pikachu" => 25,
        "charizard" => 6,
        "mewtwo" => 150,
        "eevee" => 133,
        "gengar" => 94,
        "lucario" => 448,
        "garchomp" => 445,
        "dragonite" => 149,
        _ => 25,
    }
}

fn pokemon(request: &Request) -> Value {
    let url = request.url();
    let segment = url.rsplit('/').next().unwrap_or("pikachu");
    let id = featured_id(segment);
    let name = segment.to_string();

    json!({
        "id": id,
        "name": name,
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
            "flavor_text": "A test Pokémon.",
            "language": { "name": "en" }
        }]
    })
}

fn featured_card_ids() -> [&'static str; 6] {
    ["base1-4", "base1-58", "base1-2", "base1-10", "base1-15", "base1-16"]
}

fn card_set(_request: &Request) -> Value {
    let cards: Vec<Value> = featured_card_ids()
        .into_iter()
        .map(|id| {
            json!({
                "id": id,
                "localId": id.rsplit('-').next().unwrap_or("1")
            })
        })
        .collect();

    json!({
        "id": "base1",
        "name": "Base Set",
        "releaseDate": "1999-01-09",
        "logo": "https://images.test/base1/logo",
        "serie": { "id": "base", "name": "Base" },
        "cardCount": { "official": 6, "total": 6 },
        "cards": cards
    })
}

fn card(request: &Request) -> Value {
    let id = request.url().rsplit('/').next().unwrap_or("base1-4");

    json!({
        "id": id,
        "name": "Featured Card",
        "image": "https://assets.test/card",
        "rarity": "Rare",
        "category": "Pokemon",
        "hp": 120,
        "types": ["Fire"],
        "set": { "id": "base1", "name": "Base Set" },
        "localId": id.rsplit('-').next().unwrap_or("1"),
        "pricing": {
            "tcgplayer": {
                "updated": "2026-12-06T15:42:07.354Z",
                "holofoil": { "marketPrice": 100.0 }
            },
            "cardmarket": null
        },
        "variants_detailed": [{
            "type": "holo",
            "size": "standard",
            "variantId": format!("variant-{id}")
        }]
    })
}

#[laravel::test]
async fn the_home_page_renders_featured_data(app: Application) {
    {
        let _http = client::fake()
            .with("pokeapi.co/api/v2/pokemon-species/*", species)
            .with("pokeapi.co/api/v2/pokemon/*", pokemon)
            .with("pokeapi.co/api/v2/pokemon?*", |_request: &Request| {
                json!({
                    "results": [
                        { "name": "pikachu" },
                        { "name": "charizard" },
                        { "name": "mewtwo" },
                        { "name": "eevee" },
                        { "name": "gengar" },
                        { "name": "lucario" },
                        { "name": "garchomp" },
                        { "name": "dragonite" }
                    ]
                })
            })
            .with("api.tcgdex.net/v2/en/sets/*", card_set)
            .with("api.tcgdex.net/v2/en/sets", |_request: &Request| {
                json!([{ "id": "base1", "name": "Base Set", "logo": "https://images.test/base1/logo" }])
            })
            .with("api.tcgdex.net/v2/en/series/tcgp", |_request: &Request| {
                json!({ "id": "tcgp", "name": "Pokémon TCG Pocket", "sets": [] })
            })
            .with("api.tcgdex.net/v2/en/cards/*", card);

        app.command("pokemon:sync").await.assert_successful();
        app.command("cards:sync tcg").await.assert_successful();
    }

    let http = client::fake();

    app.get("/")
        .await
        .assert_ok()
        .assert_inertia()
        .component("Home")
        .has_count("featuredPokemon", 8)
        .has_count("featuredCards", 6)
        .first("featuredCards", |card| {
            card.satisfies("priceUsd", |price: Option<f64>| price == Some(100.0))
                .etc()
        });

    http.assert_nothing_sent();
}
