use laravel::auth::{Authenticate, RequireVerifiedEmail};
use laravel::prelude::*;
use laravel::routing::{Action, resource};

use super::handlers::{
    application_exports, applications, assistance_providers, barrier_categories, barriers, campaigns,
    completed_reminders, dashboard, employers, interview_calendars, interviews, job_search_preferences, opportunities,
    referrals, reminders, reports, sessions, terms_acceptances,
};
use crate::http::middleware::{RequireCurrentTerms, RequireSignIn};

pub fn routes(route: &mut Router) {
    route.get("/auth/callback", sessions::create);
    route.post("/logout", sessions::destroy);

    // A review belongs to this session. Guests sign in afresh rather than forwarding a stale review URL.
    route
        .middleware(Authenticate)
        .middleware(RequireVerifiedEmail)
        .group(|route| {
            route.get("/terms-acceptances/create", terms_acceptances::create);
            route.post("/terms-acceptances", terms_acceptances::store);
        });

    route
        .middleware(RequireSignIn)
        .middleware(RequireVerifiedEmail)
        .middleware(RequireCurrentTerms)
        .group(|route| {
            route.redirect("/", "/dashboard");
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

            resource!(interviews).except([Action::Show]);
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
            resource!(referrals).except([Action::Show]);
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

            route.get("/preferences", job_search_preferences::edit);
            route.put("/preferences", job_search_preferences::update);
        });
}
