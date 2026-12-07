use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("pokemon", |table| {
            table.big_integer("id").primary();
            table.string("name").unique();
            table.string("image");
            table.string("shiny_image").nullable();
            table.double("height_m");
            table.double("weight_kg");
            table.integer("base_experience").nullable();
            table.string("source").length(32);
            table.timestamp("source_updated_at");
            table.string("content_hash").length(32);
            table.timestamps();
        })
        .await?;

    tx.schema()
        .create("pokemon_species", |table| {
            table.id();
            table.foreign_id("pokemon_id").references("pokemon").cascade_on_delete();
            table.string("genus").nullable();
            table.text("flavor_text").nullable();

            table.unique(["pokemon_id"]);
        })
        .await?;

    tx.schema()
        .create("types", |table| {
            table.id();
            table.string("name").unique();
        })
        .await?;

    tx.schema()
        .create("abilities", |table| {
            table.id();
            table.string("name").unique();
        })
        .await?;

    tx.schema()
        .create("stats", |table| {
            table.id();
            table.string("name").unique();
        })
        .await?;

    tx.schema()
        .create("pokemon_types", |table| {
            table.id();
            table.foreign_id("pokemon_id").references("pokemon").cascade_on_delete();
            table.foreign_id("type_id").references("types").cascade_on_delete();
            table.integer("slot");

            table.unique(["pokemon_id", "type_id"]);
        })
        .await?;

    tx.schema()
        .create("pokemon_abilities", |table| {
            table.id();
            table.foreign_id("pokemon_id").references("pokemon").cascade_on_delete();
            table.foreign_id("ability_id").references("abilities").cascade_on_delete();
            table.boolean("is_hidden");
            table.integer("slot");

            table.unique(["pokemon_id", "ability_id"]);
        })
        .await?;

    tx.schema()
        .create("pokemon_stats", |table| {
            table.id();
            table.foreign_id("pokemon_id").references("pokemon").cascade_on_delete();
            table.foreign_id("stat_id").references("stats").cascade_on_delete();
            table.integer("value");
            table.integer("sort_order");

            table.unique(["pokemon_id", "stat_id"]);
        })
        .await?;

    tx.schema()
        .create("pokemon_sync_runs", |table| {
            table.id();
            table.string("source").length(32);
            table.string("status").length(16);
            table.timestamp("started_at");
            table.timestamp("finished_at").nullable();
            table.integer("created_count").default(0);
            table.integer("updated_count").default(0);
            table.integer("skipped_count").default(0);
            table.integer("failed_count").default(0);
            table.text("error").nullable();
        })
        .await
}
