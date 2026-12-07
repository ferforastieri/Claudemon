use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("competitive_snapshots", |table| {
            table.id();
            table.string("generation").length(16);
            table.string("format").length(32);
            table.string("month").length(7);
            table.string("rating").length(16);
            table.double("cutoff");
            table.big_integer("battles");
            table.text("source_url");
            table.string("checksum").length(64);
            table.timestamp("fetched_at");
            table.timestamps();

            table.unique(["format", "month", "rating"]);
            table.index(["generation", "format", "month"]);
        })
        .await?;

    tx.schema()
        .create("competitive_usage", |table| {
            table.id();
            table.foreign_id("snapshot_id").references("competitive_snapshots").cascade_on_delete();
            table.string("pokemon_name");
            table.integer("rank");
            table.double("usage");
            table.big_integer("raw_count");

            table.unique(["snapshot_id", "pokemon_name"]);
            table.index(["snapshot_id", "rank"]);
        })
        .await?;

    tx.schema()
        .create("competitive_entries", |table| {
            table.id();
            table.foreign_id("usage_id").references("competitive_usage").cascade_on_delete();
            table.string("kind").length(16);
            table.string("name");
            table.double("percent");
            table.integer("sort_order");

            table.unique(["usage_id", "kind", "name"]);
            table.index(["usage_id", "kind", "sort_order"]);
        })
        .await
}
