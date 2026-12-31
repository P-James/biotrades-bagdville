use laravel::model::create;

use crate::config::game::Game;
use crate::models::Stock;
use crate::services::{alpaca, sec};

/// Why a ticker can't be picked, worded for the player.
#[derive(Debug, PartialEq)]
pub enum Rejection {
    Unknown,
    NotHealthcare(String),
    NotListed,
    NoPrice,
    PricesUnavailable,
}

impl Rejection {
    pub fn message(&self) -> String {
        match self {
            Rejection::Unknown => "The royal scribes have never heard of that ticker.".to_owned(),
            Rejection::NotHealthcare(industry) => format!(
                "Only biotech, pharma and medtech may enter the chamber. The SEC files this one under \"{industry}\"."
            ),
            Rejection::NotListed => "Only stocks listed on a US exchange may enter the chamber.".to_owned(),
            Rejection::NoPrice => "That stock has no Dec 31 closing price to measure it from.".to_owned(),
            Rejection::PricesUnavailable => "The price oracle isn't answering. Try again in a few minutes.".to_owned(),
        }
    }
}

/// The stock for a ticker, adding it to the game on its first pick.
pub async fn find_or_add(ticker: &str) -> laravel::Result<Result<Stock, Rejection>> {
    if let Some(stock) = Stock::first_where(Stock::ticker.eq(ticker)).await? {
        return Ok(Ok(stock));
    }

    let config = laravel::config();
    let game = config.section::<Game>();

    let Some(company) = sec::company(ticker).await? else {
        return Ok(Err(Rejection::Unknown));
    };
    if !company.is_healthcare()
        && !game
            .extra_tickers
            .iter()
            .any(|extra| extra.eq_ignore_ascii_case(ticker))
    {
        return Ok(Err(Rejection::NotHealthcare(company.industry)));
    }
    if !company.is_listed() {
        return Ok(Err(Rejection::NotListed));
    }

    // Picks open before the start date closes, so until then a stock starts from the day before's close
    // and the nightly update swaps in the real one.
    let price_day = if laravel::now().timestamp() < game.start_price_settles_at()? {
        game.start_date().yesterday()?
    } else {
        game.start_date()
    };
    let closes = match alpaca::closes(&[ticker.to_owned()], price_day, false).await {
        Ok(closes) => closes,
        Err(error) => {
            tracing::error!(%error, ticker, "Couldn't fetch a start price");
            return Ok(Err(Rejection::PricesUnavailable));
        }
    };
    let Some(&start_price) = closes.get(ticker) else {
        return Ok(Err(Rejection::NoPrice));
    };

    let stock = create!(Stock {
        ticker: ticker,
        name: &company.name,
        industry: &company.industry,
        start_price: start_price,
        latest_price: start_price,
    })
    .await?;

    Ok(Ok(stock))
}
