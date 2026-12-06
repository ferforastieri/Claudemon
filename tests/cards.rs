use laravel::http::client::{self, Request};
use laravel::testing::prelude::*;
use serde_json::{Value, json};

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
async fn the_cards_page_lists_the_latest_set(app: Application) {
    let _http = client::fake()
        .with("api.tcgdex.net/v2/en/sets/*", |_request: &Request| {
            json!({
                "name": "Scarlet & Violet",
                "releaseDate": "2023-03-31",
                "cards": [
                    { "id": "sv1-1", "image": "https://images.test/1" },
                    { "id": "sv1-2", "image": "https://images.test/2" }
                ]
            })
        })
        .with("api.tcgdex.net/v2/en/sets?*", json!([{ "id": "sv1" }]))
        .with("api.tcgdex.net/v2/en/cards/*", card);

    app.get("/cartas")
        .await
        .assert_ok()
        .assert_inertia()
        .component("Cards/Index")
        .satisfies("listing.setName", |name: String| name == "Scarlet & Violet")
        .has_count("listing.items", 2)
        .first("listing.items", |card| {
            card.satisfies("priceUsd", |price: f64| (price - 250.5).abs() < 0.01)
                .etc()
        });
}

#[laravel::test]
async fn the_cards_page_searches_cards_by_name(app: Application) {
    let _http = client::fake().with("api.tcgdex.net/v2/en/cards/*", card).with(
        "api.tcgdex.net/v2/en/cards?*",
        |_request: &Request| {
            json!([
                { "id": "base1-4", "image": "https://images.test/4" },
                { "id": "base1-58", "image": "https://images.test/58" }
            ])
        },
    );

    app.get("/cartas?q=charizard")
        .await
        .assert_ok()
        .assert_inertia()
        .component("Cards/Index")
        .satisfies("q", |q: String| q == "charizard")
        .satisfies("listing.query", |query: String| query == "charizard")
        .has_count("listing.items", 2);
}
