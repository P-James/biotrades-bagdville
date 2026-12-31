use laravel::db::{self, Transaction, values};

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("aura_tiers", |table| {
            table.id();
            table.string("kind");
            table.integer("threshold");
            table.string("name");
            table.integer("points");
            table.timestamps();

            table.unique(["kind", "threshold"]);
        })
        .await?;

    let now = laravel::now().timestamp();
    let tiers = [
        ("glory", 40, "Green Candle Glow", 10),
        ("glory", 50, "Halfway to Valhalla", 20),
        ("glory", 60, "Squeeze Whisperer", 35),
        ("glory", 75, "Phase 3 Energy", 50),
        ("glory", 90, "One Catalyst Away", 75),
        ("glory", 100, "Bagdville Legend", 150),
        ("shame", -20, "Paper Cut", -5),
        ("shame", -35, "Bag Holder", -15),
        ("shame", -50, "Diluted", -30),
        ("shame", -75, "CRL'd", -60),
        ("shame", -90, "Delisting Ghost", -100),
    ];

    db::table("aura_tiers")
        .insert(
            tiers
                .map(|(kind, threshold, name, points)| {
                    values! { kind: kind, threshold: threshold, name: name, points: points, created_at: now, updated_at: now }
                })
                .to_vec(),
        )
        .await?;

    Ok(())
}
