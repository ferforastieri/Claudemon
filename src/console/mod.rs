mod admin;
mod cards_sync;
mod competitive;
mod inspire;
mod news;
mod pokemon_sync;
mod rag;

use laravel::schedule::{self, Schedule};

use crate::jobs::{IndexDocuments, SyncCards, SyncPokemon};
use crate::services::tcgdex::Domain;

#[schedule::tasks]
fn schedule(schedule: &mut Schedule) {
    schedule.command("inspire").hourly();
    schedule.command("news:sync").hourly();
    schedule.job(IndexDocuments).daily_at("05:00");
    schedule.job(SyncPokemon).daily();
    schedule
        .job(SyncCards {
            domain: Domain::Tcg.as_str().to_string(),
        })
        .daily_at("04:00");
    schedule
        .job(SyncCards {
            domain: Domain::Pocket.as_str().to_string(),
        })
        .daily_at("04:30");
}
