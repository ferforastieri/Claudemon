use laravel::http::client::{self, Request};
use laravel::testing::prelude::*;
use serde_json::{Value, json};

fn pokemon(request: &Request) -> Value {
    let url = request.url();
    let segment = url.rsplit('/').next().unwrap_or("25");
    let id: u32 = segment.parse().unwrap_or(25);
    let name = if segment.parse::<u32>().is_ok() {
        format!("pokemon-{id}")
    } else {
        segment.to_string()
    };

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

fn card(request: &Request) -> Value {
    let url = request.url();
    let id = url.rsplit('/').next().unwrap_or("base1-4");

    json!({
        "id": id,
        "name": "Charizard",
        "image": "https://images.test/card",
        "rarity": "Rare Holo",
        "category": "Pokemon",
        "hp": 120,
        "types": ["Fire"],
        "set": { "id": "base1", "name": "Base Set" },
        "pricing": {
            "tcgplayer": {
                "updated": "2025/01/01",
                "holofoil": { "marketPrice": 250.5, "midPrice": 260.0 }
            },
            "cardmarket": { "updated": "2025/01/01", "trend": 180.25, "avg": 175.0 }
        }
    })
}

#[laravel::test]
async fn the_home_page_renders_featured_data(app: Application) {
    let http = client::fake()
        .with("pokeapi.co/api/v2/pokemon/*", pokemon)
        .with("api.tcgdex.net/v2/en/cards/*", card);

    app.get("/")
        .await
        .assert_ok()
        .assert_inertia()
        .component("Home")
        .has_count("featuredPokemon", 8)
        .has_count("featuredCards", 6)
        .first("featuredCards", |card| {
            card.satisfies("priceUsd", |price: f64| price > 0.0).etc()
        });

    http.assert_sent_count(14);
}
