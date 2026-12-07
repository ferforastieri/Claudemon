use laravel::queue::{Queueable, job};

#[derive(Queueable)]
pub struct SyncCompetitive {
    pub month: String,
    pub format: String,
    pub rating: String,
}

#[job(
    name = "competitive.sync",
    tries = 3,
    backoff = [30.seconds(), 2.minutes()],
    timeout = 30.minutes(),
)]
impl SyncCompetitive {
    async fn handle(self) -> laravel::Result<()> {
        crate::services::competitive_sync::run(&self.month, &self.format, &self.rating).await?;

        Ok(())
    }
}
