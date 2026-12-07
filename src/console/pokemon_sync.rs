use laravel::console::{Console, command};

use crate::services::pokemon_sync;

/// Synchronize the Pokédex from PokéAPI into the database.
#[command("pokemon:sync")]
pub async fn sync(console: &mut Console) -> laravel::Result<()> {
    let summary = pokemon_sync::run().await?;

    console.success(format!(
        "Pokédex sync: {} created, {} updated, {} skipped, {} failed.",
        summary.created, summary.updated, summary.skipped, summary.failed
    ));

    Ok(())
}
