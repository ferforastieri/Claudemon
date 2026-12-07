use laravel::http::client::{self, Request};
use laravel::testing::prelude::*;
use serde_json::{Value, json};

fn pocket_series() -> Value {
    json!({ "id": "tcgp", "name": "Pokémon TCG Pocket", "sets": [] })
}

fn set_payload() -> Value {
    json!({
        "id": "base1",
        "name": "Base Set",
        "releaseDate": "1999-01-09",
        "logo": "https://images.test/base1/logo",
        "serie": { "id": "base", "name": "Base" },
        "cardCount": { "official": 2, "total": 2 },
        "cards": [
            { "id": "base1-4", "localId": "4" },
            { "id": "base1-58", "localId": "58" }
        ]
    })
}

fn card_payload(id: &str, updated: &'static str, amount: f64) -> Value {
    match id {
        "base1-4" => json!({
            "id": "base1-4",
            "name": "Charizard",
            "image": "https://assets.test/en/base/base1/4",
            "rarity": "Rare",
            "category": "Pokemon",
            "hp": 120,
            "types": ["Fire"],
            "set": { "id": "base1", "name": "Base Set" },
            "localId": "4",
            "pricing": {
                "cardmarket": { "updated": updated, "unit": "EUR", "trend": 276.28 },
                "tcgplayer": {
                    "updated": updated,
                    "unit": "USD",
                    "holofoil": { "marketPrice": amount, "midPrice": amount - 100.0 }
                }
            },
            "variants_detailed": [{
                "type": "holo",
                "subtype": "unlimited",
                "size": "standard",
                "variantId": "holo-1"
            }]
        }),
        _ => json!({
            "id": "base1-58",
            "name": "Pikachu",
            "rarity": "Common",
            "category": "Pokemon",
            "hp": 40,
            "types": ["Lightning"],
            "set": { "id": "base1", "name": "Base Set" },
            "localId": "58",
            "pricing": { "cardmarket": null, "tcgplayer": null },
            "variants_detailed": [{ "type": "normal", "size": "standard", "variantId": "generated" }]
        }),
    }
}

#[laravel::test]
async fn the_card_detail_shows_variants_prices_history_and_related_cards(app: Application) {
    {
        let _http = client::fake()
            .with("api.tcgdex.net/v2/en/sets/*", |_request: &Request| set_payload())
            .with("api.tcgdex.net/v2/en/sets", |_request: &Request| {
                json!([{ "id": "base1", "name": "Base Set", "logo": "https://images.test/base1/logo" }])
            })
            .with("api.tcgdex.net/v2/en/series/tcgp", |_request: &Request| pocket_series())
            .with("api.tcgdex.net/v2/en/cards/*", |request: &Request| {
                let id = request.url().rsplit('/').next().unwrap_or("base1-4");
                card_payload(id, "2026-12-06T15:42:07.354Z", 961.06)
            });

        app.command("cards:sync tcg").await.assert_successful();
    }

    {
        let _http = client::fake()
            .with("api.tcgdex.net/v2/en/sets/*", |_request: &Request| set_payload())
            .with("api.tcgdex.net/v2/en/sets", |_request: &Request| {
                json!([{ "id": "base1", "name": "Base Set", "logo": "https://images.test/base1/logo" }])
            })
            .with("api.tcgdex.net/v2/en/series/tcgp", |_request: &Request| pocket_series())
            .with("api.tcgdex.net/v2/en/cards/*", |request: &Request| {
                let id = request.url().rsplit('/').next().unwrap_or("base1-4");
                card_payload(id, "2026-12-07T15:42:07.354Z", 1000.0)
            });

        app.command("cards:sync tcg").await.assert_successful();
    }

    let http = client::fake();

    app.get("/cartas/base1-4")
        .await
        .assert_ok()
        .assert_inertia()
        .component("Cards/Show")
        .satisfies("card.name", |name: String| name == "Charizard")
        .satisfies("card.setName", |name: String| name == "Base Set")
        .satisfies("card.rarity", |rarity: String| rarity == "Rare")
        .satisfies("card.hp", |hp: u32| hp == 120)
        .satisfies("card.types", |types: Vec<String>| types == vec!["Fire"])
        .satisfies("card.priceUsd", |price: Option<f64>| price == Some(1000.0))
        .satisfies("card.variants", |variants: Vec<Value>| variants.len() == 1)
        .satisfies("card.usdHistory", |history: Vec<Value>| history.len() == 2)
        .satisfies("card.eurHistory", |history: Vec<Value>| history.len() == 2)
        .satisfies("card.related", |related: Vec<Value>| related.len() == 1)
        .satisfies("card.related.0.name", |name: String| name == "Pikachu");

    http.assert_nothing_sent();
}

#[laravel::test]
async fn a_card_without_price_renders_empty_price_states(app: Application) {
    let _http = client::fake()
        .with("api.tcgdex.net/v2/en/sets/*", |_request: &Request| set_payload())
        .with("api.tcgdex.net/v2/en/sets", |_request: &Request| {
            json!([{ "id": "base1", "name": "Base Set", "logo": "https://images.test/base1/logo" }])
        })
        .with("api.tcgdex.net/v2/en/series/tcgp", |_request: &Request| pocket_series())
        .with("api.tcgdex.net/v2/en/cards/*", |request: &Request| {
            let id = request.url().rsplit('/').next().unwrap_or("base1-58");
            card_payload(id, "2026-12-06T15:42:07.354Z", 0.0)
        });

    app.command("cards:sync tcg").await.assert_successful();

    app.get("/cartas/base1-58")
        .await
        .assert_ok()
        .assert_inertia()
        .component("Cards/Show")
        .satisfies("card.name", |name: String| name == "Pikachu")
        .satisfies("card.priceUsd", |price: Option<f64>| price.is_none())
        .satisfies("card.priceEur", |price: Option<f64>| price.is_none())
        .satisfies("card.usdHistory", |history: Vec<Value>| history.is_empty())
        .satisfies("card.eurHistory", |history: Vec<Value>| history.is_empty());
}

#[laravel::test]
async fn an_unknown_card_returns_not_found(app: Application) {
    let http = client::fake();

    app.get("/cartas/missing").await.assert_not_found();

    http.assert_nothing_sent();
}
