use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("chat_messages", |table| {
            table.jsonb("citations").nullable();
        })
        .await
}
