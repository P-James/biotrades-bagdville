use laravel::config::Section;

#[derive(Debug, Clone, Section)]
pub struct Sentry {
    #[env("SENTRY_DSN")]
    pub dsn: Option<String>,
}

#[derive(Debug, Clone, Section)]
pub struct Discord {
    /// A channel webhook for the Town Crier's announcements, if any.
    #[env("DISCORD_WEBHOOK_URL")]
    pub webhook_url: Option<String>,

    /// Discord user IDs of the game's admins.
    #[env("ADMIN_DISCORD_IDS", separator = ",")]
    pub admin_ids: Vec<String>,
}

#[derive(Debug, Clone, Section)]
pub struct Alpaca {
    #[env("ALPACA_KEY_ID", default = "")]
    pub key_id: String,

    #[env("ALPACA_SECRET_KEY", default = "")]
    pub secret_key: String,

    #[env("ALPACA_DATA_URL", default = "https://data.alpaca.markets")]
    pub data_url: String,
}

#[derive(Debug, Clone, Section)]
pub struct Sec {
    /// The SEC asks every client to name itself and give a contact address.
    #[env("SEC_USER_AGENT", default = "Bagdville admin@example.com")]
    pub user_agent: String,
}
