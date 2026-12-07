use app::models::CardSyncRun;
use laravel::http::client::{self, Request};
use laravel::testing::prelude::*;
use serde_json::{Value, json};

fn pocket_series() -> Value {
    json!({
        "id": "tcgp",
        "name": "Pokémon TCG Pocket",
        "sets": [{ "id": "A1", "name": "Genetic Apex", "logo": "https://images.test/A1/logo" }]
    })
}

fn set_payload(id: &str) -> Value {
    match id {
        "A1" => json!({
            "id": "A1",
            "name": "Genetic Apex",
            "releaseDate": "2024-10-30",
            "logo": "https://images.test/A1/logo",
            "serie": { "id": "tcgp", "name": "Pokémon TCG Pocket" },
            "cardCount": { "official": 1, "total": 1 },
            "cards": [{ "id": "A1-001", "localId": "001" }]
        }),
        _ => json!({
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
        }),
    }
}

fn card_payload(id: &str) -> Value {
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
                "cardmarket": {
                    "updated": "2026-12-06T15:42:06.726Z",
                    "unit": "EUR",
                    "trend": 276.28,
                    "avg": 394.16
                },
                "tcgplayer": {
                    "updated": "2026-12-06T15:42:07.354Z",
                    "unit": "USD",
                    "holofoil": { "marketPrice": 961.06, "midPrice": 697.55 }
                }
            },
            "variants_detailed": [{
                "type": "holo",
                "subtype": "unlimited",
                "size": "standard",
                "variantId": "holo-1"
            }]
        }),
        "A1-001" => json!({
            "id": "A1-001",
            "name": "Bulbasaur",
            "image": "https://assets.test/en/tcgp/A1/001",
            "rarity": "One Diamond",
            "category": "Pokemon",
            "hp": 70,
            "types": ["Grass"],
            "set": { "id": "A1", "name": "Genetic Apex" },
            "localId": "001",
            "pricing": { "cardmarket": null, "tcgplayer": null },
            "variants": {
                "firstEdition": false,
                "holo": false,
                "normal": true,
                "reverse": false,
                "wPromo": false
            },
            "variants_detailed": [{ "type": "normal", "size": "standard", "variantId": "generated" }]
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
async fn the_cards_sync_persists_sets_cards_variants_and_prices(app: Application) -> laravel::Result<()> {
    {
        let _http = client::fake()
            .with("api.tcgdex.net/v2/en/sets/*", |request: &Request| {
                let id = request.url().rsplit('/').next().unwrap_or("base1");
                set_payload(id)
            })
            .with("api.tcgdex.net/v2/en/sets", |_request: &Request| {
                json!([{ "id": "base1", "name": "Base Set", "logo": "https://images.test/base1/logo" }])
            })
            .with("api.tcgdex.net/v2/en/series/tcgp", |_request: &Request| pocket_series())
            .with("api.tcgdex.net/v2/en/cards/*", |request: &Request| {
                let id = request.url().rsplit('/').next().unwrap_or("base1-4");
                card_payload(id)
            });

        app.command("cards:sync tcg").await.assert_successful();
    }

    app.assert_database_count("card_sets", 1).await;
    app.assert_database_count("cards", 2).await;
    app.assert_database_count("card_variants", 2).await;
    app.assert_database_count("card_prices", 2).await;
    app.assert_database_has(
        "cards",
        json!({
            "id": "base1-4",
            "set_name": "Base Set",
            "domain": "tcg",
            "name": "Charizard",
            "image": "https://assets.test/en/base/base1/4/high.webp",
            "source": "tcgdex",
        }),
    )
    .await;
    app.assert_database_has("cards", json!({ "id": "base1-58", "name": "Pikachu", "image": null }))
        .await;
    app.assert_database_has(
        "card_prices",
        json!({
            "card_id": "base1-4",
            "source": "tcgplayer",
            "currency": "USD",
            "amount": 961.06,
            "observed_on": "2026-12-06",
        }),
    )
    .await;
    app.assert_database_has(
        "card_prices",
        json!({
            "card_id": "base1-4",
            "source": "cardmarket",
            "currency": "EUR",
            "amount": 276.28,
            "observed_on": "2026-12-06",
        }),
    )
    .await;

    let run = CardSyncRun::query()
        .filter(CardSyncRun::domain.eq("tcg"))
        .first()
        .await?
        .expect("sync run should exist");
    assert_eq!(run.status, "succeeded");
    assert_eq!(run.cards_created, 2);
    assert_eq!(run.snapshots_created, 2);

    let http = client::fake();

    app.get("/cartas")
        .await
        .assert_ok()
        .assert_inertia()
        .component("Cards/Index")
        .satisfies("listing.setName", |name: String| name == "Base Set")
        .satisfies("listing.domain", |domain: String| domain == "tcg")
        .has_count("listing.items", 2)
        .satisfies("listing.total", |total: u32| total == 2)
        .first("listing.items", |card| {
            card.satisfies("name", |name: String| name == "Charizard")
                .satisfies("priceUsd", |price: Option<f64>| price == Some(961.06))
                .satisfies("priceEur", |price: Option<f64>| price == Some(276.28))
                .satisfies("priceUpdated", |date: Option<String>| {
                    date.as_deref() == Some("2026-12-06")
                })
                .etc()
        });

    http.assert_nothing_sent();

    Ok(())
}

#[laravel::test]
async fn the_cards_page_keeps_tcg_and_pocket_separate(app: Application) {
    let _http = client::fake()
        .with("api.tcgdex.net/v2/en/sets/*", |request: &Request| {
            let id = request.url().rsplit('/').next().unwrap_or("base1");
            set_payload(id)
        })
        .with("api.tcgdex.net/v2/en/sets", |_request: &Request| {
            json!([{ "id": "base1", "name": "Base Set", "logo": "https://images.test/base1/logo" }])
        })
        .with("api.tcgdex.net/v2/en/series/tcgp", |_request: &Request| pocket_series())
        .with("api.tcgdex.net/v2/en/cards/*", |request: &Request| {
            let id = request.url().rsplit('/').next().unwrap_or("base1-4");
            card_payload(id)
        });

    app.command("cards:sync all").await.assert_successful();

    app.assert_database_count("card_sets", 2).await;
    app.assert_database_count("cards", 3).await;

    app.get("/cartas")
        .await
        .assert_ok()
        .assert_inertia()
        .component("Cards/Index")
        .satisfies("listing.domain", |domain: String| domain == "tcg")
        .has_count("listing.items", 2);

    app.get("/cartas?domain=pocket")
        .await
        .assert_ok()
        .assert_inertia()
        .component("Cards/Index")
        .satisfies("listing.domain", |domain: String| domain == "pocket")
        .satisfies("listing.setName", |name: String| name == "Genetic Apex")
        .has_count("listing.items", 1)
        .first("listing.items", |card| {
            card.satisfies("name", |name: String| name == "Bulbasaur")
                .satisfies("priceUsd", |price: Option<f64>| price.is_none())
                .etc()
        });
}

#[laravel::test]
async fn syncing_cards_twice_is_idempotent(app: Application) -> laravel::Result<()> {
    let _http = client::fake()
        .with("api.tcgdex.net/v2/en/sets/*", |request: &Request| {
            let id = request.url().rsplit('/').next().unwrap_or("base1");
            set_payload(id)
        })
        .with("api.tcgdex.net/v2/en/sets", |_request: &Request| {
            json!([{ "id": "base1", "name": "Base Set", "logo": "https://images.test/base1/logo" }])
        })
        .with("api.tcgdex.net/v2/en/series/tcgp", |_request: &Request| pocket_series())
        .with("api.tcgdex.net/v2/en/cards/*", |request: &Request| {
            let id = request.url().rsplit('/').next().unwrap_or("base1-4");
            card_payload(id)
        });

    app.command("cards:sync tcg").await.assert_successful();
    app.command("cards:sync tcg").await.assert_successful();

    app.assert_database_count("card_sets", 1).await;
    app.assert_database_count("cards", 2).await;
    app.assert_database_count("card_variants", 2).await;
    app.assert_database_count("card_prices", 2).await;

    let last = CardSyncRun::query()
        .order_by(CardSyncRun::id.desc())
        .first()
        .await?
        .expect("sync run should exist");
    assert_eq!(last.status, "succeeded");
    assert_eq!(last.sets_created, 0);
    assert_eq!(last.cards_created, 0);
    assert_eq!(last.cards_updated, 0);
    assert_eq!(last.cards_skipped, 2);
    assert_eq!(last.snapshots_created, 0);

    Ok(())
}

#[laravel::test]
async fn a_card_without_price_or_image_is_listed(app: Application) {
    let _http = client::fake()
        .with("api.tcgdex.net/v2/en/sets/*", |request: &Request| {
            let id = request.url().rsplit('/').next().unwrap_or("base1");
            set_payload(id)
        })
        .with("api.tcgdex.net/v2/en/sets", |_request: &Request| {
            json!([{ "id": "base1", "name": "Base Set", "logo": "https://images.test/base1/logo" }])
        })
        .with("api.tcgdex.net/v2/en/series/tcgp", |_request: &Request| pocket_series())
        .with("api.tcgdex.net/v2/en/cards/*", |request: &Request| {
            let id = request.url().rsplit('/').next().unwrap_or("base1-4");
            card_payload(id)
        });

    app.command("cards:sync tcg").await.assert_successful();

    app.get("/cartas?q=pikachu")
        .await
        .assert_ok()
        .assert_inertia()
        .component("Cards/Index")
        .has_count("listing.items", 1)
        .first("listing.items", |card| {
            card.satisfies("name", |name: String| name == "Pikachu")
                .satisfies("image", |image: Option<String>| image.is_none())
                .satisfies("priceUsd", |price: Option<f64>| price.is_none())
                .satisfies("priceEur", |price: Option<f64>| price.is_none())
                .etc()
        });
}

#[laravel::test]
async fn a_partial_failure_keeps_existing_cards(app: Application) -> laravel::Result<()> {
    {
        let _http = client::fake()
            .with("api.tcgdex.net/v2/en/sets/*", |request: &Request| {
                let id = request.url().rsplit('/').next().unwrap_or("base1");
                set_payload(id)
            })
            .with("api.tcgdex.net/v2/en/sets", |_request: &Request| {
                json!([{ "id": "base1", "name": "Base Set", "logo": "https://images.test/base1/logo" }])
            })
            .with("api.tcgdex.net/v2/en/series/tcgp", |_request: &Request| pocket_series())
            .with("api.tcgdex.net/v2/en/cards/*", |request: &Request| {
                let id = request.url().rsplit('/').next().unwrap_or("base1-4");
                card_payload(id)
            });

        app.command("cards:sync tcg").await.assert_successful();
    }

    let _http = client::fake()
        .with("api.tcgdex.net/v2/en/sets/*", |request: &Request| {
            let id = request.url().rsplit('/').next().unwrap_or("base1");
            set_payload(id)
        })
        .with("api.tcgdex.net/v2/en/sets", |_request: &Request| {
            json!([{ "id": "base1", "name": "Base Set", "logo": "https://images.test/base1/logo" }])
        })
        .with("api.tcgdex.net/v2/en/series/tcgp", |_request: &Request| pocket_series())
        .with("api.tcgdex.net/v2/en/cards/*", |request: &Request| {
            if request.url().ends_with("/base1-58") {
                client::response().status(500)
            } else {
                let id = request.url().rsplit('/').next().unwrap_or("base1-4");
                client::response().json(card_payload(id))
            }
        });

    app.command("cards:sync tcg").await.assert_successful();

    app.assert_database_count("cards", 2).await;
    app.assert_database_has("cards", json!({ "id": "base1-4" })).await;
    app.assert_database_has("cards", json!({ "id": "base1-58" })).await;

    let last = CardSyncRun::query()
        .order_by(CardSyncRun::id.desc())
        .first()
        .await?
        .expect("sync run should exist");
    assert_eq!(last.status, "partial");
    assert_eq!(last.failed_count, 1);
    assert_eq!(last.cards_skipped, 1);

    Ok(())
}

#[laravel::test]
async fn an_empty_card_database_renders_without_calling_the_api(app: Application) {
    let http = client::fake();

    app.get("/cartas")
        .await
        .assert_ok()
        .assert_inertia()
        .component("Cards/Index")
        .has_count("listing.items", 0)
        .satisfies("listing.total", |total: Option<u32>| total == Some(0));

    app.get("/cartas?domain=pocket")
        .await
        .assert_ok()
        .assert_inertia()
        .component("Cards/Index")
        .has_count("listing.items", 0);

    http.assert_nothing_sent();
}
