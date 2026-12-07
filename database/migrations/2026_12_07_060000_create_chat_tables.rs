use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("chat_conversations", |table| {
            table.id();
            table.foreign_id("user_id").references("users").cascade_on_delete();
            table.timestamps();

            table.index(["user_id", "updated_at"]);
        })
        .await?;

    tx.schema()
        .create("chat_messages", |table| {
            table.id();
            table.foreign_id("conversation_id").references("chat_conversations").cascade_on_delete();
            table.string("role").length(16);
            table.text("content");
            table.string("model").nullable();
            table.integer("prompt_tokens").nullable();
            table.integer("completion_tokens").nullable();
            table.integer("total_tokens").nullable();
            table.timestamp("created_at");

            table.index(["conversation_id", "created_at"]);
        })
        .await
}
