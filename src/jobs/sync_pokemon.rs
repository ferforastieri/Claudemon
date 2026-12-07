use laravel::queue::{Queueable, job};

#[derive(Queueable)]
pub struct SyncPokemon;

#[job(
    name = "pokemon.sync",
    tries = 3,
    backoff = [30.seconds(), 2.minutes()],
    timeout = 15.minutes(),
)]
impl SyncPokemon {
    async fn handle(self) -> laravel::Result<()> {
        crate::services::pokemon_sync::run().await?;

        Ok(())
    }
}
