use crate::sqlx::PgPool;
use crate::sqlx::postgres::PgPoolOptions;
use anyhow::Context;
use chrono::{NaiveDateTime, SecondsFormat, Utc};
use dioxus::fullstack::Lazy;

pub static DB: Lazy<PgPool> = Lazy::new(|| async {
    let url = std::env::var("DATABASE_URL").unwrap_or_else(|_| "postgres://postgres@127.0.0.1/claudemon".to_string());
    let pool = PgPoolOptions::new()
        .max_connections(10)
        .connect(&url)
        .await
        .with_context(|| format!("failed to connect to PostgreSQL at {url}"))?;
    ensure_schema(&pool).await?;
    anyhow::Ok(pool)
});

pub async fn ensure_schema(pool: &PgPool) -> anyhow::Result<()> {
    let existing: Option<String> = crate::sqlx::query_scalar("SELECT to_regclass('public.users')::text")
        .fetch_one(pool)
        .await
        .context("failed to inspect PostgreSQL schema")?;
    if existing.is_none() {
        crate::sqlx::raw_sql(include_str!("../database/schema.sql"))
            .execute(pool)
            .await
            .context("failed to create PostgreSQL schema")?;
    }
    Ok(())
}

pub fn db() -> PgPool {
    (*DB).clone()
}

pub fn now_db() -> NaiveDateTime {
    Utc::now().naive_utc()
}

pub fn format_timestamp(value: NaiveDateTime) -> String {
    value.and_utc().to_rfc3339_opts(SecondsFormat::Secs, true)
}

pub fn format_optional_timestamp(value: Option<NaiveDateTime>) -> Option<String> {
    value.map(format_timestamp)
}

pub fn random_token() -> String {
    use rand::RngCore;
    let mut bytes = [0_u8; 32];
    rand::thread_rng().fill_bytes(&mut bytes);
    hex::encode(bytes)
}
