use std::collections::HashMap;

use laravel::model::{create, update};
use laravel::time::civil::Date;
use serde::Serialize;

use crate::actions::crier;
use crate::config::game::Game;
use crate::models::{AuraTier, Pick, Stock, StockDay, Tiers};
use crate::services::alpaca::{self, Bar};

/// A pick's standing in the game: the tags it has earned and its score.
#[derive(Clone, Debug, Serialize)]
pub struct Standing {
    pub glory: Option<AuraTier>,
    pub shame: Option<AuraTier>,
    /// The pick's best gain since the start price on the days after it was entered, such as 0.62 for
    /// +62%, or below zero when it never traded above it. It stops at +100%, because the game rewards a
    /// realistic double over a moonshot. A fallen pick keeps no gain.
    pub score: f64,
}

/// A pick scores its peak gain and wears the best glory tag the peak reached, though a double counts
/// only once an admin confirms it. A pick that has fallen keeps its tags as history but loses its gain.
pub fn standing(pick: &Pick, stock: &Stock, tiers: &Tiers) -> Standing {
    let peak = pick.peak_gain.unwrap_or(0.0);
    let peak = if stock.double_confirmed {
        peak
    } else {
        peak.min(0.999_999)
    };
    let glory = tiers.glory(peak).cloned();
    let shame = tiers.shame(pick.lowest_close_gain).cloned();
    let score = if pick.died_on.is_some() {
        peak.min(0.0)
    } else {
        peak.min(1.0)
    };

    Standing { glory, shame, score }
}

/// Records one trading day for every picked stock, then updates their aura and announces new tiers.
///
/// Returns the number of stocks that traded that day; holidays and weekends record nothing.
pub async fn record_day(date: Date) -> laravel::Result<usize> {
    let stocks = Stock::query().order_by(Stock::ticker).get().await?;
    if stocks.is_empty() {
        return Ok(0);
    }

    let symbols: Vec<String> = stocks.iter().map(|stock| stock.ticker.clone()).collect();
    let config = laravel::config();
    let game = config.section::<Game>();

    let closes = alpaca::closes(&symbols, date, false).await?;
    if closes.is_empty() {
        return Ok(0);
    }
    let mut sessions = alpaca::session_bars(&symbols, date).await?;
    let starts = alpaca::closes(&symbols, game.start_date(), true).await?;

    let tiers = AuraTier::ranked().await?;
    let mut announcements = Vec::new();
    let mut recorded = 0;

    for mut stock in stocks {
        let Some(&close) = closes.get(&stock.ticker) else {
            continue;
        };
        let start_price = starts.get(&stock.ticker).copied().unwrap_or(stock.start_price);
        if stock.priced_on.is_none() && stock.created_at < game.start_price_settles_at()? {
            update!(stock {
                start_price: start_price,
                latest_price: start_price,
            })
            .await?;
        }
        let bars = sessions.remove(&stock.ticker).unwrap_or_default();
        let to_beat = start_price * (1.0 + previous_peak_gain(&stock, date).await?.max(tiers.first_glory()));
        let high = credited_high(&stock.ticker, &bars, to_beat, game.credited_dollars)
            .await?
            .unwrap_or(close)
            .max(close);

        save_day(&stock, date, start_price, high, close).await?;
        if start_price > stock.start_price * 1.01 && !stock.reverse_split {
            update!(stock { reverse_split: true }).await?;
            announcements.push(format!(
                "👻 ${} has reverse split. A Reverse Split Wraith now haunts the chamber.",
                stock.ticker
            ));
        }

        recompute(&mut stock).await?;
        announcements.extend(announce_new_tiers(&stock, &tiers).await?);
        recorded += 1;
    }

    crier::announce(&announcements).await?;

    Ok(recorded)
}

