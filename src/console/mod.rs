mod aura;

use laravel::schedule::{self, Schedule};
use laravel::time::Weekday;

#[schedule::tasks]
fn schedule(schedule: &mut Schedule) {
    // After-hours trading ends at 20:00 in New York, and Alpaca's free data trails by 15 minutes...
    schedule
        .command("aura:update")
        .twice_daily_at(0, 1, 30)
        .when(async || -> laravel::Result<bool> {
            let new_york = laravel::now().in_tz("America/New_York")?;

            Ok(new_york.hour() == 20 && !matches!(new_york.weekday(), Weekday::Saturday | Weekday::Sunday))
        });
}
