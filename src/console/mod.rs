mod competitive;
mod inspire;
mod pokemon_sync;

use laravel::schedule::{self, Schedule};

use crate::jobs::SyncPokemon;

#[schedule::tasks]
fn schedule(schedule: &mut Schedule) {
    schedule.command("inspire").hourly();
    schedule.job(SyncPokemon).daily();
}
