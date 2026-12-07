use laravel::queue::{Queueable, job};

#[derive(Queueable)]
pub struct IngestNewsSource {
    pub source_id: i64,
}

#[job(
    name = "news.ingest",
    tries = 3,
    backoff = [30.seconds(), 2.minutes()],
    timeout = 5.minutes(),
)]
impl IngestNewsSource {
    async fn handle(self) -> laravel::Result<()> {
        crate::services::news_ingest::run_source(self.source_id).await?;

        Ok(())
    }
}
