mod demo;

use laravel::db::seeder;
use laravel::model::create;

pub use demo::demo;

use crate::models::User;

#[seeder(default, without_events)]
pub async fn database() -> laravel::Result<()> {
    create!(User::factory().admin() { name: "Royal Auditor", username: "royal_auditor" }).await?;

    Ok(())
}
