use laravel::db::Transaction;

/// Scores, tags and deaths move from stocks to picks, because each pick counts only the trading
/// after it was entered.
pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("picks", |table| {
            table.date("entered_on").nullable();
            table.double("peak_gain").nullable();
            table.double("lowest_close_gain").default(0);
            table.date("doubled_on").nullable();
            table.date("shamed_on").nullable();
            table.date("died_on").nullable();
            table.integer("announced_glory").nullable();
            table.integer("announced_shame").nullable();
        })
        .await?;

    tx.query("UPDATE picks SET entered_on = (created_at AT TIME ZONE 'UTC' AT TIME ZONE 'America/New_York')::date")
        .statement()
        .await?;

    tx.schema()
        .alter("picks", |table| {
            table.date("entered_on").change();
        })
        .await
}
