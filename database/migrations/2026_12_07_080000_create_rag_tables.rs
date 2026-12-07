use laravel::db::{AnyTransaction, Driver};

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    if tx.driver() == Driver::Postgres {
        tx.schema().ensure_vector_extension().await?;
    }

    tx.schema()
        .create("documents", |table| {
            table.id();
            table.string("kind").length(32);
            table.string("source_id");
            table.string("title");
            table.text("url");
            table.string("language").length(16).default("pt-BR");
            table.boolean("published").default(false);
            table.string("content_hash").length(64);
            table.timestamp("indexed_at").nullable();
            table.timestamps();

            table.unique(["kind", "source_id"]);
            table.index(["published", "kind", "language"]);
        })
        .await?;

    tx.schema()
        .create("document_chunks", |table| {
            table.id();
            table.foreign_id("document_id").references("documents").cascade_on_delete();
            table.integer("chunk_index");
            table.text("content");
            table.vector("embedding", 768).index();
            table.string("checksum").length(64);
            table.timestamp("created_at");

            table.unique(["document_id", "chunk_index"]);
        })
        .await
}