/// The day's highest price at which at least `dollars` traded at that price or above, or `None` on a day that thin.
///
/// Only a price above `to_beat` changes the game, so bars are enough on most days: they give a price the
/// answer can't fall below, from each minute's low, and one it can't rise above, from each minute's high.
/// When that ceiling passes `to_beat`, the minutes above it are read trade by trade. A trade above its
/// minute's high is one Alpaca says may not set a high, such as a late report, so it doesn't count.
pub async fn credited_high(ticker: &str, bars: &[Bar], to_beat: f64, dollars: f64) -> laravel::Result<Option<f64>> {
    let floor = price_reaching(bars.iter().map(|bar| (bar.l, bar.dollars())), dollars);
    let ceiling = price_reaching(bars.iter().map(|bar| (bar.h, bar.dollars())), dollars);
    let threshold = to_beat.max(floor.unwrap_or(0.0));

    let (Some(ceiling), Some(first), Some(last)) = (
        ceiling,
        bars.iter().find(|bar| bar.h > threshold),
        bars.iter().rev().find(|bar| bar.h > threshold),
    ) else {
        return Ok(floor);
    };
    if ceiling <= threshold {
        return Ok(floor);
    }

    let minute = |time: &str| time.get(..16).unwrap_or(time).to_owned();
    let highs: HashMap<String, f64> = bars.iter().map(|bar| (minute(&bar.t), bar.h)).collect();
    let end = format!("{}:59.999999999Z", minute(&last.t));
    let trades = alpaca::trades(ticker, &first.t, &end).await?;

    let counted = trades
        .iter()
        .filter(|trade| trade.p > threshold && highs.get(&minute(&trade.t)).is_some_and(|high| trade.p <= high + 1e-9));
    let credited = price_reaching(counted.map(|trade| (trade.p, trade.p * trade.s)), dollars);

    Ok(credited.filter(|price| *price > threshold).or(floor))
}

/// The highest price at which the dollars at that price or above add up to `dollars`.
fn price_reaching(prices: impl Iterator<Item = (f64, f64)>, dollars: f64) -> Option<f64> {
    let mut prices: Vec<(f64, f64)> = prices.collect();
    prices.sort_by(|a, b| b.0.total_cmp(&a.0));

    let mut total = 0.0;
    prices.into_iter().find_map(|(price, amount)| {
        total += amount;
        (total >= dollars).then_some(price)
    })
}

/// The lowest peak among a stock's living picks on their other counted days, which a high must beat to
/// matter to any of them. Leaving out the day itself means rerunning a day doesn't measure it against itself.
async fn previous_peak_gain(stock: &Stock, date: Date) -> laravel::Result<f64> {
    let days = stock.days().filter(StockDay::traded_on.ne(date)).get().await?;
    let picks = stock.picks().filter(Pick::died_on.is_null()).get().await?;

    Ok(picks
        .iter()
        .map(|pick| {
            days.iter()
                .filter(|day| day.traded_on > pick.entered_on)
                .map(StockDay::high_gain)
                .fold(0.0, f64::max)
        })
        .fold(f64::INFINITY, f64::min)
        .min(days.iter().map(StockDay::high_gain).fold(0.0, f64::max)))
}

/// Rebuilds a stock's peak, lowest close and latest price from every day recorded for it, then each of
/// its picks' standing.
pub async fn recompute(stock: &mut Stock) -> laravel::Result<()> {
    let days = stock.days().order_by(StockDay::traded_on).get().await?;

    match days.last() {
        None => {
            update!(stock {
                latest_price: stock.start_price,
                latest_gain: 0.0,
                peak_gain: 0.0,
                lowest_close_gain: 0.0,
                priced_on: None::<Date>,
                doubled_on: None::<Date>,
                double_confirmed: false,
            })
            .await?;
        }
        Some(latest) => {
            let doubled_on = days.iter().find(|day| day.high_gain() >= 1.0).map(|day| day.traded_on);
            let double_confirmed = stock.double_confirmed && doubled_on.is_some();

            update!(stock {
                latest_price: latest.close,
                latest_gain: latest.close_gain(),
                peak_gain: days.iter().map(StockDay::high_gain).fold(f64::NEG_INFINITY, f64::max),
                lowest_close_gain: days.iter().map(StockDay::close_gain).fold(0.0, f64::min),
                priced_on: latest.traded_on,
                doubled_on: doubled_on,
                double_confirmed: double_confirmed,
            })
            .await?;
        }
    }

    let config = laravel::config();
    let death_drawdown = config.section::<Game>().death_drawdown;
    let tiers = AuraTier::ranked().await?;

    for mut pick in stock.picks().get().await? {
        let course = course(&days, pick.entered_on, death_drawdown, &tiers);
        update!(pick {
            peak_gain: course.peak_gain,
            lowest_close_gain: course.lowest_close_gain,
            doubled_on: course.doubled_on,
            shamed_on: course.shamed_on,
            died_on: course.died_on,
        })
        .await?;
    }

    Ok(())
}

