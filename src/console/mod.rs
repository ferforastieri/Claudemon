mod admin;
mod competitive;
mod inspire;
mod news;
mod pokemon_sync;

use laravel::schedule::{self, Schedule};

use crate::jobs::SyncPokemon;

#[schedule::tasks]
fn schedule(schedule: &mut Schedule) {
    schedule.command("inspire").hourly();
    schedule.command("news:sync").hourly();
    schedule.job(SyncPokemon).daily();
}
