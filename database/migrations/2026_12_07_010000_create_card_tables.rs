use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("card_sets", |table| {
            table.string("id").primary();
            table.string("domain").length(16);
            table.string("name");
            table.string("series_id").nullable();
            table.string("release_date").length(10).nullable();
            table.string("logo").nullable();
            table.integer("card_count_official").nullable();
            table.integer("card_count_total").nullable();
            table.string("source").length(32);
            table.timestamp("source_updated_at");
            table.string("content_hash").length(32);
            table.timestamps();

            table.index(["domain", "release_date"]);
        })
        .await?;

    tx.schema()
        .create("cards", |table| {
            table.string("id").primary();
            table.string("set_id").references("card_sets").cascade_on_delete();
            table.string("set_name");
            table.string("set_release_date").length(10).nullable();
            table.string("domain").length(16);
            table.string("local_id").nullable();
            table.integer("number").nullable();
            table.string("name");
            table.string("image").nullable();
            table.string("rarity").nullable();
            table.string("category").nullable();
            table.integer("hp").nullable();
            table.jsonb("types");
            table.string("source").length(32);
            table.timestamp("source_updated_at");
            table.string("content_hash").length(32);
            table.timestamps();

            table.index(["domain", "name"]);
            table.index(["set_id", "number"]);
        })
        .await?;

    tx.schema()
        .create("card_variants", |table| {
            table.id();
            table.string("card_id").references("cards").cascade_on_delete();
            table.string("variant_key").length(64);
            table.string("source_variant_id").nullable();
            table.string("kind").length(32).nullable();
            table.string("subtype").nullable();
            table.string("size").length(32).nullable();
            table.string("stamp").nullable();
            table.boolean("active").default(true);

            table.unique(["card_id", "variant_key"]);
        })
        .await?;

    tx.schema()
        .create("card_prices", |table| {
            table.id();
            table.string("card_id").references("cards").cascade_on_delete();
            table.foreign_id("variant_id").references("card_variants").cascade_on_delete();
            table.string("source").length(16);
            table.string("currency").length(3);
            table.double("amount");
            table.string("observed_on").length(10);
            table.string("source_updated").nullable();

            table.unique(["variant_id", "source", "currency", "observed_on"]);
            table.index(["card_id", "currency"]);
        })
        .await?;

    tx.schema()
        .create("card_sync_runs", |table| {
            table.id();
            table.string("domain").length(16);
            table.string("status").length(16);
            table.timestamp("started_at");
            table.timestamp("finished_at").nullable();
            table.integer("sets_created").default(0);
            table.integer("sets_updated").default(0);
            table.integer("cards_created").default(0);
            table.integer("cards_updated").default(0);
            table.integer("cards_skipped").default(0);
            table.integer("snapshots_created").default(0);
            table.integer("failed_count").default(0);
            table.text("error").nullable();
        })
        .await
}
