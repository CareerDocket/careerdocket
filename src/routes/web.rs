use laravel::auth::{Authenticate, RedirectIfAuthenticated, RequireVerifiedEmail};
use laravel::http::middleware::Throttle;
use laravel::prelude::*;
use laravel::routing::resource;

use crate::http::handlers::{
    admin, application_exports, applications, assistance_providers, barrier_categories, barriers, campaigns,
    completed_reminders, dashboard, data_exports, email_verification, employers, interview_calendars, interviews,
    opportunities, password_reset_links, password_resets, referrals, registrations, reminders, reports, sessions,
    settings, welcome,
};

pub fn routes(route: &mut Router) {
    route.get("/", welcome::show);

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
        route.post("/logout", sessions::destroy);
        route.get("/verify-email", email_verification::show);
        route
            .post("/verify-email", email_verification::store)
            .middleware(Throttle::per_minute(6).bucket("verification-resend"));
        route
            .get("/verify-email/{id}/{hash}", email_verification::verify)
            .middleware(Throttle::per_minute(6).bucket("verification-verify"));

        route.get("/settings/profile", settings::profile::edit);
        route.put("/settings/profile", settings::profile::update);
        route.get("/settings/password", settings::password::edit);
        route
            .put("/settings/password", settings::password::update)
            .middleware(Throttle::per_minute(6).bucket("password-update"));
        route.get("/settings/preferences", settings::preferences::edit);
        route.put("/settings/preferences", settings::preferences::update);
        route.get("/settings/account", settings::account::edit);
        route.delete("/settings/account", settings::account::destroy);
        route.get("/settings/export", data_exports::show);
    });

    route
        .middleware(Authenticate)
        .middleware(RequireVerifiedEmail)
        .group(|route| {
            route.get("/dashboard", dashboard::show);

            resource!(campaigns);
            resource!(employers);
            route.post("/employers/{employer}/contacts", employers::contacts::store);
            route.put("/contacts/{employer_contact}", employers::contacts::update);
            route.delete("/contacts/{employer_contact}", employers::contacts::destroy);
            resource!(opportunities);

            route.get("/applications", applications::index);
            route.get("/applications/create", applications::create);
            route.post("/applications", applications::store);
            route.get("/applications/export", application_exports::show);
            route.get("/applications/{job_application}", applications::show);
            route.get("/applications/{job_application}/edit", applications::edit);
            route.put("/applications/{job_application}", applications::update);
            route.delete("/applications/{job_application}", applications::destroy);
            route.post(
                "/applications/{job_application}/status",
                applications::status_changes::store,
            );
            route.post(
                "/applications/{job_application}/activities",
                applications::activities::store,
            );
            route.put("/activities/{application_activity}", applications::activities::update);
            route.delete("/activities/{application_activity}", applications::activities::destroy);

            resource!(interviews).except([laravel::routing::Action::Show]);
            route.get("/interviews/{interview}/calendar", interview_calendars::show);

            resource!(assistance_providers);
            route.post(
                "/assistance-providers/{assistance_provider}/activities",
                assistance_providers::activities::store,
            );
            route.delete(
                "/assistance-activities/{assistance_activity}",
                assistance_providers::activities::destroy,
            );
            resource!(referrals).except([laravel::routing::Action::Show]);
            route.get("/barriers", barriers::index);
            route.get("/barriers/create", barriers::create);
            route.post("/barriers", barriers::store);
            route.get("/barriers/{employment_barrier}/edit", barriers::edit);
            route.put("/barriers/{employment_barrier}", barriers::update);
            route.delete("/barriers/{employment_barrier}", barriers::destroy);
            resource!(barrier_categories::{store, destroy});

            resource!(reminders::{index, store, update, destroy});
            route.post("/reminders/{reminder}/completion", completed_reminders::store);
            route.delete("/reminders/{reminder}/completion", completed_reminders::destroy);

            route.get("/reports", reports::index);
            route.get("/reports/view", reports::show);
        });

    route.prefix("/admin").middleware(Authenticate).group(|route| {
        route.get("/", admin::overview::show);
        route.get("/users", admin::users::index);
        route.post("/users/{user}/suspension", admin::suspensions::store);
        route.delete("/users/{user}/suspension", admin::suspensions::destroy);
    });

    route.fallback(async || laravel::abort(404));
}
