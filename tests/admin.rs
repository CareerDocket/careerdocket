mod support;

use app::models::User;
use laravel::testing::prelude::*;

async fn administrator() -> laravel::Result<User> {
    let user = User::factory().accepted_terms().create().await?;
    user.grant_administrator().await?;

    Ok(user)
}

#[laravel::test]
async fn administrators_see_aggregate_statistics(app: Application) -> laravel::Result<()> {
    let admin = administrator().await?;

    app.get(support::admin("/"))
        .acting_as(&admin)
        .with_session(support::admin_session())
        .await
        .assert_ok()
        .assert_inertia()
        .component("admin/Overview")
        .has("stats.users")
        .equals("health.database", true);

    Ok(())
}

#[laravel::test]
async fn administrators_cannot_open_other_users_records(app: Application) -> laravel::Result<()> {
    let admin = administrator().await?;
    let user = User::factory().accepted_terms().create().await?;
    let employer = app::models::Employer::factory()
        .for_(app::models::Employer::user, &user)
        .create()
        .await?;

    app.get(format!("/employers/{}", employer.id))
        .acting_as(&admin)
        .await
        .assert_not_found();

    Ok(())
}

#[laravel::test]
async fn administrators_can_suspend_and_reinstate_accounts(app: Application) -> laravel::Result<()> {
    let admin = administrator().await?;
    let user = User::factory().accepted_terms().create().await?;

    app.post(support::admin(&format!("/users/{}/suspension", user.id)))
        .acting_as(&admin)
        .with_session(support::admin_session())
        .await
        .assert_redirect();
    assert!(User::find_or_fail(user.id).await?.is_suspended());

    app.delete(support::admin(&format!("/users/{}/suspension", user.id)))
        .acting_as(&admin)
        .with_session(support::admin_session())
        .await
        .assert_redirect();
    assert!(!User::find_or_fail(user.id).await?.is_suspended());

    Ok(())
}

#[laravel::test]
async fn regular_users_cannot_suspend_accounts(app: Application) -> laravel::Result<()> {
    let user = User::factory().accepted_terms().create().await?;
    let target = User::factory().accepted_terms().create().await?;

    app.post(support::admin(&format!("/users/{}/suspension", target.id)))
        .acting_as(&user)
        .with_session(support::admin_session())
        .await
        .assert_forbidden();
    assert!(!User::find_or_fail(target.id).await?.is_suspended());

    Ok(())
}

#[laravel::test]
async fn the_console_grants_and_revokes_administration(app: Application) -> laravel::Result<()> {
    let user = User::factory().accepted_terms().create().await?;

    app.command_args(["admins:grant", user.email.as_str()])
        .await
        .assert_successful();
    assert!(user.is_administrator().await?);

    app.command_args(["admins:revoke", user.email.as_str()])
        .await
        .assert_successful();
    assert!(!user.is_administrator().await?);

    Ok(())
}
