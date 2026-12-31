use laravel::model::{BelongsTo, model};
use laravel::prelude::*;
use laravel::time::Timestamp;
use laravel::time::civil::Date;
use serde::{Deserialize, Serialize};

use crate::models::{ConfidenceLevel, Stock, User};

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum Character {
    Male,
    Female,
    Nonbinary,
    Hooded,
}

#[model]
pub struct Pick {
    pub id: u64,
    pub user_id: u64,
    pub stock_id: u64,
    pub confidence_level_id: u64,
    pub character: Character,
    /// The New York date the pick was entered. Only trading days after it count.
    pub entered_on: Date,
    /// The best gain since the start price on any counted day, or `None` before the first one.
    pub peak_gain: Option<f64>,
    #[default]
    pub lowest_close_gain: f64,
    pub doubled_on: Option<Date>,
    pub shamed_on: Option<Date>,
    /// The day the stock closed too far below the pick's high, which ends the pick.
    pub died_on: Option<Date>,
    pub announced_glory: Option<i32>,
    pub announced_shame: Option<i32>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub user: BelongsTo<User>,
    #[belongs_to]
    pub stock: BelongsTo<Stock>,
    #[belongs_to]
    pub confidence_level: BelongsTo<ConfidenceLevel>,
}

impl Pick {
    /// The New York date a pick entered now is entered on.
    pub fn entry_date() -> laravel::Result<Date> {
        Ok(laravel::now().in_tz("America/New_York")?.date())
    }
}
