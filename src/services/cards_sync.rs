use std::hash::{DefaultHasher, Hash, Hasher};

use crate::sqlx::types::Json;
use crate::sqlx::{PgPool, Row};
use chrono::Utc;

use crate::db::now_db;
use crate::error::AppResult;
use crate::services::tcgdex::{self, CardDetail, Domain, SetDetail};

const SOURCE: &str = "tcgdex";

#[derive(Debug, Default)]
pub struct SyncSummary {
    pub sets_created: u32,
    pub sets_updated: u32,
    pub cards_created: u32,
    pub cards_updated: u32,
    pub cards_skipped: u32,
    pub snapshots_created: u32,
    pub failed: u32,
}

impl SyncSummary {
    fn status(&self) -> &'static str {
        if self.failed > 0 { "partial" } else { "succeeded" }
    }
}

enum SetOutcome {
    Created,
    Updated,
    Skipped,
}

struct CardOutcome {
    created: bool,
    updated: bool,
    skipped: bool,
    snapshots: u32,
}

pub async fn run(pool: &PgPool, domain: Domain) -> AppResult<SyncSummary> {
    let run_id: i64 = crate::sqlx::query_scalar(
        "INSERT INTO card_sync_runs (domain, status, started_at, sets_created, sets_updated, cards_created,
         cards_updated, cards_skipped, snapshots_created, failed_count)
         VALUES ($1, 'running', $2, 0, 0, 0, 0, 0, 0, 0) RETURNING id",
    )
    .bind(domain.as_str())
    .bind(now_db())
    .fetch_one(pool)
    .await?;
    match sync_domain(pool, domain).await {
        Ok(summary) => {
            crate::sqlx::query(
                "UPDATE card_sync_runs SET status = $1, finished_at = $2, sets_created = $3,
                 sets_updated = $4, cards_created = $5, cards_updated = $6, cards_skipped = $7,
                 snapshots_created = $8, failed_count = $9 WHERE id = $10",
            )
            .bind(summary.status())
            .bind(now_db())
            .bind(summary.sets_created as i32)
            .bind(summary.sets_updated as i32)
            .bind(summary.cards_created as i32)
            .bind(summary.cards_updated as i32)
            .bind(summary.cards_skipped as i32)
            .bind(summary.snapshots_created as i32)
            .bind(summary.failed as i32)
            .bind(run_id)
            .execute(pool)
            .await?;
            Ok(summary)
        }
        Err(error) => {
            crate::sqlx::query(
                "UPDATE card_sync_runs SET status = 'failed', finished_at = $1, error = $2 WHERE id = $3",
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

async fn sync_domain(pool: &PgPool, domain: Domain) -> AppResult<SyncSummary> {
    let sets = tcgdex::sets(domain).await?;
    let mut summary = SyncSummary::default();
    for set in sets {
        let set_detail = match tcgdex::set_detail(&set.id).await {
            Ok(detail) => detail,
            Err(error) => {
                summary.failed += 1;
                tracing::warn!(set = %set.id, error = %error.message, "failed to fetch card set");
                continue;
            }
        };
        match persist_set(pool, domain, &set_detail).await {
            Ok(SetOutcome::Created) => summary.sets_created += 1,
            Ok(SetOutcome::Updated) => summary.sets_updated += 1,
            Ok(SetOutcome::Skipped) => {}
            Err(error) => {
                summary.failed += 1;
                tracing::warn!(set = %set.id, error = %error.message, "failed to persist card set");
                continue;
            }
        }
        for stub in set_detail.cards {
            match tcgdex::card_detail(&stub.id).await {
                Ok(Some(mut card)) => {
                    card.set_id = set_detail.id.clone();
                    card.set_name = set_detail.name.clone();
                    match persist_card(pool, domain, &card, &set_detail.release_date).await {
                        Ok(outcome) => {
                            if outcome.created {
                                summary.cards_created += 1;
                            }
                            if outcome.updated {
                                summary.cards_updated += 1;
                            }
                            if outcome.skipped {
                                summary.cards_skipped += 1;
                            }
                            summary.snapshots_created += outcome.snapshots;
                        }
                        Err(error) => {
                            summary.failed += 1;
                            tracing::warn!(card = %stub.id, error = %error.message, "failed to persist card");
                        }
                    }
                }
                Ok(None) => {
                    summary.failed += 1;
                    tracing::warn!(card = %stub.id, "card missing from the source");
                }
                Err(error) => {
                    summary.failed += 1;
                    tracing::warn!(card = %stub.id, error = %error.message, "failed to fetch card");
                }
            }
        }
    }
    Ok(summary)
}

async fn persist_set(pool: &PgPool, domain: Domain, set: &SetDetail) -> AppResult<SetOutcome> {
    let hash = set_hash(domain, set);
    let existing = crate::sqlx::query("SELECT content_hash FROM card_sets WHERE id = $1")
        .bind(&set.id)
        .fetch_optional(pool)
        .await?;
    let now = now_db();
    match existing {
        Some(row) => {
            let existing_hash: String = row.get("content_hash");
            if existing_hash == hash {
                return Ok(SetOutcome::Skipped);
            }
            crate::sqlx::query(
                "UPDATE card_sets SET domain = $1, name = $2, series_id = $3, release_date = $4, logo = $5,
                 abbreviation = $6, card_count_official = $7, card_count_total = $8, source = $9,
                 source_updated_at = $10, content_hash = $11, updated_at = $10 WHERE id = $12",
            )
            .bind(domain.as_str())
            .bind(&set.name)
            .bind(&set.series_id)
            .bind(&set.release_date)
            .bind(&set.logo)
            .bind(&set.abbreviation)
            .bind(set.card_count_official.map(|value| value as i32))
            .bind(set.card_count_total.map(|value| value as i32))
            .bind(SOURCE)
            .bind(now)
            .bind(&hash)
            .bind(&set.id)
            .execute(pool)
            .await?;
            Ok(SetOutcome::Updated)
        }
        None => {
            crate::sqlx::query(
                "INSERT INTO card_sets (id, domain, name, series_id, release_date, logo, abbreviation,
                 card_count_official, card_count_total, source, source_updated_at, content_hash, created_at, updated_at)
                 VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $11, $11)",
            )
            .bind(&set.id)
            .bind(domain.as_str())
            .bind(&set.name)
            .bind(&set.series_id)
            .bind(&set.release_date)
            .bind(&set.logo)
            .bind(&set.abbreviation)
            .bind(set.card_count_official.map(|value| value as i32))
            .bind(set.card_count_total.map(|value| value as i32))
            .bind(SOURCE)
            .bind(now)
            .bind(&hash)
            .execute(pool)
            .await?;
            Ok(SetOutcome::Created)
        }
    }
}

async fn persist_card(
    pool: &PgPool,
    domain: Domain,
    card: &CardDetail,
    set_release_date: &Option<String>,
) -> AppResult<CardOutcome> {
    let hash = card_hash(card, set_release_date);
    let existing = crate::sqlx::query("SELECT content_hash FROM cards WHERE id = $1")
        .bind(&card.id)
        .fetch_optional(pool)
        .await?;
    let now = now_db();
    let mut tx = pool.begin().await?;
    let mut created = false;
    let mut updated = false;
    let mut skipped = false;
    let number = card.local_id.as_deref().and_then(|id| id.parse::<i32>().ok());
    let types = Json(&card.types);
    match existing {
        Some(row) => {
            let existing_hash: String = row.get("content_hash");
            if existing_hash == hash {
                skipped = true;
            } else {
                crate::sqlx::query(
                    "UPDATE cards SET set_id = $1, set_name = $2, set_release_date = $3, domain = $4,
                     local_id = $5, number = $6, name = $7, image = $8, rarity = $9, category = $10,
                     hp = $11, types = $12, source = $13, source_updated_at = $14, content_hash = $15,
                     updated_at = $14 WHERE id = $16",
                )
                .bind(&card.set_id)
                .bind(&card.set_name)
                .bind(set_release_date)
                .bind(domain.as_str())
                .bind(&card.local_id)
                .bind(number)
                .bind(&card.name)
                .bind(&card.image)
                .bind(&card.rarity)
                .bind(&card.category)
                .bind(card.hp.map(|hp| hp as i32))
                .bind(types)
                .bind(SOURCE)
                .bind(now)
                .bind(&hash)
                .bind(&card.id)
                .execute(&mut *tx)
                .await?;
                updated = true;
            }
        }
        None => {
            crate::sqlx::query(
                "INSERT INTO cards (id, set_id, set_name, set_release_date, domain, local_id, number, name,
                 image, rarity, category, hp, types, source, source_updated_at, content_hash, created_at, updated_at)
                 VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13, $14, $15, $16, $15, $15)",
            )
            .bind(&card.id)
            .bind(&card.set_id)
            .bind(&card.set_name)
            .bind(set_release_date)
            .bind(domain.as_str())
            .bind(&card.local_id)
            .bind(number)
            .bind(&card.name)
            .bind(&card.image)
            .bind(&card.rarity)
            .bind(&card.category)
            .bind(card.hp.map(|hp| hp as i32))
            .bind(types)
            .bind(SOURCE)
            .bind(now)
            .bind(&hash)
            .execute(&mut *tx)
            .await?;
            created = true;
        }
    }

    crate::sqlx::query("UPDATE card_variants SET active = false WHERE card_id = $1")
        .bind(&card.id)
        .execute(&mut *tx)
        .await?;
    let mut snapshots = 0;
    for variant in &card.variants {
        let existing_id: Option<i64> =
            crate::sqlx::query_scalar("SELECT id FROM card_variants WHERE card_id = $1 AND variant_key = $2 LIMIT 1")
                .bind(&card.id)
                .bind(&variant.key)
                .fetch_optional(&mut *tx)
                .await?;
        let variant_id = match existing_id {
            Some(id) => {
                crate::sqlx::query(
                    "UPDATE card_variants SET source_variant_id = $1, kind = $2, subtype = $3, size = $4,
                     stamp = $5, active = true WHERE id = $6",
                )
                .bind(&variant.source_id)
                .bind(&variant.kind)
                .bind(&variant.subtype)
                .bind(&variant.size)
                .bind(&variant.stamp)
                .bind(id)
                .execute(&mut *tx)
                .await?;
                id
            }
            None => crate::sqlx::query_scalar(
                "INSERT INTO card_variants (card_id, variant_key, source_variant_id, kind, subtype, size, stamp, active)
                 VALUES ($1, $2, $3, $4, $5, $6, $7, true) RETURNING id",
            )
            .bind(&card.id)
            .bind(&variant.key)
            .bind(&variant.source_id)
            .bind(&variant.kind)
            .bind(&variant.subtype)
            .bind(&variant.size)
            .bind(&variant.stamp)
            .fetch_one(&mut *tx)
            .await?,
        };
        for quote in &variant.prices {
            let observed_on = observed_on(quote.updated.as_deref());
            let existing_price = crate::sqlx::query(
                "SELECT id, amount, source_updated FROM card_prices
                 WHERE variant_id = $1 AND source = $2 AND currency = $3 AND observed_on = $4 LIMIT 1",
            )
            .bind(variant_id)
            .bind(quote.source)
            .bind(quote.currency)
            .bind(&observed_on)
            .fetch_optional(&mut *tx)
            .await?;
            match existing_price {
                Some(row) => {
                    let amount: f64 = row.get("amount");
                    let source_updated: Option<String> = row.get("source_updated");
                    if amount != quote.amount || source_updated != quote.updated {
                        let id: i64 = row.get("id");
                        crate::sqlx::query("UPDATE card_prices SET amount = $1, source_updated = $2 WHERE id = $3")
                            .bind(quote.amount)
                            .bind(&quote.updated)
                            .bind(id)
                            .execute(&mut *tx)
                            .await?;
                    }
                }
                None => {
                    crate::sqlx::query(
                        "INSERT INTO card_prices (card_id, variant_id, source, currency, amount, observed_on, source_updated)
                         VALUES ($1, $2, $3, $4, $5, $6, $7)",
                    )
                    .bind(&card.id)
                    .bind(variant_id)
                    .bind(quote.source)
                    .bind(quote.currency)
                    .bind(quote.amount)
                    .bind(&observed_on)
                    .bind(&quote.updated)
                    .execute(&mut *tx)
                    .await?;
                    snapshots += 1;
                }
            }
        }
    }
    tx.commit().await?;
    Ok(CardOutcome {
        created,
        updated,
        skipped,
        snapshots,
    })
}