/// How a pick fared over the trading days after it was entered.
#[derive(Debug, Default, PartialEq)]
pub struct Course {
    pub peak_gain: Option<f64>,
    pub lowest_close_gain: f64,
    pub doubled_on: Option<Date>,
    pub shamed_on: Option<Date>,
    pub died_on: Option<Date>,
}

/// Walks a stock's days after `entered_on` in order. The pick dies on the first close at `death_drawdown`
/// or more below its highest price so far, counting the start price as its first high, and nothing after
/// that counts. A pick that has already doubled can't die: we assume its trader sold the double.
pub fn course(days: &[StockDay], entered_on: Date, death_drawdown: f64, tiers: &Tiers) -> Course {
    let mut course = Course::default();

    for day in days.iter().filter(|day| day.traded_on > entered_on) {
        let (high, close) = (day.high_gain(), day.close_gain());
        let peak = course.peak_gain.map_or(high, |peak| peak.max(high));
        course.peak_gain = Some(peak);
        course.lowest_close_gain = course.lowest_close_gain.min(close);
        if course.doubled_on.is_none() && high >= 1.0 {
            course.doubled_on = Some(day.traded_on);
        }
        if course.shamed_on.is_none() && tiers.shame(close).is_some() {
            course.shamed_on = Some(day.traded_on);
        }
        if course.doubled_on.is_none() && (1.0 + close) / (1.0 + peak.max(0.0)) <= 1.0 - death_drawdown + 1e-9 {
            course.died_on = Some(day.traded_on);
            break;
        }
    }

    course
}

/// Announces what each of a stock's picks reached on its latest day: new tags, a possible double, a death.
pub async fn announce_new_tiers(stock: &Stock, tiers: &Tiers) -> laravel::Result<Vec<String>> {
    let config = laravel::config();
    let death_drawdown = config.section::<Game>().death_drawdown;
    let picks = stock.picks().with(Pick::user).order_by(Pick::created_at).get().await?;
    let mut lines = Vec::new();

    for mut pick in picks {
        let standing = standing(&pick, stock, tiers);
        let glory = standing.glory.as_ref().map(|tier| tier.threshold);
        let shame = standing.shame.as_ref().map(|tier| tier.threshold);
        let name = pick.user.name.clone();
        let ticker = &stock.ticker;

        if glory > pick.announced_glory {
            let tier = standing.glory.as_ref().expect("a reached glory tier");
            let peak = pick.peak_gain.unwrap_or(0.0) * 100.0;
            lines.push(format!("✨ {name}'s ${ticker} reached **{}** (+{peak:.0}%)", tier.name));
            update!(pick { announced_glory: glory }).await?;
        }
        if pick.doubled_on.is_some() && pick.doubled_on == stock.priced_on && !stock.double_confirmed {
            lines.push(format!(
                "📜 {name}'s ${ticker} may have doubled! The Royal Auditor is checking the books before crowning them."
            ));
        }
        if let Some(threshold) = shame
            && pick.announced_shame.is_none_or(|announced| threshold < announced)
        {
            let tier = standing.shame.as_ref().expect("a reached shame tier");
            let low = pick.lowest_close_gain * 100.0;
            lines.push(format!("🌧️ {name}'s ${ticker} sank to **{}** ({low:.0}%)", tier.name));
            update!(pick {
                announced_shame: threshold
            })
            .await?;
        }
        if pick.died_on.is_some() && pick.died_on == stock.priced_on {
            lines.push(format!(
                "💀 {name}'s ${ticker} champion has fallen, closing {:.0}% or more below its high. Its gains are lost.",
                death_drawdown * 100.0
            ));
        }
    }

    Ok(lines)
}

/// Saves a trading day, replacing the one already recorded for that date...
async fn save_day(stock: &Stock, date: Date, start_price: f64, high: f64, close: f64) -> laravel::Result<()> {
    let existing = StockDay::query()
        .filter(StockDay::stock_id.eq(stock.id) & StockDay::traded_on.eq(date))
        .first()
        .await?;

    match existing {
        Some(mut day) => {
            update!(day {
                start_price: start_price,
                high: high,
                close: close
            })
            .await?;
        }
        None => {
            create!(stock.days() { traded_on: date, start_price: start_price, high: high, close: close }).await?;
        }
    }

    Ok(())
}
