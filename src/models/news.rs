use laravel::model::model;
use laravel::time::Timestamp;

#[model]
pub struct NewsSource {
    pub id: i64,
    pub name: String,
    pub slug: String,
    pub feed_url: String,
    pub site_url: Option<String>,
    pub language: String,
    pub active: bool,
    pub last_fetched_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

#[model]
pub struct NewsArticle {
    pub id: i64,
    pub source_id: i64,
    pub title: String,
    pub slug: String,
    pub url: String,
    pub summary: Option<String>,
    pub content: Option<String>,
    pub image_url: Option<String>,
    pub author: Option<String>,
    pub published_at: Timestamp,
    pub status: String,
    pub content_hash: String,
    pub reviewed_by: Option<u64>,
    pub reviewed_at: Option<Timestamp>,
    pub review_note: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

#[model]
pub struct NewsReview {
    pub id: i64,
    pub article_id: i64,
    pub reviewer_id: u64,
    pub decision: String,
    pub note: Option<String>,
    pub created_at: Timestamp,
}

#[model]
pub struct NewsIngestionRun {
    pub id: i64,
    pub source_id: i64,
    pub status: String,
    pub started_at: Timestamp,
    pub finished_at: Option<Timestamp>,
    pub items_found: i32,
    pub created_count: i32,
    pub skipped_count: i32,
    pub failed_count: i32,
    pub error: Option<String>,
}
