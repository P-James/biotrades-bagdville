use laravel::console::{Console, command};
use laravel::time::civil::Date;

use crate::actions::aura;

/// Record a trading day's highs and closes for every picked stock and update their aura.
#[command("aura:update")]
pub async fn update(
    /// The trading day to record, such as 2027-03-04. Defaults to today in New York.
    #[arg(long)]
    date: Option<Date>,
    console: &mut Console,
) -> laravel::Result<()> {
    let date = match date {
        Some(date) => date,
        None => laravel::now().in_tz("America/New_York")?.date(),
    };

    let recorded = aura::record_day(date).await?;

    if recorded == 0 {
        console.info(format!("No trading recorded for {date}."));
    } else {
        console.success(format!("Recorded {date} for {recorded} stocks."));
    }

    Ok(())
}
