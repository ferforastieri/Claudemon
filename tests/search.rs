use app::models::{Card, CardSet, CompetitiveSnapshot, CompetitiveUsage, NewsArticle, NewsSource, Pokemon};
use laravel::model::create;
use laravel::testing::prelude::*;
use serde_json::json;

async fn seed() -> laravel::Result<()> {
    for (index, name) in ["pikachu", "pichu", "pikablu", "pikachu2", "pikachu3", "pikachu4"]
        .into_iter()
        .enumerate()
    {
        create!(Pokemon {
            id: 100 + index as i64,
            name,
            image: "https://images.test/pokemon.png",
            shiny_image: None,
            height_m: 0.4,
            weight_kg: 6.0,
            base_experience: Some(112),
            source: "test",
            source_updated_at: laravel::now(),
            content_hash: "seed",
        })
        .await?;
    }

    create!(CardSet {
        id: "base1".to_string(),
        domain: "tcg",
        name: "Base Set",
        series_id: Some("base".to_string()),
        release_date: Some("1999-01-09".to_string()),
        logo: None,
        card_count_official: Some(102),
        card_count_total: Some(102),
        source: "tcgdex",
        source_updated_at: laravel::now(),
        content_hash: "seed",
    })
    .await?;
    create!(Card {
        id: "base1-25".to_string(),
        set_id: "base1".to_string(),
        set_name: "Base Set".to_string(),
        set_release_date: Some("1999-01-09".to_string()),
        domain: "tcg",
        local_id: Some("25".to_string()),
        number: Some(25),
        name: "Pikachu".to_string(),
        image: None,
        rarity: Some("Rare".to_string()),
        category: Some("Pokemon".to_string()),
        hp: Some(40),
        types: json!(["Lightning"]),
        source: "tcgdex",
        source_updated_at: laravel::now(),
        content_hash: "seed",
    })
    .await?;

    let source = create!(NewsSource {
        name: "Fonte",
        slug: "fonte",
        feed_url: "https://news.test/feed.xml",
        site_url: None,
        language: "pt-BR",
        active: true,
        last_fetched_at: None,
    })
    .await?;
    create!(NewsArticle {
        source_id: source.id,
        title: "Pikachu publicado",
        slug: "pikachu-publicado",
        url: "https://news.test/pikachu",
        summary: Some("Resumo".to_string()),
        content: Some("Conteúdo".to_string()),
        image_url: None,
        author: None,
        published_at: laravel::now(),
        status: "published",
        content_hash: "seed",
        reviewed_by: None,
        reviewed_at: None,
        review_note: None,
    })
    .await?;
    create!(NewsArticle {
        source_id: source.id,
        title: "Pikachu rascunho",
        slug: "pikachu-rascunho",
        url: "https://news.test/rascunho",
        summary: Some("Rascunho".to_string()),
        content: Some("Rascunho".to_string()),
        image_url: None,
        author: None,
        published_at: laravel::now(),
        status: "draft",
        content_hash: "draft",
        reviewed_by: None,
        reviewed_at: None,
        review_note: None,
    })
    .await?;

    let snapshot = create!(CompetitiveSnapshot {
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
    create!(CompetitiveUsage {
        snapshot_id: snapshot.id,
        pokemon_name: "Pikachu",
        rank: 1,
        usage: 10.0,
        raw_count: 100,
    })
    .await?;

    Ok(())
}

#[laravel::test]
async fn global_search_groups_results_and_excludes_drafts(app: Application) -> laravel::Result<()> {
    seed().await?;

    app.get("/buscar?q=pika")
        .await
        .assert_ok()
        .assert_inertia()
        .component("Search/Index")
        .satisfies("query", |query: String| query == "pika")
        .satisfies("results.pokemon", |items: Vec<serde_json::Value>| items.len() == 5)
        .satisfies("results.cards", |items: Vec<serde_json::Value>| items.len() == 1)
        .satisfies("results.news", |items: Vec<serde_json::Value>| items.len() == 1)
        .satisfies("results.competitive", |items: Vec<serde_json::Value>| items.len() == 1)
        .satisfies("results.news.0.title", |title: String| title == "Pikachu publicado");

    Ok(())
}

#[laravel::test]
async fn global_search_empty_and_no_results_states(app: Application) -> laravel::Result<()> {
    seed().await?;

    app.get("/buscar")
        .await
        .assert_ok()
        .assert_inertia()
        .component("Search/Index")
        .satisfies("results.pokemon", |items: Vec<serde_json::Value>| items.is_empty())
        .satisfies("results.cards", |items: Vec<serde_json::Value>| items.is_empty())
        .satisfies("results.news", |items: Vec<serde_json::Value>| items.is_empty())
        .satisfies("results.competitive", |items: Vec<serde_json::Value>| items.is_empty());

    app.get("/buscar?q=zzzz")
        .await
        .assert_ok()
        .assert_inertia()
        .component("Search/Index")
        .satisfies("results.pokemon", |items: Vec<serde_json::Value>| items.is_empty())
        .satisfies("results.news", |items: Vec<serde_json::Value>| items.is_empty());

    Ok(())
}
