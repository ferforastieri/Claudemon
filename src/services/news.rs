use std::collections::HashMap;

use crate::sqlx::{PgPool, Row};
use chrono::{NaiveDate, NaiveDateTime};

use crate::db::format_timestamp;
use crate::error::AppResult;
use crate::types::{ArticleDetail, ArticleSummary, NewsListing, NewsSource};

pub async fn sources(pool: &PgPool) -> AppResult<Vec<NewsSource>> {
    let rows = crate::sqlx::query(
        "SELECT id, name, slug, feed_url, site_url, language, active, last_fetched_at, created_at, updated_at
         FROM news_sources WHERE active = true ORDER BY name",
    )
    .fetch_all(pool)
    .await?;
    Ok(rows.iter().map(news_source).collect())
}

pub fn news_source(row: &crate::sqlx::postgres::PgRow) -> NewsSource {
    NewsSource {
        id: row.get("id"),
        name: row.get("name"),
        slug: row.get("slug"),
        feed_url: row.get("feed_url"),
        site_url: row.get("site_url"),
        language: row.get("language"),
        active: row.get("active"),
        last_fetched_at: row
            .get::<Option<NaiveDateTime>, _>("last_fetched_at")
            .map(format_timestamp),
        created_at: row.get::<Option<NaiveDateTime>, _>("created_at").map(format_timestamp),
        updated_at: row.get::<Option<NaiveDateTime>, _>("updated_at").map(format_timestamp),
    }
}

pub async fn listing(
    pool: &PgPool,
    source: &str,
    from: &str,
    to: &str,
    page: u32,
    per_page: u32,
) -> AppResult<NewsListing> {
    let page = page.max(1);
    let per_page = per_page.max(1);
    let mut source_id: Option<i64> = None;
    if !source.trim().is_empty() {
        let found: Option<i64> = crate::sqlx::query_scalar("SELECT id FROM news_sources WHERE slug = $1")
            .bind(source.trim())
            .fetch_optional(pool)
            .await?;
        let Some(found) = found else {
            return Ok(empty(page, per_page));
        };
        source_id = Some(found);
    }
    let from_ts = parse_start(from);
    let to_ts = parse_end(to);

    let total: i64 = crate::sqlx::query_scalar(
        "SELECT count(*) FROM news_articles
         WHERE status = 'published'
           AND ($1::bigint IS NULL OR source_id = $1)
           AND ($2::timestamp IS NULL OR published_at >= $2)
           AND ($3::timestamp IS NULL OR published_at <= $3)",
    )
    .bind(source_id)
    .bind(from_ts)
    .bind(to_ts)
    .fetch_one(pool)
    .await?;

    let rows = crate::sqlx::query(
        "SELECT id, source_id, title, slug, summary, image_url, published_at
         FROM news_articles
         WHERE status = 'published'
           AND ($1::bigint IS NULL OR source_id = $1)
           AND ($2::timestamp IS NULL OR published_at >= $2)
           AND ($3::timestamp IS NULL OR published_at <= $3)
         ORDER BY published_at DESC
         LIMIT $4 OFFSET $5",
    )
    .bind(source_id)
    .bind(from_ts)
    .bind(to_ts)
    .bind(i64::from(per_page))
    .bind(i64::from(page - 1) * i64::from(per_page))
    .fetch_all(pool)
    .await?;
    let names = source_names(pool).await?;
    let items = rows
        .into_iter()
        .map(|row| ArticleSummary {
            id: row.get("id"),
            title: row.get("title"),
            slug: row.get("slug"),
            summary: row.get("summary"),
            image_url: row.get("image_url"),
            source_name: names
                .get(&row.get::<i64, _>("source_id"))
                .map(|value| value.0.clone())
                .unwrap_or_else(|| "Fonte removida".to_string()),
            source_slug: names
                .get(&row.get::<i64, _>("source_id"))
                .map(|value| value.1.clone())
                .unwrap_or_default(),
            published_at: format_timestamp(row.get("published_at")),
        })
        .collect();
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

pub async fn detail(pool: &PgPool, slug: &str) -> AppResult<Option<ArticleDetail>> {
    let row = crate::sqlx::query(
        "SELECT id, source_id, title, slug, url, summary, content, image_url, author, published_at
         FROM news_articles WHERE slug = $1 AND status = 'published' LIMIT 1",
    )
    .bind(slug)
    .fetch_optional(pool)
    .await?;
    let Some(row) = row else {
        return Ok(None);
    };
    let source_id: i64 = row.get("source_id");
    let source = crate::sqlx::query(
        "SELECT id, name, slug, feed_url, site_url, language, active, last_fetched_at, created_at, updated_at
         FROM news_sources WHERE id = $1",
    )
    .bind(source_id)
    .fetch_optional(pool)
    .await?;
    let Some(source) = source else {
        return Ok(None);
    };
    let source_url: Option<String> = source.get("site_url");
    let feed_url: String = source.get("feed_url");
    let article_id: i64 = row.get("id");
    let related_rows = crate::sqlx::query(
        "SELECT id, source_id, title, slug, summary, image_url, published_at
         FROM news_articles
         WHERE status = 'published' AND source_id = $1 AND id <> $2
         ORDER BY published_at DESC LIMIT 3",
    )
    .bind(source_id)
    .bind(article_id)
    .fetch_all(pool)
    .await?;
    let names = source_names(pool).await?;
    let related = related_rows
        .into_iter()
        .map(|row| summary_from_row(row, &names))
        .collect();

    Ok(Some(ArticleDetail {
        id: article_id,
        title: row.get("title"),
        slug: row.get("slug"),
        url: row.get("url"),
        summary: row.get("summary"),
        content: row.get("content"),
        image_url: row.get("image_url"),
        author: row.get("author"),
        source_name: source.get("name"),
        source_slug: source.get("slug"),
        source_url: source_url.unwrap_or(feed_url),
        published_at: format_timestamp(row.get("published_at")),
        related,
    }))
}

fn summary_from_row(row: crate::sqlx::postgres::PgRow, names: &HashMap<i64, (String, String)>) -> ArticleSummary {
    let source_id: i64 = row.get("source_id");
    let (source_name, source_slug) = names
        .get(&source_id)
        .cloned()
        .unwrap_or_else(|| ("Fonte removida".to_string(), String::new()));
    ArticleSummary {
        id: row.get("id"),
        title: row.get("title"),
        slug: row.get("slug"),
        summary: row.get("summary"),
        image_url: row.get("image_url"),
        source_name,
        source_slug,
        published_at: format_timestamp(row.get("published_at")),
    }
}

async fn source_names(pool: &PgPool) -> AppResult<HashMap<i64, (String, String)>> {
    Ok(crate::sqlx::query("SELECT id, name, slug FROM news_sources")
        .fetch_all(pool)
        .await?
        .into_iter()
        .map(|row| (row.get("id"), (row.get("name"), row.get("slug"))))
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

fn parse_start(value: &str) -> Option<NaiveDateTime> {
    let value = value.trim();
    if value.is_empty() {
        return None;
    }
    NaiveDate::parse_from_str(value, "%Y-%m-%d")
        .ok()
        .and_then(|date| date.and_hms_opt(0, 0, 0))
}

fn parse_end(value: &str) -> Option<NaiveDateTime> {
    let value = value.trim();
    if value.is_empty() {
        return None;
    }
    NaiveDate::parse_from_str(value, "%Y-%m-%d")
        .ok()
        .and_then(|date| date.and_hms_opt(23, 59, 59))
}
