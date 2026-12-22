use app::models::{NewsArticle, NewsIngestionRun, NewsSource, User};
use laravel::http::client;
use laravel::model::create;
use laravel::prelude::*;
use laravel::queue;
use laravel::testing::prelude::*;

const RSS: &str = r#"<?xml version="1.0" encoding="UTF-8"?>
<rss version="2.0">
  <channel>
    <title>Claudemon News</title>
    <link>https://news.test</link>
    <description>Notícias de teste</description>
    <item>
      <title>Pokémon GO anuncia evento</title>
      <link>https://news.test/pokemon-go?utm_source=feed&amp;id=1</link>
      <guid>pokemon-go</guid>
      <pubDate>Mon, 07 Dec 2026 10:00:00 GMT</pubDate>
      <description><![CDATA[<p>Resumo do evento <script>alert(1)</script></p>]]></description>
    </item>
    <item>
      <title>Pokémon GO anuncia evento</title>
      <link>https://news.test/pokemon-go/?id=1&amp;utm_campaign=feed</link>
      <guid>pokemon-go-copy</guid>
      <pubDate>Mon, 07 Dec 2026 10:00:00 GMT</pubDate>
      <description><![CDATA[<p>Resumo duplicado</p>]]></description>
    </item>
    <item>
      <title>Novo set de cartas</title>
      <link>https://news.test/novo-set/</link>
      <guid>novo-set</guid>
      <pubDate>Tue, 08 Dec 2026 09:30:00 GMT</pubDate>
      <description><![CDATA[<p>Detalhes do set.</p>]]></description>
    </item>
  </channel>
</rss>"#;

async fn create_source(name: &str) -> NewsSource {
    create!(NewsSource {
        name,
        slug: "fonte-teste",
        feed_url: "https://news.test/rss",
        site_url: Some("https://news.test".to_string()),
        language: "pt-BR",
        active: true,
        last_fetched_at: None,
    })
    .await
    .expect("source")
}

async fn create_article(source_id: i64, title: &str, slug: &str, url: &str) -> NewsArticle {
    create!(NewsArticle {
        source_id,
        title,
        slug,
        url,
        summary: Some("Resumo".to_string()),
        content: Some("<p>Conteúdo</p>".to_string()),
        image_url: None,
        author: None,
        published_at: laravel::now(),
        status: "draft",
        content_hash: "seed",
        reviewed_by: None,
        reviewed_at: None,
        review_note: None,
    })
    .await
    .expect("article")
}

#[laravel::test]
async fn news_ingestion_creates_drafts_and_deduplicates(app: Application) -> laravel::Result<()> {
    let _source = create_source("Fonte Teste").await;
    let _http = client::fake().with("news.test/rss", RSS);

    app.command("news:sync").await.assert_successful();

    app.assert_database_count("news_articles", 2).await;
    app.assert_database_has(
        "news_articles",
        serde_json::json!({ "url": "https://news.test/pokemon-go?id=1", "status": "draft" }),
    )
    .await;
    app.assert_database_has(
        "news_articles",
        serde_json::json!({ "url": "https://news.test/novo-set", "status": "draft" }),
    )
    .await;

    let article = NewsArticle::query()
        .filter(NewsArticle::url.eq("https://news.test/pokemon-go?id=1"))
        .first()
        .await?
        .expect("article");
    assert!(!article.content.as_deref().unwrap_or_default().contains("<script"));
    assert!(article.published_at.to_string().len() > 10);

    let run = NewsIngestionRun::query().first().await?.expect("run");
    assert_eq!(run.items_found, 3);
    assert_eq!(run.created_count, 2);
    assert_eq!(run.skipped_count, 1);
    assert_eq!(run.failed_count, 0);

    app.command("news:sync").await.assert_successful();

    app.assert_database_count("news_articles", 2).await;
    let last = NewsIngestionRun::query()
        .order_by(NewsIngestionRun::id.desc())
        .first()
        .await?
        .expect("run");
    assert_eq!(last.created_count, 0);
    assert_eq!(last.skipped_count, 3);

    Ok(())
}

