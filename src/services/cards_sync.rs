use std::hash::{DefaultHasher, Hash, Hasher};

use laravel::db;
use laravel::model::{create, update};
use laravel::stream::{self, StreamExt};

use crate::models::{Card as CardRow, CardPrice, CardSet, CardSyncRun, CardVariant};
use crate::services::tcgdex::{self, CardDetail, Domain, SetDetail};

const SOURCE: &str = "tcgdex";
const BATCH_SIZE: usize = 25;
const CONCURRENCY: usize = 8;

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

pub async fn run(domain: Domain) -> laravel::Result<SyncSummary> {
    let mut run = create!(CardSyncRun {
        domain: domain.as_str(),
        status: "running",
        started_at: laravel::now(),
        finished_at: None,
        sets_created: 0,
        sets_updated: 0,
        cards_created: 0,
        cards_updated: 0,
        cards_skipped: 0,
        snapshots_created: 0,
        failed_count: 0,
        error: None,
    })
    .await?;

    match sync_domain(domain).await {
        Ok(summary) => {
            update!(run {
                status: summary.status(),
                finished_at: Some(laravel::now()),
                sets_created: summary.sets_created as i32,
                sets_updated: summary.sets_updated as i32,
                cards_created: summary.cards_created as i32,
                cards_updated: summary.cards_updated as i32,
                cards_skipped: summary.cards_skipped as i32,
                snapshots_created: summary.snapshots_created as i32,
                failed_count: summary.failed as i32,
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

async fn sync_domain(domain: Domain) -> laravel::Result<SyncSummary> {
    let sets = tcgdex::sets(domain).await?;
    let mut summary = SyncSummary::default();

    for set in sets {
        let set_detail = match tcgdex::set_detail(&set.id).await {
            Ok(detail) => detail,
            Err(error) => {
                summary.failed += 1;
                tracing::warn!(set = %set.id, error = %error, "failed to fetch card set");
                continue;
            }
        };

        match persist_set(domain, &set_detail).await {
            Ok(SetOutcome::Created) => summary.sets_created += 1,
            Ok(SetOutcome::Updated) => summary.sets_updated += 1,
            Ok(SetOutcome::Skipped) => {}
            Err(error) => {
                summary.failed += 1;
                tracing::warn!(set = %set.id, error = %error, "failed to persist card set");
                continue;
            }
        }

        for batch in set_detail.cards.chunks(BATCH_SIZE) {
            let batch = batch.to_vec();
            let fetched = stream::iter(batch)
                .map(|stub| async move {
                    let id = stub.id.clone();
                    let result = tcgdex::card_detail(&id).await;

                    (id, result)
                })
                .buffered(CONCURRENCY)
                .collect::<Vec<_>>()
                .await;

            for (id, result) in fetched {
                match result {
                    Ok(Some(mut card)) => {
                        card.set_id = set_detail.id.clone();
                        card.set_name = set_detail.name.clone();

                        match persist_card(domain, &card, &set_detail.release_date).await {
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
                                tracing::warn!(card = %id, error = %error, "failed to persist card");
                            }
                        }
                    }
                    Ok(None) => {
                        summary.failed += 1;
                        tracing::warn!(card = %id, "card missing from the source");
                    }
                    Err(error) => {
                        summary.failed += 1;
                        tracing::warn!(card = %id, error = %error, "failed to fetch card");
                    }
                }
            }
        }
    }

    Ok(summary)
}

async fn persist_set(domain: Domain, set: &SetDetail) -> laravel::Result<SetOutcome> {
    let hash = set_hash(domain, set);
    let existing = CardSet::query().filter(CardSet::id.eq(&set.id)).first().await?;

    match existing {
        Some(mut row) => {
            if row.content_hash == hash {
                return Ok(SetOutcome::Skipped);
            }

            update!(row {
                domain: domain.as_str(),
                name: set.name.clone(),
                series_id: set.series_id.clone(),
                release_date: set.release_date.clone(),
                logo: set.logo.clone(),
                card_count_official: set.card_count_official.map(|count| count as i32),
                card_count_total: set.card_count_total.map(|count| count as i32),
                source: SOURCE,
                source_updated_at: laravel::now(),
                content_hash: hash,
            })
            .await?;

            Ok(SetOutcome::Updated)
        }
        None => {
            create!(CardSet {
                id: set.id.clone(),
                domain: domain.as_str(),
                name: set.name.clone(),
                series_id: set.series_id.clone(),
                release_date: set.release_date.clone(),
                logo: set.logo.clone(),
                card_count_official: set.card_count_official.map(|count| count as i32),
                card_count_total: set.card_count_total.map(|count| count as i32),
                source: SOURCE,
                source_updated_at: laravel::now(),
                content_hash: hash,
            })
            .await?;

            Ok(SetOutcome::Created)
        }
    }
}

async fn persist_card(
    domain: Domain,
    card: &CardDetail,
    set_release_date: &Option<String>,
) -> laravel::Result<CardOutcome> {
    let hash = card_hash(card, set_release_date);
    let existing = CardRow::query().filter(CardRow::id.eq(&card.id)).first().await?;

    db::transaction(async |_| {
        let mut created = false;
        let mut updated = false;
        let mut skipped = false;

        match existing {
            Some(mut row) => {
                if row.content_hash == hash {
                    skipped = true;
                } else {
                    update!(row {
                        set_id: card.set_id.clone(),
                        set_name: card.set_name.clone(),
                        set_release_date: set_release_date.clone(),
                        domain: domain.as_str(),
                        local_id: card.local_id.clone(),
                        number: card.local_id.as_deref().and_then(|id| id.parse::<i32>().ok()),
                        name: card.name.clone(),
                        image: card.image.clone(),
                        rarity: card.rarity.clone(),
                        category: card.category.clone(),
                        hp: card.hp.map(|hp| hp as i32),
                        types: serde_json::json!(card.types),
                        source: SOURCE,
                        source_updated_at: laravel::now(),
                        content_hash: hash.clone(),
                    })
                    .await?;
                    updated = true;
                }
            }
            None => {
                create!(CardRow {
                    id: card.id.clone(),
                    set_id: card.set_id.clone(),
                    set_name: card.set_name.clone(),
                    set_release_date: set_release_date.clone(),
                    domain: domain.as_str(),
                    local_id: card.local_id.clone(),
                    number: card.local_id.as_deref().and_then(|id| id.parse::<i32>().ok()),
                    name: card.name.clone(),
                    image: card.image.clone(),
                    rarity: card.rarity.clone(),
                    category: card.category.clone(),
                    hp: card.hp.map(|hp| hp as i32),
                    types: serde_json::json!(card.types),
                    source: SOURCE,
                    source_updated_at: laravel::now(),
                    content_hash: hash.clone(),
                })
                .await?;
                created = true;
            }
        }

        update!(CardVariant::query().filter(CardVariant::card_id.eq(&card.id)) {
            active: false,
        })
        .await?;

        let mut snapshots = 0;
        for variant in &card.variants {
            let variant_id = match CardVariant::query()
                .filter(CardVariant::card_id.eq(&card.id))
                .filter(CardVariant::variant_key.eq(&variant.key))
                .first()
                .await?
            {
                Some(mut row) => {
                    update!(row {
                        source_variant_id: variant.source_id.clone(),
                        kind: variant.kind.clone(),
                        subtype: variant.subtype.clone(),
                        size: variant.size.clone(),
                        stamp: variant.stamp.clone(),
                        active: true,
                    })
                    .await?;
                    row.id
                }
                None => {
                    create!(CardVariant {
                        card_id: card.id.clone(),
                        variant_key: variant.key.clone(),
                        source_variant_id: variant.source_id.clone(),
                        kind: variant.kind.clone(),
                        subtype: variant.subtype.clone(),
                        size: variant.size.clone(),
                        stamp: variant.stamp.clone(),
                        active: true,
                    })
                    .await?
                    .id
                }
            };

            for quote in &variant.prices {
                let observed_on = observed_on(quote.updated.as_deref());
                let existing = CardPrice::query()
                    .filter(CardPrice::variant_id.eq(variant_id))
                    .filter(CardPrice::source.eq(quote.source))
                    .filter(CardPrice::currency.eq(quote.currency))
                    .filter(CardPrice::observed_on.eq(&observed_on))
                    .first()
                    .await?;

                match existing {
                    Some(mut row) => {
                        if row.amount != quote.amount || row.source_updated != quote.updated {
                            update!(row {
                                amount: quote.amount,
                                source_updated: quote.updated.clone(),
                            })
                            .await?;
                        }
                    }
                    None => {
                        create!(CardPrice {
                            card_id: card.id.clone(),
                            variant_id,
                            source: quote.source,
                            currency: quote.currency,
                            amount: quote.amount,
                            observed_on,
                            source_updated: quote.updated.clone(),
                        })
                        .await?;
                        snapshots += 1;
                    }
                }
            }
        }

        Ok(CardOutcome {
            created,
            updated,
            skipped,
            snapshots,
        })
    })
    .await
}

fn observed_on(updated: Option<&str>) -> String {
    updated
        .filter(|value| value.len() >= 10)
        .map(|value| value.chars().take(10).collect())
        .unwrap_or_else(|| laravel::now().to_string().chars().take(10).collect())
}

fn set_hash(domain: Domain, set: &SetDetail) -> String {
    let mut hasher = DefaultHasher::new();

    domain.as_str().hash(&mut hasher);
    set.id.hash(&mut hasher);
    set.name.hash(&mut hasher);
    set.series_id.hash(&mut hasher);
    set.release_date.hash(&mut hasher);
    set.logo.hash(&mut hasher);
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
