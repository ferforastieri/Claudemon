use laravel::console::{Console, command};

use crate::services::rag;

/// Indexa notícias publicadas para busca semântica.
#[command("rag:index")]
pub async fn index(console: &mut Console) -> laravel::Result<()> {
    let summary = rag::index_published_news().await?;

    console.success(format!(
        "RAG: {} documentos indexados, {} ignorados, {} chunks, {} falhas.",
        summary.indexed, summary.skipped, summary.chunks, summary.failed
    ));

    Ok(())
}
