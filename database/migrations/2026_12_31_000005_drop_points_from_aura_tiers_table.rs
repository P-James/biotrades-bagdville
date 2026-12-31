use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("aura_tiers", |table| {
            table.drop_column("points");
        })
        .await
}
