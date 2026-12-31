use laravel::auth::Auth;
use laravel::auth::social;
use laravel::config::Section;
use laravel::inertia::Inertia;
use laravel::model::{create, update};
use laravel::prelude::*;

use crate::config::services::Discord;
use crate::http::handlers::chamber;
use crate::models::User;

pub async fn create() -> laravel::Result<Redirect> {
    social::redirect("discord")
}

pub async fn store(auth: Auth<User>, discord: Section<Discord>) -> laravel::Result<Redirect> {
    let profile = match social::user("discord").await {
        Ok(profile) => profile,
        Err(social::Error::Denied) => return Ok(redirect!(chamber::show)),
        Err(error) => return Err(error.into()),
    };

    let username = profile.nickname.clone().unwrap_or_else(|| profile.id.clone());
    let name = profile.name.clone().unwrap_or_else(|| username.clone());
    let is_admin = discord.admin_ids.iter().any(|id| id == &profile.id);

    let user = match User::first_where(User::discord_id.eq(&profile.id)).await? {
        Some(mut user) => {
            update!(user {
                username: &username,
                name: &name,
                avatar: profile.avatar.clone(),
                is_admin: is_admin
            })
            .await?;
            user
        }
        None => {
            create!(User {
                discord_id: &profile.id,
                username: &username,
                name: &name,
                avatar: profile.avatar.clone(),
                is_admin: is_admin,
            })
            .await?
        }
    };

    auth.login(&user).remember(true).await?;

    Ok(redirect!(chamber::show))
}

pub async fn destroy(auth: Auth<User>, inertia: Inertia) -> laravel::Result<Redirect> {
    auth.logout().await?;

    inertia.clear_history();

    Ok(redirect!(chamber::show))
}
