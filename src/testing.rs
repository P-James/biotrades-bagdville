use laravel::Application;
use laravel::foundation::ApplicationBuilder;

/// Create a fresh application for tests, reading `.env.testing` or `.env` with the overrides below.
pub fn create() -> Application {
    configure().create()
}

pub fn configure() -> ApplicationBuilder {
    crate::configure()
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .with_envs([
            ("APP_ENV", "testing"),
            ("APP_DEBUG", "true"),
            ("BCRYPT_ROUNDS", "4"),
            ("BROADCAST_CONNECTION", "discard"),
            ("CACHE_STORE", "memory"),
            ("FEATURE_STORE", "memory"),
            ("INERTIA_SSR", "false"),
            ("MAIL_MAILER", "log"),
            ("OTEL_SDK_DISABLED", "true"),
            ("QUEUE_CONNECTION", "sync"),
            ("SEARCH_ENGINE", "database"),
            ("SESSION_DRIVER", "memory"),
            ("SMS_SENDER", "log"),
            ("WORKFLOW_STORE", "memory"),
            ("GAME_START_DATE", "2026-12-31"),
            ("GAME_ENTRY_OPENS", "2026-12-31T05:00:00Z"),
            ("GAME_ENTRY_CLOSES", "2027-01-10T05:00:00Z"),
            ("GAME_REVEAL_AT", "2027-01-04T21:00:00Z"),
            ("GAME_PICKS_LOCK_AT", "2027-01-04T14:30:00Z"),
            ("GAME_EXTRA_TICKERS", ""),
            ("DISCORD_CLIENT_ID", "client"),
            ("DISCORD_CLIENT_SECRET", "secret"),
            ("DISCORD_WEBHOOK_URL", "https://discord.test/api/webhooks/crier"),
            ("ADMIN_DISCORD_IDS", "admin-1"),
            ("ALPACA_KEY_ID", "key"),
            ("ALPACA_SECRET_KEY", "secret"),
        ])
        .refresh_database()
}