#[laravel::test]
async fn only_admins_can_open_the_moderation_panel(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let admin = User::factory().create().await?;

    app.command(&format!("user:admin {}", admin.email))
        .await
        .assert_successful();
    let admin = User::find(admin.id).await?.expect("admin");

    app.get("/admin/noticias").await.assert_redirect_to("/login");

    app.get("/api/admin/news").acting_as(&user).await.assert_forbidden();

    app.get("/api/admin/news")
        .acting_as(&admin)
        .await
        .assert_ok()
        .assert_json_count_at("drafts", 0);

    app.get("/admin/noticias")
        .acting_as(&admin)
        .await
        .assert_ok()
        .assert_see("Claudemon");

    Ok(())
}

#[laravel::test]
async fn admins_can_publish_and_reject_articles(app: Application) -> laravel::Result<()> {
    let admin = User::factory().create().await?;
    app.command(&format!("user:admin {}", admin.email))
        .await
        .assert_successful();
    let admin = User::find(admin.id).await?.expect("admin");
    let source = create_source("Fonte Teste").await;
    let publish = create_article(source.id, "Publicar", "publicar", "https://news.test/publicar").await;
    let reject = create_article(source.id, "Rejeitar", "rejeitar", "https://news.test/rejeitar").await;
    let queue = queue::fake();

    app.post(format!("/api/admin/news/{}/publish", publish.id))
        .acting_as(&admin)
        .json(serde_json::json!({ "note": "Aprovado" }))
        .await
        .assert_ok()
        .assert_json_path("status", "Notícia publicada.");

    app.post(format!("/api/admin/news/{}/reject", reject.id))
        .acting_as(&admin)
        .json(serde_json::json!({ "note": "Fora do escopo" }))
        .await
        .assert_ok()
        .assert_json_path("status", "Notícia rejeitada.");

    let published = NewsArticle::find(publish.id).await?.expect("published");
    assert_eq!(published.status, "published");
    assert_eq!(published.reviewed_by, Some(admin.id));

    let rejected = NewsArticle::find(reject.id).await?.expect("rejected");
    assert_eq!(rejected.status, "rejected");
    assert_eq!(rejected.review_note.as_deref(), Some("Fora do escopo"));

    app.assert_database_count("news_reviews", 2).await;
    queue.assert_pushed_where::<app::jobs::IndexDocuments>(|_| true);

    Ok(())
}

#[laravel::test]
async fn rejection_requires_a_note(app: Application) -> laravel::Result<()> {
    let admin = User::factory().create().await?;
    app.command(&format!("user:admin {}", admin.email))
        .await
        .assert_successful();
    let admin = User::find(admin.id).await?.expect("admin");
    let source = create_source("Fonte Teste").await;
    let article = create_article(source.id, "Rejeitar", "rejeitar", "https://news.test/rejeitar").await;

    app.post(format!("/api/admin/news/{}/reject", article.id))
        .acting_as(&admin)
        .json(serde_json::json!({ "note": "" }))
        .await
        .assert_status(422)
        .assert_invalid(&["note"]);

    Ok(())
}

#[laravel::test]
async fn admins_can_add_sources_and_retry_ingestion(app: Application) -> laravel::Result<()> {
    let admin = User::factory().create().await?;
    app.command(&format!("user:admin {}", admin.email))
        .await
        .assert_successful();
    let admin = User::find(admin.id).await?.expect("admin");

    app.post("/api/admin/sources")
        .acting_as(&admin)
        .json(serde_json::json!({
            "name": "Nova Fonte",
            "feed_url": "https://news.test/feed.xml",
            "site_url": "https://news.test"
        }))
        .await
        .assert_ok()
        .assert_json_path("status", "Fonte cadastrada.");

    app.assert_database_count("news_sources", 1).await;
    let source = NewsSource::query().first().await?.expect("source");

    let queue = queue::fake();

    app.post(format!("/api/admin/sources/{}/retry", source.id))
        .acting_as(&admin)
        .await
        .assert_ok()
        .assert_json_path("status", "Ingestão reenfileirada.");

    queue.assert_pushed_where::<app::jobs::IngestNewsSource>(|job| job.source_id == source.id);

    Ok(())
}
