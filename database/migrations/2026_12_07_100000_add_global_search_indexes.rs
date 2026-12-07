use laravel::db::{AnyTransaction, Driver};

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    if tx.driver() != Driver::Postgres {
        return Ok(());
    }

    tx.query("CREATE EXTENSION IF NOT EXISTS pg_trgm").statement().await?;

    tx.query("CREATE INDEX IF NOT EXISTS pokemon_name_trgm ON pokemon USING gin (name gin_trgm_ops)").statement().await?;
    tx.query("CREATE INDEX IF NOT EXISTS cards_name_trgm ON cards USING gin (name gin_trgm_ops)").statement().await?;
    tx.query("CREATE INDEX IF NOT EXISTS news_articles_title_trgm ON news_articles USING gin (title gin_trgm_ops)").statement().await?;
    tx.query("CREATE INDEX IF NOT EXISTS news_articles_summary_trgm ON news_articles USING gin (summary gin_trgm_ops)").statement().await?;
    tx.query("CREATE INDEX IF NOT EXISTS competitive_usage_name_trgm ON competitive_usage USING gin (pokemon_name gin_trgm_ops)").statement().await?;

    Ok(())
}
