use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("users", |table| {
            table.id();
            table.string("discord_id").unique();
            table.string("username");
            table.string("name");
            table.string("avatar").nullable();
            table.boolean("is_admin").default(false);
            table.string("password").nullable();
            table.remember_token();
            table.timestamps();
        })
        .await
}
