use laravel::auth::{Authenticate, RedirectIfAuthenticated};
use laravel::http::middleware::Throttle;
use laravel::prelude::*;

use super::handlers::{
    account, authorizations, data_exports, email_verification, password, password_confirmations, password_reset_links,
    password_resets, preferences, profile, registrations, sessions, terms_acceptances,
};

pub fn routes(route: &mut Router) {
    route.middleware(RedirectIfAuthenticated).group(|route| {
        route.get("/login", sessions::create);
        route.post("/login", sessions::store);
        route.get("/register", registrations::create);
        route
            .post("/register", registrations::store)
            .middleware(Throttle::per_minute(10).bucket("register"));
        route.get("/forgot-password", password_reset_links::create);
        route
            .post("/forgot-password", password_reset_links::store)
            .middleware(Throttle::per_minute(5).bucket("password-reset-links"));
        route.get("/reset-password/{token}", password_resets::create);
        route
            .post("/reset-password", password_resets::store)
            .middleware(Throttle::per_minute(10).bucket("password-resets"));
    });

    route.middleware(Authenticate).group(|route| {
        route.redirect("/", "/authorize");
        route.get("/authorize", authorizations::show);
        route.post("/logout", sessions::destroy);
        route.get("/confirm-password", password_confirmations::create);
        route
            .post("/confirm-password", password_confirmations::store)
            .middleware(Throttle::per_minute(6).bucket("password-confirmations"));

        route.get("/verify-email", email_verification::show);
        route
            .post("/verify-email", email_verification::store)
            .middleware(Throttle::per_minute(6).bucket("verification-resend"));
        route
            .get("/verify-email/{id}/{hash}", email_verification::verify)
            .middleware(Throttle::per_minute(6).bucket("verification-verify"));

        route.get("/settings/profile", profile::edit);
        route.put("/settings/profile", profile::update);
        route.get("/settings/password", password::edit);
        route
            .put("/settings/password", password::update)
            .middleware(Throttle::per_minute(6).bucket("password-update"));
        route.get("/settings/preferences", preferences::edit);
        route.put("/settings/preferences", preferences::update);
        route.get("/settings/account", account::edit);
        route.delete("/settings/account", account::destroy);
        route.get("/settings/export", data_exports::show);
        route.get("/terms-acceptances/create", terms_acceptances::create);
        route.post("/terms-acceptances", terms_acceptances::store);
    });
}
