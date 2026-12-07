use laravel::queue::{Queueable, job};

#[derive(Queueable)]
pub struct IndexDocuments;

#[job(
    name = "rag.index",
    tries = 3,
    backoff = [30.seconds(), 2.minutes()],
    timeout = 10.minutes(),
)]
impl IndexDocuments {
    async fn handle(self) -> laravel::Result<()> {
        crate::services::rag::index_published_news().await?;

        Ok(())
    }
}
