use laravel::auth::social::{self, Driver, Profile, Tokens};
use laravel::http::client;
use serde_json::{Value, json};

/// Signs players in with Discord without asking for their email address...
pub struct Discord;

impl Driver for Discord {
    fn authorize_url(&self) -> String {
        "https://discord.com/oauth2/authorize".to_owned()
    }

    fn token_url(&self) -> String {
        "https://discord.com/api/oauth2/token".to_owned()
    }

    fn scopes(&self) -> &[&str] {
        &["identify"]
    }

    async fn user(&self, tokens: &Tokens<'_>) -> Result<Profile, social::Error> {
        let user: Value = client::get("https://discord.com/api/users/@me")
            .token(tokens.access_token())
            .ensure_successful()
            .await
            .and_then(|response| response.json())
            .map_err(|error| social::Error::Provider(error.to_string()))?;

        let id = user["id"].as_str().unwrap_or_default().to_owned();
        let avatar = user["avatar"]
            .as_str()
            .map(|hash| format!("https://cdn.discordapp.com/avatars/{id}/{hash}.png?size=128"));

        Ok(Profile {
            name: user["global_name"].as_str().map(str::to_owned),
            nickname: user["username"].as_str().map(str::to_owned),
            email: None,
            avatar,
            raw: json!({ "user": user }),
            id,
        })
    }
}
