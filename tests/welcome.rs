use app::models::User;
use laravel::testing::prelude::*;

#[laravel::test]
async fn the_welcome_page_renders(app: Application) {
    app.get("/").await.assert_ok().assert_inertia().component("Welcome");
}

#[laravel::test]
async fn signed_in_users_go_to_their_dashboard(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.get("/").acting_as(&user).await.assert_redirect_to("/dashboard");

    Ok(())
}

#[laravel::test]
async fn every_main_page_renders(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let pages = [
        ("/dashboard", "Dashboard"),
        ("/campaigns", "campaigns/Index"),
        ("/campaigns/create", "campaigns/Form"),
        ("/employers", "employers/Index"),
        ("/employers/create", "employers/Form"),
        ("/opportunities", "opportunities/Index"),
        ("/opportunities/create", "opportunities/Form"),
        ("/applications", "applications/Index"),
        ("/applications/create", "applications/Create"),
        ("/interviews", "interviews/Index"),
        ("/interviews/create", "interviews/Form"),
        ("/assistance-providers", "assistance/Index"),
        ("/assistance-providers/create", "assistance/Form"),
        ("/referrals", "referrals/Index"),
        ("/referrals/create", "referrals/Form"),
        ("/barriers", "barriers/Index"),
        ("/barriers/create", "barriers/Form"),
        ("/reminders", "reminders/Index"),
        ("/reports", "reports/Index"),
        ("/reports/view", "reports/Show"),
        ("/settings/profile", "settings/Profile"),
        ("/settings/password", "settings/Password"),
        ("/settings/preferences", "settings/Preferences"),
        ("/settings/account", "settings/Account"),
    ];

    for (url, component) in pages {
        app.get(url)
            .acting_as(&user)
            .await
            .assert_ok()
            .assert_inertia()
            .component(component);
    }

    Ok(())
}
