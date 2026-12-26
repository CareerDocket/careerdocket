mod support;

use app::models::User;
use laravel::testing::prelude::*;

use support::{accounts, website};

#[laravel::test]
async fn the_website_home_page_renders(app: Application) {
    app.get(website("/"))
        .await
        .assert_ok()
        .assert_inertia()
        .component("website/Home")
        .equals("product", "website")
        .equals("links.register", accounts("/register"))
        .equals("links.openApp", accounts("/authorize"));
}

#[laravel::test]
async fn the_app_root_opens_the_dashboard(app: Application) -> laravel::Result<()> {
    let user = User::factory().accepted_terms().create().await?;

    app.get("/").acting_as(&user).await.assert_redirect_to("/dashboard");

    Ok(())
}

#[laravel::test]
async fn every_app_page_renders(app: Application) -> laravel::Result<()> {
    let user = User::factory().accepted_terms().create().await?;
    let pages = [
        ("/dashboard", "app/Dashboard"),
        ("/campaigns", "app/campaigns/Index"),
        ("/campaigns/create", "app/campaigns/Form"),
        ("/employers", "app/employers/Index"),
        ("/employers/create", "app/employers/Form"),
        ("/opportunities", "app/opportunities/Index"),
        ("/opportunities/create", "app/opportunities/Form"),
        ("/applications", "app/applications/Index"),
        ("/applications/create", "app/applications/Create"),
        ("/interviews", "app/interviews/Index"),
        ("/interviews/create", "app/interviews/Form"),
        ("/assistance-providers", "app/assistance/Index"),
        ("/assistance-providers/create", "app/assistance/Form"),
        ("/referrals", "app/referrals/Index"),
        ("/referrals/create", "app/referrals/Form"),
        ("/barriers", "app/barriers/Index"),
        ("/barriers/create", "app/barriers/Form"),
        ("/reminders", "app/reminders/Index"),
        ("/reports", "app/reports/Index"),
        ("/reports/view", "app/reports/Show"),
        ("/preferences", "app/preferences/Edit"),
    ];

    for (url, component) in pages {
        app.get(url)
            .acting_as(&user)
            .await
            .assert_ok()
            .assert_inertia()
            .component(component)
            .equals("product", "app");
    }

    Ok(())
}

#[laravel::test]
async fn every_account_page_renders(app: Application) -> laravel::Result<()> {
    // Accounts pages must work for an account that hasn't accepted the current Terms.
    let user = User::factory().create().await?;
    let pages = [
        ("/settings/profile", "accounts/settings/Profile"),
        ("/settings/password", "accounts/settings/Password"),
        ("/settings/preferences", "accounts/settings/Preferences"),
        ("/settings/account", "accounts/settings/Account"),
        ("/confirm-password", "accounts/auth/ConfirmPassword"),
    ];

    for (path, component) in pages {
        app.get(accounts(path))
            .acting_as(&user)
            .await
            .assert_ok()
            .assert_inertia()
            .component(component)
            .equals("product", "accounts");
    }

    for (path, component) in [
        ("/login", "accounts/auth/Login"),
        ("/register", "accounts/auth/Register"),
        ("/forgot-password", "accounts/auth/ForgotPassword"),
    ] {
        app.get(accounts(path))
            .await
            .assert_ok()
            .assert_inertia()
            .component(component);
    }

    Ok(())
}

#[laravel::test]
async fn account_and_job_search_preferences_are_saved_by_their_own_products(app: Application) -> laravel::Result<()> {
    let user = User::factory().accepted_terms().create().await?;

    app.put(accounts("/settings/preferences"))
        .acting_as(&user)
        .form([
            ("timezone", "America/Chicago"),
            ("locale", "en"),
            ("currency", "usd"),
            ("date_format", "%Y-%m-%d"),
            ("appearance", "dark"),
        ])
        .await
        .assert_redirect();
    app.put("/preferences")
        .acting_as(&user)
        .form([
            ("preferred_employment_types[]", "full_time"),
            ("target_job_titles", "IT Support Specialist\nHelp Desk Analyst"),
            ("follow_up_after_days", "10"),
            ("response_threshold_days", "21"),
            ("in_app_reminders", "1"),
        ])
        .await
        .assert_redirect();

    let preferences = app::models::UserPreference::for_user(&user).await?;
    assert_eq!(preferences.timezone, "America/Chicago");
    assert_eq!(preferences.currency, "USD");
    assert_eq!(preferences.response_threshold_days, 21);
    assert_eq!(preferences.target_job_titles.0.len(), 2);

    Ok(())
}

#[laravel::test]
async fn pages_share_the_servers_clock_in_the_users_timezone(app: Application) -> laravel::Result<()> {
    let user = User::factory().accepted_terms().create().await?;
    let mut preferences = app::models::UserPreference::for_user(&user).await?;
    laravel::model::update!(preferences {
        timezone: "Pacific/Kiritimati"
    })
    .await?;
    app.travel_to("2026-12-11T20:00:00Z".parse::<laravel::time::Timestamp>()?);

    // 20:00 UTC is already the next day at UTC+14...
    app.get("/reminders")
        .acting_as(&user)
        .await
        .assert_inertia()
        .equals("clock.today", "2026-12-12")
        .has("clock.now");

    Ok(())
}
