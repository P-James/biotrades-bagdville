use laravel::db::{self, Transaction, values};

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("confidence_levels", |table| {
            table.id();
            table.integer("percent").unique();
            table.string("title");
            table.timestamps();
        })
        .await?;

    let now = laravel::now().timestamp();
    let levels = [
        (10, "Lottery Ticket"),
        (25, "Phase 1 Hopium"),
        (50, "Coin Flip at the PDUFA"),
        (75, "Smart Money (Allegedly)"),
        (90, "Diamond Hands"),
        (100, "Bagging Guaranteed"),
    ];

    db::table("confidence_levels")
        .insert(
            levels
                .map(|(percent, title)| values! { percent: percent, title: title, created_at: now, updated_at: now })
                .to_vec(),
        )
        .await?;

    Ok(())
}
