mod support;

use app::legal;
use app::models::{User, UserPreference};
use laravel::auth::{ResetPasswordEmail, VerificationEmail};
use laravel::mail;
use laravel::model::create;
use laravel::testing::prelude::*;

use support::{accounts, website};

#[laravel::test]
async fn people_register_through_accounts(app: Application) -> laravel::Result<()> {
    let mail = mail::fake();

    app.post(accounts("/register"))
        .form([
            ("name", "Jordan Rivera"),
            ("email", "Jordan@Example.com"),
            ("password", "correct horse 42"),
            ("password_confirmation", "correct horse 42"),
            ("timezone", "America/Chicago"),
            ("terms", "1"),
            ("terms_version", legal::TERMS.version),
            ("privacy_policy_version", legal::PRIVACY.version),
        ])
        .await
        .assert_redirect_to(accounts("/verify-email"))
        .assert_authenticated();

    let user = User::first_where(User::email.eq("jordan@example.com"))
        .await?
        .expect("the user was created");
    let preferences = UserPreference::for_user(&user).await?;
    assert_eq!(preferences.timezone, "America/Chicago");

    let emails = mail.queued::<VerificationEmail>();
    assert!(
        emails[0].mailable().url.starts_with(&accounts("/verify-email/")),
        "verification links go to Accounts"
    );

    Ok(())
}

#[laravel::test]
async fn registration_requires_a_strong_password(app: Application) {
    app.post(accounts("/register"))
        .from(&accounts("/register"))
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
async fn registration_and_login_are_only_on_accounts(app: Application) {
    for url in ["/login", "/register", "/forgot-password"] {
        app.get(url).await.assert_not_found();
        app.get(website(url)).await.assert_not_found();
    }
}

#[laravel::test]
async fn the_first_account_is_not_an_administrator(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    assert!(!user.is_administrator().await?);
    app.get(support::admin("/")).acting_as(&user).await.assert_forbidden();

    Ok(())
}

#[laravel::test]
async fn users_log_in_through_accounts_and_continue_to_the_app(app: Application) -> laravel::Result<()> {
    let user = create!(User::factory() { password: "correct horse 42" }).await?;

    app.post(accounts("/login"))
        .form([("email", user.email.as_str()), ("password", "correct horse 42")])
        .await
        .assert_redirect_to(accounts("/authorize"))
        .assert_authenticated_as(&user);

    Ok(())
}

#[laravel::test]
async fn logging_out_of_the_app_returns_to_the_website(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.post("/logout")
        .acting_as(&user)
        .await
        .assert_redirect_to(website("/"))
        .assert_guest();

    Ok(())
}

#[laravel::test]
async fn wrong_passwords_are_rejected(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.post(accounts("/login"))
        .from(&accounts("/login"))
        .form([("email", user.email.as_str()), ("password", "not the password")])
        .await
        .assert_redirect_back_with_errors(&["email"])
        .assert_guest();

    Ok(())
}

#[laravel::test]
async fn suspended_accounts_cannot_log_in(app: Application) -> laravel::Result<()> {
    let user = User::factory().suspended().create().await?;

    app.post(accounts("/login"))
        .from(&accounts("/login"))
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
        .assert_redirect_to(website("/"))
        .assert_guest();

    Ok(())
}

#[laravel::test]
async fn guests_are_sent_to_accounts_with_their_destination(app: Application) {
    let response = app.get("/applications?status=applied").await;
    let location = response.header("location").expect("a redirect").to_owned();

    assert!(location.starts_with(&accounts("/authorize?return=")), "{location}");
    assert!(
        location.contains("app.careerdocket.test%2Fapplications%3Fstatus%3Dapplied"),
        "{location}"
    );
}

#[laravel::test]
async fn inertia_visits_from_guests_leave_the_app_with_a_full_page_load(app: Application) {
    let version = asset_version(&app).await;
    let response = app
        .get("/applications")
        .header("x-inertia", "true")
        .header("x-inertia-version", &version)
        .await;

    response.assert_status(409);
    assert!(
        response
            .header("x-inertia-location")
            .is_some_and(|location| location.starts_with(&accounts("/authorize")))
    );
}

#[laravel::test]
async fn unverified_users_must_verify_their_email(app: Application) -> laravel::Result<()> {
    let user = User::factory().unverified().create().await?;

    app.get("/applications")
        .acting_as(&user)
        .await
        .assert_redirect_to(accounts("/verify-email"));

    Ok(())
}

#[laravel::test]
async fn users_can_reset_their_password_on_accounts(app: Application) -> laravel::Result<()> {
    let mail = mail::fake();
    let user = User::factory().create().await?;

    app.post(accounts("/forgot-password"))
        .form([("email", user.email.as_str())])
        .await
        .assert_redirect();

    let emails = mail.queued::<ResetPasswordEmail>();
    let token = emails[0].mailable().token.clone();

    app.post(accounts("/reset-password"))
        .form([
            ("token", token.as_str()),
            ("email", user.email.as_str()),
            ("password", "a brand new passphrase 7"),
            ("password_confirmation", "a brand new passphrase 7"),
        ])
        .await
        .assert_redirect_to(accounts("/login"));

    app.post(accounts("/login"))
        .form([("email", user.email.as_str()), ("password", "a brand new passphrase 7")])
        .await
        .assert_authenticated_as(&user);

    Ok(())
}

#[laravel::test]
async fn password_reset_links_point_to_accounts(app: Application) -> laravel::Result<()> {
    let mail = mail::fake();
    let user = User::factory().create().await?;

    app.post(accounts("/forgot-password"))
        .form([("email", user.email.as_str())])
        .await
        .assert_redirect();

    let url = mail.queued::<ResetPasswordEmail>()[0].mailable().url.clone();
    assert!(url.starts_with(&accounts("/reset-password/")), "{url}");

    Ok(())
}

#[laravel::test]
async fn users_can_change_their_password_on_accounts(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.put(accounts("/settings/password"))
        .acting_as(&user)
        .from(&accounts("/settings/password"))
        .form([
            ("current_password", "password"),
            ("password", "another passphrase 99"),
            ("password_confirmation", "another passphrase 99"),
        ])
        .await
        .assert_redirect_to(accounts("/settings/password"));

    let user = User::find_or_fail(user.id).await?;
    assert!(laravel::hash::check("another passphrase 99", &user.password).await);

    Ok(())
}

/// The Inertia asset version a browser would send, read from a rendered page...
async fn asset_version(app: &Application) -> String {
    let html = app.get(accounts("/login")).await.text();
    let start =
        html.find(r#"type="application/json">"#).expect("an Inertia page") + r#"type="application/json">"#.len();
    let end = start + html[start..].find("</script>").expect("the end of the page data");
    let page: serde_json::Value = serde_json::from_str(&html[start..end]).expect("page data is JSON");

    page["version"].as_str().unwrap_or_default().to_owned()
}
