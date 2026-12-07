mod cards_sync;
mod inspire;
mod pokemon_sync;

use laravel::schedule::{self, Schedule};

use crate::jobs::{SyncCards, SyncPokemon};
use crate::services::tcgdex::Domain;

#[schedule::tasks]
fn schedule(schedule: &mut Schedule) {
    schedule.command("inspire").hourly();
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
