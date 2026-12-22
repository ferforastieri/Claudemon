use std::hash::{DefaultHasher, Hash, Hasher};
use std::net::IpAddr;

use crate::sqlx::{PgPool, Row};
use feed_rs::parser;
use url::Url;

use crate::db::now_db;
use crate::error::{AppError, AppResult};
use crate::services::http;

#[derive(Debug, Default)]
pub struct IngestSummary {
    pub found: u32,
    pub created: u32,
    pub skipped: u32,
    pub failed: u32,
}

impl IngestSummary {
    fn status(&self) -> &'static str {
        if self.failed > 0 { "partial" } else { "succeeded" }
    }
}

pub async fn run_source(pool: &PgPool, source_id: i64) -> AppResult<IngestSummary> {
    let source = crate::sqlx::query(
        "SELECT id, name, slug, feed_url, site_url, language, active FROM news_sources WHERE id = $1",
    )
    .bind(source_id)
    .fetch_optional(pool)
    .await?
    .ok_or_else(|| AppError::new(404, "Fonte de notícias não encontrada."))?;
    let slug: String = source.get("slug");
    let feed_url: String = source.get("feed_url");
    let run_id: i64 = crate::sqlx::query_scalar(
        "INSERT INTO news_ingestion_runs (source_id, status, started_at, items_found, created_count,
         skipped_count, failed_count) VALUES ($1, 'running', $2, 0, 0, 0, 0) RETURNING id",
    )
    .bind(source_id)
    .bind(now_db())
    .fetch_one(pool)
    .await?;

    match ingest(pool, source_id, &feed_url).await {
        Ok(summary) => {
            let now = now_db();
            crate::sqlx::query(
                "UPDATE news_ingestion_runs SET status = $1, finished_at = $2, items_found = $3,
                 created_count = $4, skipped_count = $5, failed_count = $6 WHERE id = $7",
            )
            .bind(summary.status())
            .bind(now)
            .bind(summary.found as i32)
            .bind(summary.created as i32)
            .bind(summary.skipped as i32)
            .bind(summary.failed as i32)
            .bind(run_id)
            .execute(pool)
            .await?;
            crate::sqlx::query("UPDATE news_sources SET last_fetched_at = $1, updated_at = $1 WHERE id = $2")
                .bind(now)
                .bind(source_id)
                .execute(pool)
                .await?;
            let _ = slug;
            Ok(summary)
        }
        Err(error) => {
            crate::sqlx::query(
                "UPDATE news_ingestion_runs SET status = 'failed', finished_at = $1, error = $2 WHERE id = $3",
            )
            .bind(now_db())
            .bind(&error.message)
            .bind(run_id)
            .execute(pool)
            .await?;
            Err(error)
        }
    }
}

async fn ingest(pool: &PgPool, source_id: i64, feed_url: &str) -> AppResult<IngestSummary> {
    if !is_safe_public_url(feed_url) {
        return Err(AppError::new(422, "A URL do feed não é pública ou não usa HTTP(S)."));
    }
    let body = match http::get_text(feed_url, Some("Claudemon News Bot/1.0")).await {
        Ok(body) => body,
        Err(error) => return Err(error.into()),
    };
    let feed = parser::parse(body.as_bytes())
        .map_err(|error| AppError::new(502, format!("Falha ao interpretar o feed: {error}")))?;
    let mut summary = IngestSummary {
        found: feed.entries.len() as u32,
        ..IngestSummary::default()
    };
    for entry in feed.entries {
        let Some(link) = entry
            .links
            .iter()
            .find(|link| link.rel.as_deref().is_none_or(|rel| rel == "alternate"))
            .or_else(|| entry.links.first())
        else {
            summary.failed += 1;
            continue;
        };
        let Some(url) = canonical_url(&link.href) else {
            summary.failed += 1;
            continue;
        };
        let exists: i64 = crate::sqlx::query_scalar("SELECT count(*) FROM news_articles WHERE url = $1")
            .bind(&url)
            .fetch_one(pool)
            .await?;
        if exists > 0 {
            summary.skipped += 1;
            continue;
        }
        let title = entry
            .title
            .map(|title| title.content.trim().to_string())
            .filter(|title| !title.is_empty());
        let Some(title) = title else {
            summary.skipped += 1;
            continue;
        };
        let mut summary_text = entry.summary;
        if let Some(text) = summary_text.as_mut() {
            text.sanitize();
        }
        let summary_text = summary_text.map(|text| text.content);
        let mut content = entry.content;
        if let Some(content) = content.as_mut() {
            content.sanitize();
        }
        let content_html = content
            .and_then(|content| content.body)
            .or_else(|| summary_text.clone());
        let image_url = entry
            .media
            .iter()
            .flat_map(|media| media.thumbnails.iter())
            .map(|thumbnail| thumbnail.image.uri.clone())
            .find(|uri| !uri.is_empty());
        let author = entry.authors.first().and_then(|author| author.name.clone());
        let timestamp = entry
            .published
            .or(entry.updated)
            .map(|date| date.timestamp().as_second())
            .unwrap_or_else(|| chrono::Utc::now().timestamp());
        let published_at = chrono::DateTime::from_timestamp(timestamp, 0)
            .map(|date| date.naive_utc())
            .unwrap_or_else(now_db);
        let content_hash = content_hash(&url, &title, content_html.as_deref());
        let slug = unique_slug(pool, &title, &content_hash).await?;
        let now = now_db();
        let result = crate::sqlx::query(
            "INSERT INTO news_articles (source_id, title, slug, url, summary, content, image_url, author,
             published_at, status, content_hash, created_at, updated_at)
             VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, 'draft', $10, $11, $11)",
        )
        .bind(source_id)
        .bind(&title)
        .bind(&slug)
        .bind(&url)
        .bind(&summary_text)
        .bind(&content_html)
        .bind(&image_url)
        .bind(&author)
        .bind(published_at)
        .bind(&content_hash)
        .bind(now)
        .execute(pool)
        .await;
        match result {
            Ok(_) => summary.created += 1,
            Err(error) => {
                summary.failed += 1;
                tracing::warn!(source = source_id, error = %error, "failed to store news article");
            }
        }
    }
    Ok(summary)
}

