use laravel::prelude::*;

use crate::actions::aura;
use crate::http::handlers::admin;
use crate::models::{Stock, StockDay};

/// Removes a day with bad prices, such as a split the data provider hadn't applied yet.
pub async fn destroy(day: StockDay) -> laravel::Result<Redirect> {
    let mut stock = Stock::find_or_fail(day.stock_id).await?;

    day.delete().await?;
    aura::recompute(&mut stock).await?;

    Ok(redirect!(admin::show))
}
