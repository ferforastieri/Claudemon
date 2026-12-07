use std::hash::{DefaultHasher, Hash, Hasher};

use feed_rs::parser;
use laravel::http::client::{self, Backoff};
use laravel::model::{create, update};
use laravel::prelude::*;
use std::net::IpAddr;

use url::Url;

use crate::models::{NewsArticle, NewsIngestionRun, NewsSource};

const RETRIES: u32 = 3;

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

pub async fn run_source(source_id: i64) -> laravel::Result<IngestSummary> {
    let mut source = NewsSource::find(source_id)
        .await?
        .ok_or_else(|| laravel::abort_with(404, "Fonte de notícias não encontrada."))?;

    let mut run = create!(NewsIngestionRun {
        source_id: source.id,
        status: "running",
        started_at: laravel::now(),
        finished_at: None,
        items_found: 0,
        created_count: 0,
        skipped_count: 0,
        failed_count: 0,
        error: None,
    })
    .await?;

    match ingest(&source).await {
        Ok(summary) => {
            update!(run {
                status: summary.status(),
                finished_at: Some(laravel::now()),
                items_found: summary.found as i32,
                created_count: summary.created as i32,
                skipped_count: summary.skipped as i32,
                failed_count: summary.failed as i32,
            })
            .await?;

            update!(source {
                last_fetched_at: Some(laravel::now()),
            })
            .await?;

            Ok(summary)
        }
        Err(error) => {
            let message = error.to_string();

            update!(run {
                status: "failed",
                finished_at: Some(laravel::now()),
                error: Some(message),
            })
            .await?;

            Err(error)
        }
    }
}

async fn ingest(source: &NewsSource) -> laravel::Result<IngestSummary> {
    if !is_safe_public_url(&source.feed_url) {
        return Err(laravel::abort_with(
            422,
            "A URL do feed não é pública ou não usa HTTP(S).",
        ));
    }

    let body = client::get(&source.feed_url)
        .header("user-agent", "Claudemon News Bot/1.0")
        .retry(RETRIES, Backoff::exponential(200.milliseconds()))
        .ensure_successful()
        .await?
        .text()
        .into_owned();
    let feed = parser::parse(body.as_bytes())
        .map_err(|error| laravel::abort_with(502, format!("Falha ao interpretar o feed: {error}")))?;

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

        if NewsArticle::query().filter(NewsArticle::url.eq(&url)).exists().await? {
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
        let published_at = entry
            .published
            .or(entry.updated)
            .map(|date| date.timestamp())
            .unwrap_or_else(|| laravel::now().timestamp());
        let content_hash = content_hash(&url, &title, content_html.as_deref());

        let slug = unique_slug(&title, &content_hash).await?;

        match create!(NewsArticle {
            source_id: source.id,
            title,
            slug,
            url,
            summary: summary_text,
            content: content_html,
            image_url,
            author,
            published_at,
            status: "draft",
            content_hash,
            reviewed_by: None,
            reviewed_at: None,
            review_note: None,
        })
        .await
        {
            Ok(_) => summary.created += 1,
            Err(error) => {
                summary.failed += 1;
                tracing::warn!(source = %source.slug, error = %error, "failed to store news article");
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

async fn unique_slug(title: &str, hash: &str) -> laravel::Result<String> {
    let base = slugify(title);
    let mut slug = base.clone();

    if NewsArticle::query()
        .filter(NewsArticle::slug.eq(&slug))
        .exists()
        .await?
    {
        let suffix: String = hash.chars().take(8).collect();
        slug = format!("{base}-{suffix}");
    }

    let mut attempt = 2;
    while NewsArticle::query()
        .filter(NewsArticle::slug.eq(&slug))
        .exists()
        .await?
    {
        slug = format!("{base}-{attempt}");
        attempt += 1;
    }

    Ok(slug)
}