pub fn is_safe_public_url(raw: &str) -> bool {
    let Ok(url) = Url::parse(raw.trim()) else {
        return false;
    };
    if !matches!(url.scheme(), "http" | "https") {
        return false;
    }
    let Some(host) = url.host_str() else {
        return false;
    };
    let host = host.to_ascii_lowercase();
    if host == "localhost" || host.ends_with(".localhost") || host.ends_with(".local") || host.ends_with(".internal") {
        return false;
    }
    if let Ok(ip) = host.parse::<IpAddr>() {
        return public_ip(ip);
    }
    true
}

fn public_ip(ip: IpAddr) -> bool {
    match ip {
        IpAddr::V4(ip) => {
            !(ip.is_private()
                || ip.is_loopback()
                || ip.is_link_local()
                || ip.is_broadcast()
                || ip.is_unspecified()
                || ip.is_multicast())
        }
        IpAddr::V6(ip) => {
            !(ip.is_loopback()
                || ip.is_unspecified()
                || ip.is_multicast()
                || ip.is_unique_local()
                || (ip.segments()[0] & 0xffc0) == 0xfe80)
        }
    }
}

fn canonical_url(raw: &str) -> Option<String> {
    let mut url = Url::parse(raw.trim()).ok()?;
    url.set_fragment(None);
    let mut pairs: Vec<(String, String)> = url
        .query_pairs()
        .filter(|(key, _)| !is_tracking(key))
        .map(|(key, value)| (key.into_owned(), value.into_owned()))
        .collect();
    pairs.sort();
    if pairs.is_empty() {
        url.set_query(None);
    } else {
        url.query_pairs_mut().clear().extend_pairs(pairs);
    }
    if url.path().len() > 1 && url.path().ends_with('/') {
        let path = url.path().trim_end_matches('/').to_string();
        url.set_path(&path);
    }
    Some(url.to_string())
}

fn is_tracking(key: &str) -> bool {
    key.starts_with("utm_")
        || matches!(
            key,
            "fbclid" | "gclid" | "mc_cid" | "mc_eid" | "ref_src" | "ref_url" | "igshid"
        )
}

fn content_hash(url: &str, title: &str, content: Option<&str>) -> String {
    let mut hasher = DefaultHasher::new();
    url.hash(&mut hasher);
    title.hash(&mut hasher);
    content.hash(&mut hasher);
    format!("{:016x}", hasher.finish())
}

pub fn slugify(value: &str) -> String {
    let slug = value
        .chars()
        .map(|character| {
            if character.is_ascii_alphanumeric() {
                character.to_ascii_lowercase()
            } else {
                '-'
            }
        })
        .collect::<String>();
    let slug = slug
        .split('-')
        .filter(|part| !part.is_empty())
        .collect::<Vec<_>>()
        .join("-");
    if slug.is_empty() { "noticia".to_string() } else { slug }
}

async fn unique_slug(pool: &PgPool, title: &str, hash: &str) -> AppResult<String> {
    let base = slugify(title);
    let mut slug = base.clone();
    let exists: i64 = crate::sqlx::query_scalar("SELECT count(*) FROM news_articles WHERE slug = $1")
        .bind(&slug)
        .fetch_one(pool)
        .await?;
    if exists > 0 {
        let suffix: String = hash.chars().take(8).collect();
        slug = format!("{base}-{suffix}");
    }
    let mut attempt = 2;
    loop {
        let exists: i64 = crate::sqlx::query_scalar("SELECT count(*) FROM news_articles WHERE slug = $1")
            .bind(&slug)
            .fetch_one(pool)
            .await?;
        if exists == 0 {
            break;
        }
        slug = format!("{base}-{attempt}");
        attempt += 1;
    }
    Ok(slug)
}
