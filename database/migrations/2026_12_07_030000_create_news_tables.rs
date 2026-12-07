use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("news_sources", |table| {
            table.id();
            table.string("name");
            table.string("slug").unique();
            table.text("feed_url");
            table.text("site_url").nullable();
            table.string("language").length(16).default("pt-BR");
            table.boolean("active").default(true);
            table.timestamp("last_fetched_at").nullable();
            table.timestamps();
        })
        .await?;

    tx.schema()
        .create("news_articles", |table| {
            table.id();
            table.foreign_id("source_id").references("news_sources").cascade_on_delete();
            table.string("title");
            table.string("slug").unique();
            table.text("url").unique();
            table.text("summary").nullable();
            table.long_text("content").nullable();
            table.text("image_url").nullable();
            table.string("author").nullable();
            table.timestamp("published_at");
            table.string("status").length(16).default("draft");
            table.string("content_hash").length(32);
            table.big_integer("reviewed_by").nullable().references("users").null_on_delete();
            table.timestamp("reviewed_at").nullable();
            table.text("review_note").nullable();
            table.timestamps();

            table.index(["status", "published_at"]);
            table.index(["source_id", "published_at"]);
        })
        .await?;

    tx.schema()
        .create("news_reviews", |table| {
            table.id();
            table.foreign_id("article_id").references("news_articles").cascade_on_delete();
            table.foreign_id("reviewer_id").references("users").cascade_on_delete();
            table.string("decision").length(16);
            table.text("note").nullable();
            table.timestamp("created_at");
        })
        .await?;

    tx.schema()
        .create("news_ingestion_runs", |table| {
            table.id();
            table.foreign_id("source_id").references("news_sources").cascade_on_delete();
            table.string("status").length(16);
            table.timestamp("started_at");
            table.timestamp("finished_at").nullable();
            table.integer("items_found").default(0);
            table.integer("created_count").default(0);
            table.integer("skipped_count").default(0);
            table.integer("failed_count").default(0);
            table.text("error").nullable();
        })
        .await
}
