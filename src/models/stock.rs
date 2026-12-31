use laravel::model::{HasMany, model};
use laravel::time::Timestamp;
use laravel::time::civil::Date;

use crate::models::Pick;

/// A picked ticker and its year so far, measured against its Dec 31 closing price.
#[model]
pub struct Stock {
    pub id: u64,
    pub ticker: String,
    pub name: String,
    pub industry: String,
    pub start_price: f64,
    pub latest_price: f64,
    #[default]
    pub latest_gain: f64,
    #[default]
    pub peak_gain: f64,
    #[default]
    pub lowest_close_gain: f64,
    pub priced_on: Option<Date>,
    /// The first day any trade reached twice the start price, which an admin must confirm.
    pub doubled_on: Option<Date>,
    #[default]
    pub double_confirmed: bool,
    #[default]
    pub reverse_split: bool,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[has_many]
    pub picks: HasMany<Pick>,
    #[has_many]
    pub days: HasMany<StockDay>,
}

/// One trading day of a stock: its highest trade including extended hours and its official close,
/// with the start price as split-adjusted on that day.
#[model]
pub struct StockDay {
    pub id: u64,
    pub stock_id: u64,
    pub traded_on: Date,
    pub start_price: f64,
    pub high: f64,
    pub close: f64,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

impl StockDay {
    pub fn high_gain(&self) -> f64 {
        self.high / self.start_price - 1.0
    }

    pub fn close_gain(&self) -> f64 {
        self.close / self.start_price - 1.0
    }
}
