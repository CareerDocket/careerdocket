use app::models::{User, UserPreference};
use laravel::auth::ResetPasswordEmail;
use laravel::mail;
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn people_can_register(app: Application) -> laravel::Result<()> {
    let mail = mail::fake();

    app.post("/register")
        .form([
            ("name", "Jordan Rivera"),
            ("email", "Jordan@Example.com"),
            ("password", "correct horse 42"),
            ("password_confirmation", "correct horse 42"),
            ("timezone", "America/Chicago"),
        ])
        .await
        .assert_redirect_to("/dashboard")
        .assert_authenticated();

    let user = User::first_where(User::email.eq("jordan@example.com"))
        .await?
        .expect("the user was created");
    let preferences = UserPreference::for_user(&user).await?;
    assert_eq!(preferences.timezone, "America/Chicago");
    mail.assert_queued::<laravel::auth::VerificationEmail>();

    Ok(())
}

#[laravel::test]
async fn registration_requires_a_strong_password(app: Application) {
    app.post("/register")
        .from("/register")
        .form([
            ("name", "Jordan"),
            ("email", "jordan@example.com"),
            ("password", "short"),
            ("password_confirmation", "short"),
        ])
        .await
        .assert_redirect_back_with_errors(&["password"]);
}

#[laravel::test]
async fn the_first_account_is_not_an_administrator(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    assert!(!user.is_administrator().await?);
    app.get("/admin").acting_as(&user).await.assert_not_found();

    Ok(())
}

#[laravel::test]
async fn users_can_log_in_and_out(app: Application) -> laravel::Result<()> {
    let user = create!(User::factory() { password: "correct horse 42" }).await?;

    let response = app
        .post("/login")
        .form([("email", user.email.as_str()), ("password", "correct horse 42")])
        .await;
    response.assert_redirect_to("/dashboard").assert_authenticated_as(&user);

    app.post("/logout").acting_as(&user).await.assert_redirect_to("/");

    Ok(())
}

#[laravel::test]
async fn wrong_passwords_are_rejected(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.post("/login")
        .from("/login")
        .form([("email", user.email.as_str()), ("password", "not the password")])
        .await
        .assert_redirect_back_with_errors(&["email"])
        .assert_guest();

    Ok(())
}

#[laravel::test]
async fn suspended_accounts_cannot_log_in(app: Application) -> laravel::Result<()> {
    let user = User::factory().suspended().create().await?;

    app.post("/login")
        .from("/login")
        .form([("email", user.email.as_str()), ("password", "password")])
        .await
        .assert_redirect_back_with_errors(&["email"])
        .assert_guest();

    Ok(())
}

#[laravel::test]
async fn suspended_accounts_are_signed_out(app: Application) -> laravel::Result<()> {
    let user = User::factory().suspended().create().await?;

    app.get("/dashboard")
        .acting_as(&user)
        .await
        .assert_redirect_to("/login");

    Ok(())
}

#[laravel::test]
async fn guests_are_sent_to_log_in(app: Application) {
    app.get("/dashboard").await.assert_redirect_to("/login");
    app.get("/applications").await.assert_redirect_to("/login");
}

#[laravel::test]
async fn unverified_users_must_verify_their_email(app: Application) -> laravel::Result<()> {
    let user = User::factory().unverified().create().await?;

    app.get("/applications")
        .acting_as(&user)
        .await
        .assert_redirect_to("/verify-email");

    Ok(())
}

#[laravel::test]
async fn users_can_reset_their_password(app: Application) -> laravel::Result<()> {
    let mail = mail::fake();
    let user = User::factory().create().await?;

    app.post("/forgot-password")
        .form([("email", user.email.as_str())])
        .await
        .assert_redirect();

    let emails = mail.queued::<ResetPasswordEmail>();
    let token = &emails[0].mailable().token;

    app.post("/reset-password")
        .form([
            ("token", token.as_str()),
            ("email", user.email.as_str()),
            ("password", "a brand new passphrase 7"),
            ("password_confirmation", "a brand new passphrase 7"),
        ])
        .await
        .assert_redirect_to("/login");

    app.post("/login")
        .form([("email", user.email.as_str()), ("password", "a brand new passphrase 7")])
        .await
        .assert_authenticated_as(&user);

    Ok(())
}

#[laravel::test]
async fn users_can_change_their_password(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.put("/settings/password")
        .acting_as(&user)
        .from("/settings/password")
        .form([
            ("current_password", "password"),
            ("password", "another passphrase 99"),
            ("password_confirmation", "another passphrase 99"),
        ])
        .await
        .assert_redirect_to("/settings/password");

    let user = User::find_or_fail(user.id).await?;
    assert!(laravel::hash::check("another passphrase 99", &user.password).await);

    Ok(())
}
