mod handle_inertia_requests;

use laravel::auth::Auth;
use laravel::http::{Next, middleware};
use laravel::prelude::*;

pub use handle_inertia_requests::HandleInertiaRequests;

use crate::models::User;

/// Lets only the game's admins through, and hides the admin pages from everyone else...
#[middleware]
pub async fn admins_only(auth: Auth<User>, request: Request, next: Next) -> laravel::Result<Response> {
    if !auth.user().await?.is_some_and(|user| user.is_admin) {
        laravel::abort!(404);
    }

    Ok(next.run(request).await)
}
