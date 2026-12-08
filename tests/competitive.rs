use app::models::{CompetitiveSnapshot, CompetitiveUsage};
use laravel::http::client;
use laravel::model::create;
use laravel::testing::prelude::*;
use serde_json::{Value, json};

fn chaos(kingambit_usage: f64) -> Value {
    json!({
        "info": { "cutoff": 1825.0, "number of battles": 1000, "metagame": "gen9ou" },
        "data": {
            "Kingambit": {
                "usage": kingambit_usage,
                "Raw count": 600,
                "Moves": {
                    "suckerpunch": 2850.0,
                    "ironhead": 2400.0,
                    "": 30.0,
                    "neverused": 0.0
                },
                "Items": { "leftovers": 1500.0 },
                "Abilities": { "supremeoverlord": 2700.0 },
                "Teammates": { "Great Tusk": 900.0 },
                "Spreads": { "Adamant:252/252/0/0/4/0": 1200.0 }
            },
            "Great Tusk": {
                "usage": 0.2,
                "Raw count": 400,
                "Moves": { "headlongrush": 1400.0 },
                "Items": { "boosterenergy": 1200.0 },
                "Abilities": { "protosynthesis": 2000.0 },
                "Teammates": { "Kingambit": 600.0 },
                "Spreads": { "Jolly:0/252/0/0/4/252": 1100.0 }
            }
        }
    })
}

#[laravel::test]
async fn competitive_sync_persists_and_is_idempotent(app: Application) -> laravel::Result<()> {
    let _http = client::fake().with("smogon.com/stats/2024-01/chaos/gen9ou-1825.json", chaos(0.3));

    app.command("competitive:sync 2024-01 gen9ou 1825")
        .await
        .assert_successful();

    app.assert_database_count("competitive_snapshots", 1).await;
    app.assert_database_count("competitive_usage", 2).await;
    app.assert_database_has(
        "competitive_snapshots",
        json!({
            "generation": "gen9",
            "format": "gen9ou",
            "month": "2024-01",
            "rating": "1825",
            "battles": 1000,
        }),
    )
    .await;
    app.assert_database_has(
        "competitive_usage",
        json!({ "pokemon_name": "Kingambit", "rank": 1, "usage": 30.0, "raw_count": 600 }),
    )
    .await;

    let snapshot = CompetitiveSnapshot::query().first().await?.expect("snapshot");
    assert_eq!(snapshot.checksum.len(), 64);
    assert!(snapshot.source_url.ends_with("/2024-01/chaos/gen9ou-1825.json"));

    let entries_before = sql_count("competitive_entries").await?;

    app.command("competitive:sync 2024-01 gen9ou 1825")
        .await
        .assert_successful();

    app.assert_database_count("competitive_snapshots", 1).await;
    app.assert_database_count("competitive_usage", 2).await;
    assert_eq!(sql_count("competitive_entries").await?, entries_before);

    Ok(())
}

#[laravel::test]
async fn unavailable_periods_fail_explicitly(app: Application) {
    let _http = client::fake().with(
        "smogon.com/stats/2024-02/chaos/gen9ou-1825.json",
        client::response().status(404),
    );

    app.command("competitive:sync 2024-02 gen9ou 1825")
        .await
        .assert_failed();

    app.assert_database_count("competitive_snapshots", 0).await;
}

#[laravel::test]
async fn the_competitive_page_lists_usage_with_filters_and_trend(app: Application) -> laravel::Result<()> {
    let _http = client::fake().with("smogon.com/stats/2024-01/chaos/gen9ou-1825.json", chaos(0.3));
    app.command("competitive:sync 2024-01 gen9ou 1825")
        .await
        .assert_successful();

    let previous = create!(CompetitiveSnapshot {
        generation: "gen9",
        format: "gen9ou",
        month: "2023-12",
        rating: "1825",
        cutoff: 1825.0,
        battles: 900,
        source_url: "https://www.smogon.com/stats/2023-12/chaos/gen9ou-1825.json",
        checksum: "previous",
        fetched_at: laravel::now(),
    })
    .await?;
    create!(CompetitiveUsage {
        snapshot_id: previous.id,
        pokemon_name: "Kingambit",
        rank: 1,
        usage: 20.0,
        raw_count: 500,
    })
    .await?;

    app.get("/competitivo")
        .await
        .assert_ok()
        .assert_inertia()
        .component("Competitivo/Index")
        .has_count("data.periods", 2)
        .has_count("data.usage", 2)
        .satisfies("data.selected.month", |month: String| month == "2024-01")
        .first("data.usage", |usage| {
            usage
                .satisfies("name", |name: String| name == "Kingambit")
                .satisfies("usage", |usage: f64| usage == 30.0)
                .satisfies("delta", |delta: Option<f64>| delta == Some(10.0))
                .etc()
        });

    app.get("/competitivo?format=gen9ou&month=2024-01&rating=1825")
        .await
        .assert_ok()
        .assert_inertia()
        .component("Competitivo/Index")
        .has_count("data.usage", 2);

    Ok(())
}

#[laravel::test]
async fn the_competitive_detail_shows_breakdowns(app: Application) -> laravel::Result<()> {
    let _http = client::fake().with("smogon.com/stats/2024-01/chaos/gen9ou-1825.json", chaos(0.3));
    app.command("competitive:sync 2024-01 gen9ou 1825")
        .await
        .assert_successful();

    let usage = CompetitiveUsage::query()
        .filter(CompetitiveUsage::pokemon_name.eq("Kingambit"))
        .first()
        .await?
        .expect("usage");

    app.get(format!("/competitivo/{}", usage.id))
        .await
        .assert_ok()
        .assert_inertia()
        .component("Competitivo/Show")
        .satisfies("data.name", |name: String| name == "Kingambit")
        .satisfies("data.usage", |usage: f64| usage == 30.0)
        .has_count("data.groups", 5)
        .first("data.groups", |group| {
            group
                .satisfies("kind", |kind: String| kind == "moves")
                .has_count("entries", 2)
                .satisfies("entries.0.name", |name: String| name == "suckerpunch")
                .satisfies("entries.0.percent", |percent: f64| (percent - 95.0).abs() < 0.001)
                .etc()
        });

    Ok(())
}

#[laravel::test]
async fn an_empty_competitive_database_renders_the_empty_state(app: Application) {
    app.get("/competitivo")
        .await
        .assert_ok()
        .assert_inertia()
        .component("Competitivo/Index")
        .satisfies("data.periods", |periods: Vec<Value>| periods.is_empty())
        .satisfies("data.selected", |selected: Option<Value>| selected.is_none());

    app.get("/competitivo/999").await.assert_not_found();
}

async fn sql_count(table: &str) -> laravel::Result<u64> {
    laravel::db::table(table).count().await
}

#[laravel::test]
async fn the_preview_direction_renders_the_pokenav_shell(app: Application) {
    app.get("/competitivo?direction=b2")
        .await
        .assert_ok()
        .assert_inertia()
        .component("Competitivo/Index")
        .satisfies("authenticated", |authenticated: bool| !authenticated);
}
