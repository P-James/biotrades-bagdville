use laravel::auth::Auth;
use laravel::prelude::*;

use crate::http::handlers::chamber;
use crate::models::User;

/// Signs in as any player on a local machine, where Discord can't redirect back...
pub async fn show(user: User, auth: Auth<User>) -> laravel::Result<Redirect> {
    if !laravel::config().app.env.is_local() {
        laravel::abort!(404);
    }

    auth.login(&user).await?;

    Ok(redirect!(chamber::show))
}