fn observed_on(updated: Option<&str>) -> String {
    updated
        .filter(|value| value.len() >= 10)
        .map(|value| value.chars().take(10).collect())
        .unwrap_or_else(|| Utc::now().format("%Y-%m-%d").to_string())
}

fn set_hash(domain: Domain, set: &SetDetail) -> String {
    let mut hasher = DefaultHasher::new();
    domain.as_str().hash(&mut hasher);
    set.id.hash(&mut hasher);
    set.name.hash(&mut hasher);
    set.series_id.hash(&mut hasher);
    set.release_date.hash(&mut hasher);
    set.logo.hash(&mut hasher);
    set.abbreviation.hash(&mut hasher);
    set.card_count_official.hash(&mut hasher);
    set.card_count_total.hash(&mut hasher);
    format!("{:016x}", hasher.finish())
}

fn card_hash(card: &CardDetail, set_release_date: &Option<String>) -> String {
    let mut hasher = DefaultHasher::new();
    card.id.hash(&mut hasher);
    card.set_id.hash(&mut hasher);
    card.set_name.hash(&mut hasher);
    set_release_date.hash(&mut hasher);
    card.local_id.hash(&mut hasher);
    card.name.hash(&mut hasher);
    card.image.hash(&mut hasher);
    card.rarity.hash(&mut hasher);
    card.category.hash(&mut hasher);
    card.hp.hash(&mut hasher);
    card.types.hash(&mut hasher);
    for variant in &card.variants {
        variant.key.hash(&mut hasher);
        variant.kind.hash(&mut hasher);
        variant.subtype.hash(&mut hasher);
        variant.size.hash(&mut hasher);
        variant.stamp.hash(&mut hasher);
    }
    format!("{:016x}", hasher.finish())
}
