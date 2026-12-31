use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("stocks", |table| {
            table.drop_column("shamed_on");
            table.drop_column("announced_glory");
            table.drop_column("announced_shame");
        })
        .await
}
