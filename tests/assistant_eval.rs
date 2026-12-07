use app::models::{
    Card, CardSet, ChatConversation, ChatMessage, CompetitiveSnapshot, CompetitiveUsage, NewsArticle, NewsSource,
    Pokemon, User,
};
use laravel::http::client;
use laravel::model::create;
use laravel::testing::prelude::*;
use serde::Deserialize;
use serde_json::{Value, json};

#[derive(Debug, Deserialize)]
struct Dataset {
    cases: Vec<Case>,
}

#[derive(Debug, Deserialize)]
struct Case {
    id: String,
    question: String,
    tool: String,
    arguments: Value,
    answer: String,
    facts: Vec<String>,
    sources: Vec<String>,
    language: String,
    max_age_days: i64,
}

#[derive(Debug, Default)]
struct Scores {
    factual: f64,
    tools: f64,
    citations: f64,
    language: f64,
    freshness: f64,
}

fn dataset() -> Dataset {
    serde_json::from_str(include_str!("../evals/assistant_cases.json")).expect("assistant dataset")
}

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
    let source = create!(NewsSource {
        name: "Fonte RAG",
        slug: "fonte-rag",
        feed_url: "https://news.test/feed.xml",
        site_url: Some("https://news.test".to_string()),
        language: "pt-BR",
        active: true,
        last_fetched_at: None,
    })
    .await?;
    create!(NewsArticle {
        source_id: source.id,
        title: "Pikachu nas notícias",
        slug: "pikachu-noticias",
        url: "https://news.test/pikachu",
        summary: Some("Notícia sobre Pikachu".to_string()),
        content: Some("Conteúdo publicado sobre Pikachu.".to_string()),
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
        id: "base1-4".to_string(),
        set_id: "base1".to_string(),
        set_name: "Base Set".to_string(),
        set_release_date: Some("1999-01-09".to_string()),
        domain: "tcg",
        local_id: Some("4".to_string()),
        number: Some(4),
        name: "Charizard".to_string(),
        image: None,
        rarity: Some("Rare".to_string()),
        category: Some("Pokemon".to_string()),
        hp: Some(120),
        types: json!(["Fire"]),
        source: "tcgdex",
        source_updated_at: laravel::now(),
        content_hash: "seed",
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
        pokemon_name: "Kingambit",
        rank: 1,
        usage: 36.69,
        raw_count: 859270,
    })
    .await?;

    Ok(())
}

fn fake_tool(case: &Case) -> Value {
    json!({
        "model": "@cf/test",
        "choices": [{
            "message": {
                "content": null,
                "tool_calls": [{
                    "id": "call_1",
                    "type": "function",
                    "function": { "name": case.tool, "arguments": case.arguments.to_string() }
                }]
            }
        }]
    })
}

fn fake_final(case: &Case) -> Value {
    json!({
        "model": "@cf/test",
        "choices": [{ "message": { "content": case.answer } }],
        "usage": { "prompt_tokens": 10, "completion_tokens": 5, "total_tokens": 15 }
    })
}

async fn score_case(app: Application, case: &Case, fake: bool) -> laravel::Result<Scores> {
    let user = User::factory().create().await?;
    let _http = if fake {
        Some(client::fake().with(
            "gateway.ai.cloudflare.com/*",
            client::sequence().push(fake_tool(case)).push(fake_final(case)),
        ))
    } else {
        None
    };

    app.post("/chat")
        .acting_as(&user)
        .json(json!({ "message": case.question }))
        .await
        .assert_redirect_to("/");

    let conversation = ChatConversation::query()
        .filter(ChatConversation::user_id.eq(user.id))
        .first()
        .await?
        .expect("conversation");
    let assistant = ChatMessage::query()
        .filter(ChatMessage::conversation_id.eq(conversation.id))
        .filter(ChatMessage::role.eq("assistant"))
        .order_by(ChatMessage::id.desc())
        .first()
        .await?
        .expect("assistant message");

    let answer = assistant.content.to_lowercase();
    let citations = assistant
        .citations
        .as_ref()
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    let tools = assistant
        .tools_used
        .as_ref()
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    let factual = case
        .facts
        .iter()
        .filter(|fact| answer.contains(&fact.to_lowercase()))
        .count() as f64
        / case.facts.len().max(1) as f64;
    let tools_score = if tools.iter().any(|tool| tool.as_str() == Some(case.tool.as_str())) {
        1.0
    } else {
        0.0
    };
    let citations_score = if case.sources.iter().all(|source| {
        citations.iter().any(|citation| {
            citation
                .get("source")
                .and_then(Value::as_str)
                .is_some_and(|value| value.to_lowercase().contains(&source.to_lowercase()))
                || citation
                    .get("label")
                    .and_then(Value::as_str)
                    .is_some_and(|value| value.to_lowercase().contains(&source.to_lowercase()))
        })
    }) {
        1.0
    } else {
        0.0
    };
    let language = if case.language == "pt-BR"
        && [" de ", " da ", " é ", "pokémon", "não", "uma", "que ", "sobre"]
            .iter()
            .any(|marker| answer.contains(marker))
    {
        1.0
    } else {
        0.0
    };
    let today = laravel::now().to_string().chars().take(10).collect::<String>();
    let freshness = if citations.iter().all(|citation| {
        citation
            .get("retrievedAt")
            .and_then(Value::as_str)
            .is_some_and(|date| date.starts_with(&today))
    }) {
        1.0
    } else {
        0.0
    };
    let _ = case.max_age_days;

    Ok(Scores {
        factual,
        tools: tools_score,
        citations: citations_score,
        language,
        freshness,
    })
}

async fn run_suite(app: Application, fake: bool) -> laravel::Result<Scores> {
    seed().await?;
    let dataset = dataset();
    let mut total = Scores::default();
    let mut count = 0.0;

    for case in &dataset.cases {
        let scores = score_case(app.clone(), case, fake).await?;
        println!(
            "{}: factual={:.2} tools={:.2} citations={:.2} language={:.2} freshness={:.2}",
            case.id, scores.factual, scores.tools, scores.citations, scores.language, scores.freshness
        );
        total.factual += scores.factual;
        total.tools += scores.tools;
        total.citations += scores.citations;
        total.language += scores.language;
        total.freshness += scores.freshness;
        count += 1.0;
    }

    total.factual /= count;
    total.tools /= count;
    total.citations /= count;
    total.language /= count;
    total.freshness /= count;

    Ok(total)
}

fn assert_thresholds(scores: &Scores) {
    assert!(scores.factual >= 0.8, "factual abaixo do limite: {scores:?}");
    assert!(scores.tools >= 1.0, "ferramentas abaixo do limite: {scores:?}");
    assert!(scores.citations >= 0.8, "citações abaixo do limite: {scores:?}");
    assert!(scores.language >= 1.0, "idioma abaixo do limite: {scores:?}");
    assert!(scores.freshness >= 1.0, "atualidade abaixo do limite: {scores:?}");
}

#[laravel::test]
async fn fake_assistant_evaluation_meets_the_baseline(app: Application) -> laravel::Result<()> {
    let scores = run_suite(app, true).await?;
    println!("agregado: {scores:?}");
    assert_thresholds(&scores);

    Ok(())
}

#[laravel::test]
#[ignore = "requer credenciais reais de Workers AI/AI Gateway"]
async fn real_assistant_evaluation_meets_the_baseline(app: Application) -> laravel::Result<()> {
    let scores = run_suite(app, false).await?;
    println!("agregado real: {scores:?}");
    assert_thresholds(&scores);

    Ok(())
}
