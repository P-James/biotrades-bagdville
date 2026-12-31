use std::collections::HashMap;

use laravel::cache;
use laravel::http::client;
use laravel::prelude::*;
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::config::services::Sec;

/// SEC industry codes for drug makers, diagnostics, biologics, medical devices and biological research.
const HEALTHCARE_SIC_CODES: [u32; 11] = [2833, 2834, 2835, 2836, 3841, 3842, 3843, 3844, 3845, 3851, 8731];

const LISTED_EXCHANGES: [&str; 4] = ["Nasdaq", "NYSE", "NYSE American", "CBOE"];

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Company {
    pub ticker: String,
    pub name: String,
    pub sic: u32,
    pub industry: String,
    pub exchange: String,
}

impl Company {
    pub fn is_healthcare(&self) -> bool {
        HEALTHCARE_SIC_CODES.contains(&self.sic)
    }

    pub fn is_listed(&self) -> bool {
        LISTED_EXCHANGES.contains(&self.exchange.as_str())
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
struct Listing {
    cik: u64,
    name: String,
    exchange: String,
}

/// Looks a US ticker up in the SEC's company list and filings, or `None` when the SEC doesn't know it.
pub async fn company(ticker: &str) -> laravel::Result<Option<Company>> {
    let listings = listings().await?;
    let Some(listing) = listings.get(ticker) else {
        return Ok(None);
    };

    let cik = format!("{:010}", listing.cik);
    let filings: Value = cache::remember(&format!("sec:submissions:{cik}"), 7.days(), async || {
        sec_get(&format!("https://data.sec.gov/submissions/CIK{cik}.json")).await
    })
    .await?;

    Ok(Some(Company {
        ticker: ticker.to_owned(),
        name: listing.name.clone(),
        sic: filings["sic"]
            .as_str()
            .and_then(|sic| sic.parse().ok())
            .unwrap_or_default(),
        industry: filings["sicDescription"].as_str().unwrap_or_default().to_owned(),
        exchange: listing.exchange.clone(),
    }))
}

async fn listings() -> laravel::Result<HashMap<String, Listing>> {
    cache::remember("sec:listings", 1.day(), async || {
        let file = sec_get("https://www.sec.gov/files/company_tickers_exchange.json").await?;
        let rows = file["data"].as_array().cloned().unwrap_or_default();

        Ok(rows
            .into_iter()
            .filter_map(|row| {
                Some((
                    row[2].as_str()?.to_uppercase(),
                    Listing {
                        cik: row[0].as_u64()?,
                        name: row[1].as_str()?.to_owned(),
                        exchange: row[3].as_str().unwrap_or_default().to_owned(),
                    },
                ))
            })
            .collect::<HashMap<_, _>>())
    })
    .await
}

async fn sec_get(url: &str) -> laravel::Result<Value> {
    let config = laravel::config();
    let agent = &config.section::<Sec>().user_agent;

    Ok(client::get(url)
        .header("user-agent", agent.as_str())
        .ensure_successful()
        .await?
        .json()?)
}
