use std::collections::HashMap;

use laravel::time::Timestamp;
use serde::Serialize;

use crate::models::{NewsArticle, NewsSource};

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ArticleSummary {
    pub id: i64,
    pub title: String,
    pub slug: String,
    pub summary: Option<String>,
    pub image_url: Option<String>,
    pub source_name: String,
    pub source_slug: String,
    pub published_at: Timestamp,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct NewsListing {
    pub items: Vec<ArticleSummary>,
    pub page: u32,
    pub per_page: u32,
    pub total: u32,
    pub total_pages: u32,
    pub has_previous: bool,
    pub has_next: bool,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ArticleDetail {
    pub id: i64,
    pub title: String,
    pub slug: String,
    pub url: String,
    pub summary: Option<String>,
    pub content: Option<String>,
    pub image_url: Option<String>,
    pub author: Option<String>,
    pub source_name: String,
    pub source_slug: String,
    pub source_url: String,
    pub published_at: Timestamp,
    pub related: Vec<ArticleSummary>,
}

pub async fn sources() -> laravel::Result<Vec<NewsSource>> {
    NewsSource::query()
        .filter(NewsSource::active.eq(true))
        .order_by(NewsSource::name)
        .get()
        .await
}

pub async fn listing(source: &str, from: &str, to: &str, page: u32, per_page: u32) -> laravel::Result<NewsListing> {
    let page = page.max(1);
    let per_page = per_page.max(1);
    let mut builder = NewsArticle::query().filter(NewsArticle::status.eq("published"));

    if !source.trim().is_empty() {
        let Some(source) = NewsSource::query()
            .filter(NewsSource::slug.eq(source.trim()))
            .first()
            .await?
        else {
            return Ok(empty(page, per_page));
        };

        builder = builder.filter(NewsArticle::source_id.eq(source.id));
    }

    if let Some(from) = parse_start(from) {
        builder = builder.filter(NewsArticle::published_at.ge(from));
    }

    if let Some(to) = parse_end(to) {
        builder = builder.filter(NewsArticle::published_at.le(to));
    }

    let total = builder.clone().count().await?;
    let rows = builder
        .order_by(NewsArticle::published_at.desc())
        .for_page(page as u64, per_page as u64)
        .get()
        .await?;
    let source_names = source_names().await?;
    let items = rows
        .into_iter()
        .map(|article| summary(article, &source_names))
        .collect::<Vec<_>>();
    let total = total as u32;
    let total_pages = total.div_ceil(per_page);

    Ok(NewsListing {
        items,
        page,
        per_page,
        total,
        total_pages,
        has_previous: page > 1,
        has_next: page < total_pages,
    })
}

pub async fn detail(slug: &str) -> laravel::Result<Option<ArticleDetail>> {
    let Some(article) = NewsArticle::query()
        .filter(NewsArticle::slug.eq(slug))
        .filter(NewsArticle::status.eq("published"))
        .first()
        .await?
    else {
        return Ok(None);
    };

    let Some(source) = NewsSource::find(article.source_id).await? else {
        return Ok(None);
    };

    let related_rows = NewsArticle::query()
        .filter(NewsArticle::status.eq("published"))
        .filter(NewsArticle::source_id.eq(article.source_id))
        .filter(NewsArticle::id.ne(article.id))
        .order_by(NewsArticle::published_at.desc())
        .limit(3)
        .get()
        .await?;
    let source_names = source_names().await?;
    let related = related_rows
        .into_iter()
        .map(|article| summary(article, &source_names))
        .collect();

    Ok(Some(ArticleDetail {
        id: article.id,
        title: article.title,
        slug: article.slug,
        url: article.url,
        summary: article.summary,
        content: article.content,
        image_url: article.image_url,
        author: article.author,
        source_name: source.name,
        source_slug: source.slug,
        source_url: source.site_url.unwrap_or(source.feed_url),
        published_at: article.published_at,
        related,
    }))
}

fn summary(article: NewsArticle, source_names: &HashMap<i64, (String, String)>) -> ArticleSummary {
    let (source_name, source_slug) = source_names
        .get(&article.source_id)
        .cloned()
        .unwrap_or_else(|| ("Fonte removida".to_string(), String::new()));

    ArticleSummary {
        id: article.id,
        title: article.title,
        slug: article.slug,
        summary: article.summary,
        image_url: article.image_url,
        source_name,
        source_slug,
        published_at: article.published_at,
    }
}

async fn source_names() -> laravel::Result<HashMap<i64, (String, String)>> {
    Ok(NewsSource::query()
        .get()
        .await?
        .into_iter()
        .map(|source| (source.id, (source.name, source.slug)))
        .collect())
}

fn empty(page: u32, per_page: u32) -> NewsListing {
    NewsListing {
        items: Vec::new(),
        page,
        per_page,
        total: 0,
        total_pages: 0,
        has_previous: page > 1,
        has_next: false,
    }
}

fn parse_start(value: &str) -> Option<Timestamp> {
    let value = value.trim();

    if value.is_empty() {
        return None;
    }

    format!("{value}T00:00:00Z").parse().ok()
}

fn parse_end(value: &str) -> Option<Timestamp> {
    let value = value.trim();

    if value.is_empty() {
        return None;
    }

    format!("{value}T23:59:59Z").parse().ok()
}
