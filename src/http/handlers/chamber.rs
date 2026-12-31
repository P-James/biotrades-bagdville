use std::collections::BTreeMap;

use laravel::auth::Auth;
use laravel::config::Section;
use laravel::inertia::{self, Page, props};
use laravel::time::civil::Date;
use serde::Serialize;
use serde_json::json;

use crate::actions::aura;
use crate::config::game::Game;
use crate::models::{AuraTier, Character, ConfidenceLevel, Pick, User};

pub const PICKS_PER_PLAYER: usize = 3;

#[derive(Serialize)]
struct PickView {
    id: u64,
    #[serde(skip)]
    user_id: u64,
    player: String,
    avatar: Option<String>,
    character: Character,
    ticker: String,
    company: String,
    start_price: f64,
    price: f64,
    gain: f64,
    peak_gain: f64,
    lowest_gain: f64,
    confidence: ConfidenceLevel,
    glory: Option<String>,
    shame: Option<String>,
    score: f64,
    crowned: bool,
    awaiting_audit: bool,
    redemption: bool,
    reverse_split: bool,
    /// Another player's pick before the reveal: only its player, character and confidence show.
    sealed: bool,
    /// Entered after the reveal, when everyone's picks could be seen.
    late: bool,
    /// The day the pick doubled, once an admin confirmed it.
    crowned_on: Option<Date>,
    died_on: Option<Date>,
    entered_on: Date,
    mine: bool,
}

#[derive(Serialize)]
struct Player {
    name: String,
    avatar: Option<String>,
    score: f64,
    best_gain: f64,
    first_double: Option<Date>,
    picks: usize,
}

#[laravel::auth::page(login)]
pub async fn show(auth: Auth<User>, game: Section<Game>) -> laravel::Result<Page> {
    let me = auth.user().await?;
    let tiers = AuraTier::ranked().await?;
    let picks = Pick::query()
        .with((Pick::user, Pick::stock, Pick::confidence_level))
        .order_by(Pick::created_at)
        .order_by(Pick::id)
        .get()
        .await?;

    let reveal_at = game.reveal_at();
    let revealed = laravel::now().timestamp() >= reveal_at;

    let views: Vec<PickView> = picks
        .iter()
        .map(|pick| {
            let stock = &*pick.stock;
            let standing = aura::standing(pick, stock, &tiers);
            let crowned = pick.died_on.is_none() && stock.double_confirmed && pick.doubled_on.is_some();
            let mine = me.as_ref().is_some_and(|me| me.id == pick.user_id);

            let view = PickView {
                id: pick.id,
                user_id: pick.user_id,
                player: pick.user.name.clone(),
                avatar: pick.user.avatar.clone(),
                character: pick.character,
                ticker: stock.ticker.clone(),
                company: stock.name.clone(),
                start_price: stock.start_price,
                price: stock.latest_price,
                gain: stock.latest_gain,
                peak_gain: pick.peak_gain.unwrap_or(0.0),
                lowest_gain: pick.lowest_close_gain,
                confidence: (*pick.confidence_level).clone(),
                glory: standing.glory.map(|tier| tier.name),
                shame: standing.shame.map(|tier| tier.name),
                score: standing.score,
                crowned,
                awaiting_audit: pick.doubled_on.is_some() && !stock.double_confirmed,
                redemption: crowned && pick.shamed_on.is_some_and(|shamed| Some(shamed) < pick.doubled_on),
                crowned_on: pick.doubled_on.filter(|_| crowned),
                died_on: pick.died_on,
                entered_on: pick.entered_on,
                reverse_split: stock.reverse_split,
                sealed: false,
                late: pick.created_at >= reveal_at,
                mine,
            };

            if revealed || mine { view } else { sealed(view) }
        })
        .collect();

    let leaderboard = leaderboard(&views);
    let picks_left = me
        .as_ref()
        .map(|me| PICKS_PER_PLAYER.saturating_sub(picks.iter().filter(|pick| pick.user_id == me.id).count()));
    let confidence_levels = ConfidenceLevel::query()
        .order_by(ConfidenceLevel::percent)
        .get()
        .await?;

    Ok(inertia::render(
        "Chamber",
        props! {
            picks => views,
            leaderboard,
            me => me.map(|me| json!({ "name": me.name, "avatar": me.avatar, "isAdmin": me.is_admin })),
            picksLeft => picks_left,
            entry => json!({
                "open": game.is_entry_open(),
                "opensAt": game.entry_opens(),
                "closesAt": game.entry_closes(),
                "revealsAt": reveal_at,
                "changesCloseAt": game.picks_lock_at()?,
                "startDate": game.start_date(),
                "creditedDollars": game.credited_dollars,
                "deathDrawdown": game.death_drawdown,
            }),
            confidenceLevels => confidence_levels,
        },
    ))
}

/// Another player's pick before the reveal, with everything that would give the stock away left out.
fn sealed(view: PickView) -> PickView {
    PickView {
        sealed: true,
        ticker: "???".to_owned(),
        company: String::new(),
        start_price: 0.0,
        price: 0.0,
        gain: 0.0,
        peak_gain: 0.0,
        lowest_gain: 0.0,
        glory: None,
        shame: None,
        score: 0.0,
        crowned: false,
        awaiting_audit: false,
        redemption: false,
        crowned_on: None,
        died_on: None,
        reverse_split: false,
        ..view
    }
}

fn leaderboard(picks: &[PickView]) -> Vec<Player> {
    let mut players: BTreeMap<u64, Player> = BTreeMap::new();

    for pick in picks {
        let player = players.entry(pick.user_id).or_insert_with(|| Player {
            name: pick.player.clone(),
            avatar: pick.avatar.clone(),
            score: 0.0,
            best_gain: f64::MIN,
            first_double: None,
            picks: 0,
        });
        player.score += pick.score;
        player.best_gain = player.best_gain.max(pick.score);
        player.first_double = player.first_double.into_iter().chain(pick.crowned_on).min();
        player.picks += 1;
    }

    let mut players: Vec<Player> = players.into_values().collect();
    // Capped scores tie often, so whoever doubled first ranks higher.
    players.sort_by(|a, b| {
        b.score
            .total_cmp(&a.score)
            .then(
                a.first_double
                    .unwrap_or(Date::MAX)
                    .cmp(&b.first_double.unwrap_or(Date::MAX)),
            )
            .then(b.best_gain.total_cmp(&a.best_gain))
    });
    players
}
