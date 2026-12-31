use laravel::auth::{Authenticate, RedirectIfAuthenticated};
use laravel::http::middleware::Throttle;
use laravel::prelude::*;

use crate::http::handlers::{
    admin, aura_tiers, chamber, confidence_levels, dev_logins, double_confirmations, picks, sessions, stock_days,
};
use crate::http::middleware::admins_only;

pub fn routes(route: &mut Router) {
    route
        .get("/", chamber::show)
        .middleware(Throttle::per_minute(120).bucket("chamber"));

    route
        .middleware(RedirectIfAuthenticated)
        .middleware(Throttle::per_minute(20).bucket("sign-in"))
        .group(|route| {
            route.get("/auth/discord/redirect", sessions::create);
            route.get("/auth/discord/callback", sessions::store);
            route.get("/dev/login/{user}", dev_logins::show);
        });

    route.middleware(Authenticate).group(|route| {
        // Every new ticker costs SEC and Alpaca lookups, so the whole chamber shares one cap.
        route
            .post("/picks", picks::store)
            .middleware(Throttle::per_minute(120).bucket("pick-lookups").global());
        route.put("/picks/{pick}", picks::update);
        route.delete("/picks/{pick}", picks::destroy);
        route.post("/logout", sessions::destroy);
    });

    route.prefix("/admin").middleware(admins_only).group(|route| {
        route.get("/", admin::show);
        route.inertia("/fortune-ladder", "FortuneLadder");
        route.post("/confidence-levels", confidence_levels::store);
        route.put("/confidence-levels/{confidence_level}", confidence_levels::update);
        route.delete("/confidence-levels/{confidence_level}", confidence_levels::destroy);
        route.post("/aura-tiers", aura_tiers::store);
        route.put("/aura-tiers/{aura_tier}", aura_tiers::update);
        route.delete("/aura-tiers/{aura_tier}", aura_tiers::destroy);
        route.post("/stocks/{stock}/double-confirmation", double_confirmations::store);
        route.delete("/stock-days/{stock_day}", stock_days::destroy);
    });

    route.fallback(async || laravel::abort(404));
}
