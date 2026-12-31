use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("picks", |table| {
            table.id();
            table.foreign_id("user_id").constrained().cascade_on_delete();
            table.foreign_id("stock_id").constrained().restrict_on_delete();
            table.foreign_id("confidence_level_id").constrained().restrict_on_delete();
            table.string("character");
            table.timestamps();

            table.unique(["user_id", "stock_id"]);
        })
        .await
}
