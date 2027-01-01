use laravel::config::Section;
use laravel::time::Timestamp;
use laravel::time::civil::Date;

#[derive(Debug, Clone, Section)]
pub struct Game {
    /// The trading day whose closing price every pick is measured from.
    #[env("GAME_START_DATE", default = "2026-12-31")]
    pub start_date: String,

    #[env("GAME_ENTRY_OPENS", default = "2026-12-31T05:00:00Z")]
    pub entry_opens: String,

    /// Everyone's picks stay sealed until the market closes on Jan 4, the first trading day, so nobody can
    /// copy another player's pick before seeing a day of trading. Picks entered after it are late.
    #[env("GAME_REVEAL_AT", default = "2027-01-04T21:00:00Z")]
    pub reveal_at: String,

    /// The Jan 4 open, 9:30 in New York. No trading happens before it, so changing a pick until then gives
    /// nobody an edge.
    #[env("GAME_PICKS_LOCK_AT", default = "2027-01-04T14:30:00Z")]
    pub picks_lock_at: String,

    /// Picks close at the end of Jan 9 in New York.
    #[env("GAME_ENTRY_CLOSES", default = "2027-01-10T05:00:00Z")]
    pub entry_closes: String,

    /// A day's high counts only at a price where at least this many dollars traded at that price or above.
    #[env("GAME_CREDITED_DOLLARS", default = 50000.0)]
    pub credited_dollars: f64,

    /// A pick dies when a close falls this far below its highest price since it was entered, such as 0.6
    /// for 60%, and loses its score.
    #[env("GAME_DEATH_DRAWDOWN", default = 0.6)]
    pub death_drawdown: f64,

    /// Tickers outside the healthcare industry codes that admins allow anyway.
    #[env("GAME_EXTRA_TICKERS", separator = ",")]
    pub extra_tickers: Vec<String>,
}

impl Game {
    pub fn start_date(&self) -> Date {
        self.start_date
            .parse()
            .expect("GAME_START_DATE must be a date like 2026-12-31")
    }

    /// Until trading opens on Jan 4, players may dismiss picks and change their confidence.
    pub fn picks_lock_at(&self) -> laravel::Result<Timestamp> {
        Ok(self
            .picks_lock_at
            .parse()
            .expect("GAME_PICKS_LOCK_AT must be an RFC 3339 timestamp"))
    }

    /// When the start date's closing price is final, after after-hours trading and Alpaca's 15-minute delay.
    pub fn start_price_settles_at(&self) -> laravel::Result<Timestamp> {
        Ok(self
            .start_date()
            .at(20, 15, 0, 0)
            .in_tz("America/New_York")?
            .timestamp())
    }

    pub fn entry_opens(&self) -> Timestamp {
        self.entry_opens
            .parse()
            .expect("GAME_ENTRY_OPENS must be an RFC 3339 timestamp")
    }

    pub fn entry_closes(&self) -> Timestamp {
        self.entry_closes
            .parse()
            .expect("GAME_ENTRY_CLOSES must be an RFC 3339 timestamp")
    }

    pub fn reveal_at(&self) -> Timestamp {
        self.reveal_at
            .parse()
            .expect("GAME_REVEAL_AT must be an RFC 3339 timestamp")
    }

    pub fn is_entry_open(&self) -> bool {
        let now = laravel::now().timestamp();

        now >= self.entry_opens() && now < self.entry_closes()
    }
}
