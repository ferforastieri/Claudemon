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

const GRADING_SCHEMA: &str = r#"
CREATE TABLE IF NOT EXISTS public.grading_reports (
    id bigint NOT NULL,
    user_id bigint NOT NULL,
    kind character varying(16) NOT NULL,
    certificate_code character varying(32) NOT NULL,
    grade integer NOT NULL,
    summary text NOT NULL,
    payload jsonb NOT NULL,
    integrity_hash character varying(64) NOT NULL,
    created_at timestamp(6) without time zone NOT NULL
);
CREATE SEQUENCE IF NOT EXISTS public.grading_reports_id_seq
    START WITH 1 INCREMENT BY 1 NO MINVALUE NO MAXVALUE CACHE 1;
ALTER SEQUENCE public.grading_reports_id_seq OWNED BY public.grading_reports.id;
ALTER TABLE ONLY public.grading_reports ALTER COLUMN id SET DEFAULT nextval('public.grading_reports_id_seq'::regclass);
DO $$
BEGIN
    IF NOT EXISTS (SELECT 1 FROM pg_constraint WHERE conname = 'grading_reports_pkey') THEN
        ALTER TABLE ONLY public.grading_reports ADD CONSTRAINT grading_reports_pkey PRIMARY KEY (id);
    END IF;
    IF NOT EXISTS (SELECT 1 FROM pg_constraint WHERE conname = 'grading_reports_certificate_code_unique') THEN
        ALTER TABLE ONLY public.grading_reports ADD CONSTRAINT grading_reports_certificate_code_unique UNIQUE (certificate_code);
    END IF;
    IF NOT EXISTS (SELECT 1 FROM pg_constraint WHERE conname = 'grading_reports_user_id_foreign') THEN
        ALTER TABLE ONLY public.grading_reports ADD CONSTRAINT grading_reports_user_id_foreign FOREIGN KEY (user_id) REFERENCES public.users(id) ON DELETE CASCADE;
    END IF;
END $$;
CREATE INDEX IF NOT EXISTS grading_reports_user_id_created_at_index ON public.grading_reports USING btree (user_id, created_at);
"#;

const CATALOG_SCHEMA: &str = r#"
ALTER TABLE public.card_sets ADD COLUMN IF NOT EXISTS abbreviation character varying(32);
"#;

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
    // Additive-only migrations: new grading table and nullable catalog column.
    // Existing tables are never dropped or rewritten destructively.
    crate::sqlx::raw_sql(GRADING_SCHEMA)
        .execute(pool)
        .await
        .context("failed to ensure grading_reports schema")?;
    crate::sqlx::raw_sql(CATALOG_SCHEMA)
        .execute(pool)
        .await
        .context("failed to ensure catalog abbreviation column")?;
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
