use std::collections::HashMap;

use laravel::db;
use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::prelude::*;
use serde::Serialize;

use crate::jobs::{IndexDocuments, IngestNewsSource};
use crate::models::{AdminPolicy, NewsArticle, NewsIngestionRun, NewsReview, NewsSource, User};
use crate::services::news_ingest::slugify;

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct AdminArticle {
    id: i64,
    title: String,
    slug: String,
    url: String,
    status: String,
    source_name: String,
    published_at: laravel::time::Timestamp,
    summary: Option<String>,
    review_note: Option<String>,
    reviewed_at: Option<laravel::time::Timestamp>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct ReviewEntry {
    decision: String,
    note: Option<String>,
    reviewer_name: String,
    created_at: laravel::time::Timestamp,
}

#[laravel::input]
#[validate(authenticated)]
pub struct PublishArticle {
    #[validate(max_length(500))]
    note: Option<String>,
}

#[laravel::input]
#[validate(authenticated)]
pub struct RejectArticle {
    #[validate(required.message("Explique o motivo da rejeição."), max_length(500))]
    note: String,
}

#[laravel::input]
#[validate(authenticated)]
pub struct NewSource {
    #[validate(required.message("Informe o nome da fonte."), max_length(255))]
    name: String,
    #[validate(required.message("Informe a URL do feed."), url.message("Informe uma URL de feed válida."))]
    feed_url: String,
    #[validate(url.message("Informe uma URL de site válida."))]
    site_url: Option<String>,
}

pub async fn index(user: Authenticated<User>) -> laravel::Result<Page> {
    user.authorize(AdminPolicy::access, ()).await?;

    let sources = NewsSource::query().order_by(NewsSource::name).get().await?;
    let source_names: HashMap<i64, String> = sources.iter().map(|source| (source.id, source.name.clone())).collect();
    let drafts = NewsArticle::query()
        .filter(NewsArticle::status.eq("draft"))
        .order_by(NewsArticle::published_at.desc())
        .get()
        .await?
        .into_iter()
        .map(|article| admin_article(article, &source_names))
        .collect::<Vec<_>>();
    let recent = NewsArticle::query()
        .filter(NewsArticle::status.eq("published") | NewsArticle::status.eq("rejected"))
        .order_by(NewsArticle::reviewed_at.desc())
        .limit(20)
        .get()
        .await?
        .into_iter()
        .map(|article| admin_article(article, &source_names))
        .collect::<Vec<_>>();
    let runs = NewsIngestionRun::query()
        .order_by(NewsIngestionRun::started_at.desc())
        .limit(30)
        .get()
        .await?;

    Ok(inertia::render(
        "Admin/News/Index",
        props! {
            sources,
            drafts,
            recent,
            runs,
        },
    ))
}

pub async fn show(user: Authenticated<User>, Params(id): Params<i64>) -> laravel::Result<Page> {
    user.authorize(AdminPolicy::access, ()).await?;

    let article = NewsArticle::find(id).await?.ok_or_else(|| laravel::abort(404))?;
    let source = NewsSource::find(article.source_id)
        .await?
        .ok_or_else(|| laravel::abort(404))?;
    let reviews = NewsReview::query()
        .filter(NewsReview::article_id.eq(id))
        .order_by(NewsReview::created_at.desc())
        .get()
        .await?;
    let reviewer_ids: Vec<u64> = reviews
        .iter()
        .map(|review| review.reviewer_id)
        .collect::<std::collections::HashSet<_>>()
        .into_iter()
        .collect();
    let reviewer_names: HashMap<u64, String> = User::query()
        .filter(User::id.is_in(reviewer_ids))
        .get()
        .await?
        .into_iter()
        .map(|user| (user.id, user.name))
        .collect();
    let reviews = reviews
        .into_iter()
        .map(|review| ReviewEntry {
            decision: review.decision,
            note: review.note,
            reviewer_name: reviewer_names
                .get(&review.reviewer_id)
                .cloned()
                .unwrap_or_else(|| format!("Usuário #{}", review.reviewer_id)),
            created_at: review.created_at,
        })
        .collect::<Vec<_>>();

    Ok(inertia::render(
        "Admin/News/Show",
        props! {
            article,
            source,
            reviews,
        },
    ))
}

pub async fn publish(
    user: Authenticated<User>,
    Params(id): Params<i64>,
    Valid(form): Valid<PublishArticle>,
) -> laravel::Result<Redirect> {
    user.authorize(AdminPolicy::access, ()).await?;

    let mut article = NewsArticle::find(id).await?.ok_or_else(|| laravel::abort(404))?;

    db::transaction(async |_| {
        update!(article {
            status: "published",
            reviewed_by: Some(user.id),
            reviewed_at: Some(laravel::now()),
            review_note: form.note.clone(),
        })
        .await?;

        create!(NewsReview {
            article_id: id,
            reviewer_id: user.id,
            decision: "published",
            note: form.note.clone(),
            created_at: laravel::now(),
        })
        .await?;

        Ok(())
    })
    .await?;

    IndexDocuments.dispatch().await?;

    Ok(Redirect::back().with("status", "Notícia publicada."))
}

pub async fn reject(
    user: Authenticated<User>,
    Params(id): Params<i64>,
    Valid(form): Valid<RejectArticle>,
) -> laravel::Result<Redirect> {
    user.authorize(AdminPolicy::access, ()).await?;

    let mut article = NewsArticle::find(id).await?.ok_or_else(|| laravel::abort(404))?;

    db::transaction(async |_| {
        update!(article {
            status: "rejected",
            reviewed_by: Some(user.id),
            reviewed_at: Some(laravel::now()),
            review_note: Some(form.note.clone()),
        })
        .await?;

        create!(NewsReview {
            article_id: id,
            reviewer_id: user.id,
            decision: "rejected",
            note: Some(form.note.clone()),
            created_at: laravel::now(),
        })
        .await?;

        Ok(())
    })
    .await?;

    Ok(Redirect::back().with("status", "Notícia rejeitada."))
}

pub async fn store_source(user: Authenticated<User>, Valid(form): Valid<NewSource>) -> laravel::Result<Redirect> {
    user.authorize(AdminPolicy::access, ()).await?;

    if !crate::services::news_ingest::is_safe_public_url(&form.feed_url) {
        laravel::validation::invalid!(
            feed_url => "Informe uma URL pública HTTP(S); endereços internos não são permitidos."
        );
    }

    let base = slugify(&form.name);
    let mut slug = base.clone();
    let mut attempt = 2;

    while NewsSource::query().filter(NewsSource::slug.eq(&slug)).exists().await? {
        slug = format!("{base}-{attempt}");
        attempt += 1;
    }

    create!(NewsSource {
        name: form.name,
        slug,
        feed_url: form.feed_url,
        site_url: form.site_url,
        language: "pt-BR",
        active: true,
        last_fetched_at: None,
    })
    .await?;

    Ok(Redirect::back().with("status", "Fonte cadastrada."))
}

pub async fn retry_source(user: Authenticated<User>, Params(id): Params<i64>) -> laravel::Result<Redirect> {
    user.authorize(AdminPolicy::access, ()).await?;

    let source = NewsSource::find(id).await?.ok_or_else(|| laravel::abort(404))?;

    IngestNewsSource { source_id: source.id }.dispatch().await?;

    Ok(Redirect::back().with("status", "Ingestão reenfileirada."))
}

fn admin_article(article: NewsArticle, source_names: &HashMap<i64, String>) -> AdminArticle {
    AdminArticle {
        id: article.id,
        title: article.title,
        slug: article.slug,
        url: article.url,
        status: article.status,
        source_name: source_names
            .get(&article.source_id)
            .cloned()
            .unwrap_or_else(|| "Fonte removida".to_string()),
        published_at: article.published_at,
        summary: article.summary,
        review_note: article.review_note,
        reviewed_at: article.reviewed_at,
    }
}
