use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("stocks", |table| {
            table.id();
            table.string("ticker").unique();
            table.string("name");
            table.string("industry");
            table.double("start_price");
            table.double("latest_price");
            table.double("latest_gain").default(0);
            table.double("peak_gain").default(0);
            table.double("lowest_close_gain").default(0);
            table.date("priced_on").nullable();
            table.date("shamed_on").nullable();
            table.date("doubled_on").nullable();
            table.boolean("double_confirmed").default(false);
            table.boolean("reverse_split").default(false);
            table.integer("announced_glory").nullable();
            table.integer("announced_shame").nullable();
            table.timestamps();
        })
        .await?;

    tx.schema()
        .create("stock_days", |table| {
            table.id();
            table.foreign_id("stock_id").constrained().cascade_on_delete();
            table.date("traded_on");
            table.double("start_price");
            table.double("high");
            table.double("close");
            table.timestamps();

            table.unique(["stock_id", "traded_on"]);
        })
        .await
}
