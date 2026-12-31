use std::collections::HashMap;

use laravel::http::client::{self, Backoff, Error};
use laravel::prelude::*;
use laravel::time::civil::Date;
use serde::Deserialize;

use crate::config::services::Alpaca;

/// Each symbol's minute bars from 4:00 to 20:00 New York time, premarket and after hours included.
///
/// Daily bars leave extended-hours trades out of their high, so the day's high comes from these.
pub async fn session_bars(symbols: &[String], date: Date) -> laravel::Result<HashMap<String, Vec<Bar>>> {
    let start = date.at(4, 0, 0, 0).in_tz("America/New_York")?.timestamp().to_string();
    let end = date
        .at(19, 59, 59, 0)
        .in_tz("America/New_York")?
        .timestamp()
        .to_string();

    bars(symbols, "1Min", &start, &end, "raw").await
}

/// Every trade in one symbol between two RFC 3339 times, from all US exchanges.
pub async fn trades(symbol: &str, start: &str, end: &str) -> laravel::Result<Vec<Trade>> {
    let mut all = Vec::new();
    let mut page_token: Option<String> = None;

    loop {
        let mut query = vec![
            ("symbols", symbol),
            ("start", start),
            ("end", end),
            ("feed", "sip"),
            ("limit", "10000"),
        ];
        if let Some(token) = page_token.as_deref() {
            query.push(("page_token", token));
        }

        let page: TradesPage = get("/v2/stocks/trades", query).await?;

        all.extend(page.trades.into_values().flatten());

        match page.next_page_token {
            Some(token) if !token.is_empty() => page_token = Some(token),
            _ => return Ok(all),
        }
    }
}

/// Each symbol's official closing price on a date, adjusted for splits since then when `split_adjusted`.
pub async fn closes(symbols: &[String], date: Date, split_adjusted: bool) -> laravel::Result<HashMap<String, f64>> {
    let day = date.to_string();
    let adjustment = if split_adjusted { "split" } else { "raw" };

    let bars = bars(symbols, "1Day", &day, &day, adjustment).await?;

    Ok(bars
        .into_iter()
        .filter_map(|(symbol, bars)| Some((symbol, bars.last()?.c)))
        .collect())
}

/// One bar of trading. Alpaca leaves trades that may not set a high, such as late reports, out of `h` and `l`.
#[derive(Debug, Clone, Deserialize)]
pub struct Bar {
    /// When the bar starts, such as `2027-01-05T14:31:00Z`.
    #[serde(default)]
    pub t: String,
    pub h: f64,
    #[serde(default)]
    pub l: f64,
    pub c: f64,
    /// Shares traded.
    #[serde(default)]
    pub v: f64,
    /// The volume-weighted average price.
    #[serde(default)]
    pub vw: f64,
}

impl Bar {
    /// The dollars that changed hands during the bar.
    pub fn dollars(&self) -> f64 {
        self.v
            * if self.vw > 0.0 {
                self.vw
            } else {
                (self.h + self.l.max(0.0)) / 2.0
            }
    }
}

/// One trade: when, at what price and how many shares.
#[derive(Debug, Clone, Deserialize)]
pub struct Trade {
    pub t: String,
    pub p: f64,
    pub s: f64,
}

#[derive(Debug, Deserialize)]
struct TradesPage {
    #[serde(default)]
    trades: HashMap<String, Vec<Trade>>,
    next_page_token: Option<String>,
}

#[derive(Debug, Deserialize)]
struct BarsPage {
    #[serde(default)]
    bars: HashMap<String, Vec<Bar>>,
    next_page_token: Option<String>,
}

async fn bars(
    symbols: &[String],
    timeframe: &str,
    start: &str,
    end: &str,
    adjustment: &str,
) -> laravel::Result<HashMap<String, Vec<Bar>>> {
    let mut all: HashMap<String, Vec<Bar>> = HashMap::new();

    for chunk in symbols.chunks(100) {
        let mut chunk: Vec<&str> = chunk.iter().map(String::as_str).collect();
        let mut page_token: Option<String> = None;

        while !chunk.is_empty() {
            let joined = chunk.join(",");
            let mut query = vec![
                ("symbols", joined.as_str()),
                ("timeframe", timeframe),
                ("start", start),
                ("end", end),
                ("adjustment", adjustment),
                ("feed", "sip"),
                ("limit", "10000"),
            ];
            if let Some(token) = page_token.as_deref() {
                query.push(("page_token", token));
            }

            // Alpaca refuses the whole batch over one ticker it doesn't know, such as a delisted one.
            let page: BarsPage = match get("/v2/stocks/bars", query).await {
                Err(Error::Status(response)) if response.status() == 400 => {
                    let body = response.text();
                    let unknown = body.split("invalid symbol: ").nth(1).map(|rest| {
                        rest.trim_end_matches(|c: char| !c.is_ascii_alphanumeric() && c != '.')
                            .to_owned()
                    });
                    match unknown {
                        Some(symbol) if chunk.contains(&symbol.as_str()) => {
                            tracing::warn!(symbol, "Alpaca doesn't know this ticker; skipping it");
                            chunk.retain(|candidate| *candidate != symbol);
                            page_token = None;
                            continue;
                        }
                        _ => return Err(Error::Status(response).into()),
                    }
                }
                result => result?,
            };

            for (symbol, bars) in page.bars {
                all.entry(symbol).or_default().extend(bars);
            }

            match page.next_page_token {
                Some(token) if !token.is_empty() => page_token = Some(token),
                _ => break,
            }
        }
    }

    Ok(all)
}

/// Asks Alpaca's market data for one page, retrying rate limits and server errors.
async fn get<T: serde::de::DeserializeOwned>(path: &str, query: Vec<(&str, &str)>) -> Result<T, Error> {
    let config = laravel::config();
    let alpaca = config.section::<Alpaca>();

    client::get("{+base}{+path}")
        .url_parameters([("base", alpaca.data_url.as_str()), ("path", path)])
        .query(query)
        .headers([
            ("apca-api-key-id", alpaca.key_id.as_str()),
            ("apca-api-secret-key", alpaca.secret_key.as_str()),
        ])
        .retry(5, Backoff::exponential(2.seconds()))
        .retry_when(|error, _attempt| match error {
            Error::Status(response) => response.status() == 429 || response.status().is_server_error(),
            _ => matches!(error, Error::Connection(_)),
        })
        .ensure_successful()
        .await?
        .json()
}
