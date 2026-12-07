use laravel::queue::{Queueable, job};

use crate::services::tcgdex::Domain;

#[derive(Queueable)]
pub struct SyncCards {
    pub domain: String,
}

#[job(
    name = "cards.sync",
    tries = 3,
    backoff = [30.seconds(), 2.minutes()],
    timeout = 6.hours(),
)]
impl SyncCards {
    async fn handle(self) -> laravel::Result<()> {
        crate::services::cards_sync::run(Domain::from_param(&self.domain)).await?;

        Ok(())
    }
}
