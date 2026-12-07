use app::models::{NewsArticle, NewsSource};
use laravel::model::create;
use laravel::prelude::*;
use laravel::testing::prelude::*;

async fn create_source(name: &str, slug: &str) -> NewsSource {
    create!(NewsSource {
        name,
        slug,
        feed_url: format!("https://news.test/{slug}.xml"),
        site_url: Some("https://news.test".to_string()),
        language: "pt-BR",
        active: true,
        last_fetched_at: None,
    })
    .await
    .expect("source")
}

async fn create_article(source_id: i64, title: &str, slug: &str, status: &str, published_at: &str) -> NewsArticle {
    create!(NewsArticle {
        source_id,
        title,
        slug,
        url: format!("https://news.test/{slug}"),
        summary: Some("Resumo da notícia".to_string()),
        content: Some("<p>Conteúdo da notícia</p>".to_string()),
        image_url: Some("https://images.test/news.jpg".to_string()),
        author: Some("Redação".to_string()),
        published_at: published_at.parse::<laravel::time::Timestamp>().expect("date"),
        status,
        content_hash: "seed",
        reviewed_by: None,
        reviewed_at: None,
        review_note: None,
    })
    .await
    .expect("article")
}

#[laravel::test]
async fn the_public_news_listing_shows_only_published_articles(app: Application) -> laravel::Result<()> {
    let source = create_source("Fonte A", "fonte-a").await;
    let other = create_source("Fonte B", "fonte-b").await;
    create_article(
        source.id,
        "Publicada A",
        "publicada-a",
        "published",
        "2026-12-06T10:00:00Z",
    )
    .await;
    create_article(
        other.id,
        "Publicada B",
        "publicada-b",
        "published",
        "2026-12-05T10:00:00Z",
    )
    .await;
    create_article(source.id, "Rascunho", "rascunho", "draft", "2026-12-07T10:00:00Z").await;
    create_article(source.id, "Rejeitada", "rejeitada", "rejected", "2026-12-04T10:00:00Z").await;

    app.get("/noticias")
        .await
        .assert_ok()
        .assert_inertia()
        .component("News/Index")
        .has_count("listing.items", 2)
        .satisfies("listing.total", |total: u32| total == 2)
        .first("listing.items", |article| {
            article.satisfies("title", |title: String| title == "Publicada A").etc()
        });

    app.get("/noticias?source=fonte-a")
        .await
        .assert_ok()
        .assert_inertia()
        .component("News/Index")
        .has_count("listing.items", 1)
        .satisfies("listing.items.0.title", |title: String| title == "Publicada A");

    app.get("/noticias?from=2026-12-05&to=2026-12-05")
        .await
        .assert_ok()
        .assert_inertia()
        .component("News/Index")
        .has_count("listing.items", 1)
        .satisfies("listing.items.0.title", |title: String| title == "Publicada B");

    Ok(())
}

#[laravel::test]
async fn the_news_listing_paginates(app: Application) -> laravel::Result<()> {
    let source = create_source("Fonte A", "fonte-a").await;

    for index in 1..=13 {
        create_article(
            source.id,
            &format!("Notícia {index}"),
            &format!("noticia-{index}"),
            "published",
            "2026-12-06T10:00:00Z",
        )
        .await;
    }

    app.get("/noticias")
        .await
        .assert_ok()
        .assert_inertia()
        .component("News/Index")
        .has_count("listing.items", 12)
        .satisfies("listing.hasNext", |has_next: bool| has_next)
        .satisfies("listing.totalPages", |pages: u32| pages == 2);

    app.get("/noticias?page=2")
        .await
        .assert_ok()
        .assert_inertia()
        .component("News/Index")
        .has_count("listing.items", 1)
        .satisfies("listing.hasPrevious", |has_previous: bool| has_previous);

    Ok(())
}

#[laravel::test]
async fn the_public_article_shows_source_content_and_related(app: Application) -> laravel::Result<()> {
    let source = create_source("Fonte A", "fonte-a").await;
    create_article(source.id, "Principal", "principal", "published", "2026-12-06T10:00:00Z").await;
    create_article(
        source.id,
        "Relacionada",
        "relacionada",
        "published",
        "2026-12-05T10:00:00Z",
    )
    .await;

    app.get("/noticias/principal")
        .await
        .assert_ok()
        .assert_inertia()
        .component("News/Show")
        .satisfies("article.title", |title: String| title == "Principal")
        .satisfies("article.sourceName", |name: String| name == "Fonte A")
        .satisfies("article.author", |author: Option<String>| {
            author.as_deref() == Some("Redação")
        })
        .has_count("article.related", 1)
        .satisfies("article.related.0.title", |title: String| title == "Relacionada");

    let response = app.get("/noticias/principal").await;
    response.assert_see("og:type").assert_see("Principal");

    Ok(())
}

#[laravel::test]
async fn drafts_rejected_and_unknown_articles_return_not_found(app: Application) {
    let source = create_source("Fonte A", "fonte-a").await;
    create_article(source.id, "Rascunho", "rascunho", "draft", "2026-12-07T10:00:00Z").await;
    create_article(source.id, "Rejeitada", "rejeitada", "rejected", "2026-12-07T10:00:00Z").await;

    app.get("/noticias/rascunho").await.assert_not_found();
    app.get("/noticias/rejeitada").await.assert_not_found();
    app.get("/noticias/inexistente").await.assert_not_found();
}
