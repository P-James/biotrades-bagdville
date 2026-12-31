use laravel::inertia::{self, Page, props};
use laravel::time::civil::Date;
use serde::Serialize;

use crate::models::{AuraTier, ConfidenceLevel, Stock, StockDay};

#[derive(Serialize)]
struct StockRow {
    stock: Stock,
    peak_day: Option<StockDay>,
    lowest_day: Option<StockDay>,
}

pub async fn show() -> laravel::Result<Page> {
    let levels = ConfidenceLevel::query()
        .with_count(ConfidenceLevel::picks)
        .order_by(ConfidenceLevel::percent)
        .get()
        .await?;
    let tiers = AuraTier::ranked().await?.0;
    let stocks = Stock::query()
        .with(Stock::days)
        .order_by(Stock::doubled_on.desc())
        .order_by(Stock::peak_gain.desc())
        .get()
        .await?;

    let rows: Vec<StockRow> = stocks
        .into_iter()
        .map(|stock| {
            let days: &[StockDay] = &stock.days;
            let peak_day = days
                .iter()
                .max_by(|a, b| a.high_gain().total_cmp(&b.high_gain()))
                .cloned();
            let lowest_day = days
                .iter()
                .min_by(|a, b| a.close_gain().total_cmp(&b.close_gain()))
                .cloned();
            StockRow {
                stock: stock.without_relations(),
                peak_day,
                lowest_day,
            }
        })
        .collect();

    let today: Date = laravel::now().in_tz("America/New_York")?.date();

    Ok(inertia::render(
        "Admin",
        props! { confidenceLevels => levels, tiers, stocks => rows, today },
    ))
}
