use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("teams", |table| {
            table.id();
            table.foreign_id("user_id").references("users").cascade_on_delete();
            table.string("name");
            table.string("format").length(32);
            table.string("public_token").length(64).unique();
            table.timestamps();

            table.index(["user_id", "updated_at"]);
        })
        .await?;

    tx.schema()
        .create("team_pokemon", |table| {
            table.id();
            table.foreign_id("team_id").references("teams").cascade_on_delete();
            table.integer("slot");
            table.string("species");
            table.string("ability");
            table.string("item");
            table.string("nature");
            table.jsonb("moves");
            table.jsonb("evs");
            table.jsonb("ivs");

            table.unique(["team_id", "slot"]);
        })
        .await?;

    tx.schema()
        .create("team_format_bans", |table| {
            table.id();
            table.string("format").length(32);
            table.string("kind").length(16);
            table.string("name");

            table.unique(["format", "kind", "name"]);
        })
        .await
}
