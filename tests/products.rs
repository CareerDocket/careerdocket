//! Product boundaries, cross-product sign-in and its security properties.
mod support;

use app::models::User;
use laravel::model::create;
use laravel::testing::prelude::*;

use support::{accounts, admin, app as app_url, location, urlencode, website};

#[laravel::test]
async fn private_routes_exist_only_on_their_product_host(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    for path in ["/dashboard", "/applications", "/reports/view", "/preferences"] {
        for host in [
            website(path),
            accounts(path),
            admin(path),
            format!("http://jobs.careerdocket.test{path}"),
        ] {
            app.get(&host).acting_as(&user).await.assert_not_found();
        }
    }
    for path in ["/settings/profile", "/settings/export", "/login"] {
        app.get(app_url(path)).acting_as(&user).await.assert_not_found();
        app.get(website(path)).acting_as(&user).await.assert_not_found();
    }
    for path in ["/users"] {
        app.get(app_url(path)).acting_as(&user).await.assert_not_found();
        app.get(accounts(path)).acting_as(&user).await.assert_not_found();
    }

    Ok(())
}

#[laravel::test]
async fn unknown_and_reserved_hosts_serve_nothing(app: Application) {
    for url in [
        "http://evil.test/",
        "http://agency.careerdocket.test/",
        "http://jobs.careerdocket.test/",
        "http://employers.careerdocket.test/",
        "http://api.careerdocket.test/",
    ] {
        app.get(url).await.assert_not_found();
    }
}

/// Production checks hosts; this app never touches the database, so it skips `refresh_database`...
fn production() -> Application {
    app::configure()
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .with_envs([
            ("APP_ENV", "production"),
            ("APP_DEBUG", "false"),
            ("APP_URL", "http://careerdocket.test"),
            ("CAREERDOCKET_BASE_DOMAIN", "careerdocket.test"),
            ("CAREERDOCKET_OPERATOR_NAME", "CareerDocket Test Operator"),
            ("CAREERDOCKET_LEGAL_CONTACT", "legal@example.test"),
            ("SESSION_DRIVER", "memory"),
            ("CACHE_STORE", "memory"),
        ])
        .create()
}

#[laravel::test(app = production)]
async fn production_rejects_hosts_it_does_not_serve(app: Application) {
    app.get("http://evil.test/").await.assert_status(400);
    app.get("http://app.careerdocket.test.evil.test/")
        .await
        .assert_status(400);
    app.get(website("/")).await.assert_ok();
}

#[laravel::test]
async fn www_redirects_to_the_canonical_website(app: Application) {
    app.get("http://www.careerdocket.test/about?ref=footer")
        .await
        .assert_status(301)
        .assert_redirect_to(website("/about?ref=footer"));
}

#[laravel::test]
async fn session_cookies_are_host_only(app: Application) -> laravel::Result<()> {
    let user = create!(User::factory() { password: "correct horse 42" }).await?;

    let response = app
        .post(accounts("/login"))
        .form([("email", user.email.as_str()), ("password", "correct horse 42")])
        .await;
    let cookies = response.header("set-cookie").unwrap_or_default().to_ascii_lowercase();

    assert!(!cookies.contains("domain="), "{cookies}");

    Ok(())
}

#[test]
#[should_panic(expected = "SESSION_DOMAIN")]
fn shared_session_cookies_are_refused_at_startup() {
    let _app = app::testing::configure()
        .with_env("SESSION_DOMAIN", ".careerdocket.test")
        .create();
}

#[test]
#[should_panic(expected = "domain configuration is invalid")]
fn invalid_domain_configuration_fails_at_startup() {
    let _app = app::testing::configure()
        .with_env("CAREERDOCKET_APP_HOST", "https://app.careerdocket.test")
        .create();
}

/// Signs in on Accounts and returns the URL of the App callback the authorization step issued.
async fn authorize(app: &Application, user: &User, destination: &str) -> laravel::testing::TestResponse {
    app.get(accounts(&format!("/authorize?return={}", urlencode(destination))))
        .acting_as(user)
        .with_session(serde_json::json!({ "auth.family": "family-for-tests" }))
        .await
}

#[laravel::test]
async fn accounts_hands_a_signed_in_user_to_the_app(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    support::accept_terms(&user).await?;

    let callback = location(&authorize(&app, &user, &app_url("/applications?status=applied")).await);
    assert!(callback.starts_with(&app_url("/auth/callback?code=")), "{callback}");
    assert!(
        !callback.contains("applications"),
        "the destination stays on the server"
    );
    assert!(
        !callback.contains(&user.id.to_string()),
        "no identifiers or session data in the URL"
    );

    app.get(&callback)
        .await
        .assert_redirect_to(app_url("/applications?status=applied"))
        .assert_authenticated_as(&user)
        .assert_session_has("auth.family", "family-for-tests");

    Ok(())
}

#[laravel::test]
async fn grants_are_single_use(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    support::accept_terms(&user).await?;
    let callback = location(&authorize(&app, &user, &app_url("/dashboard")).await);

    app.get(&callback).await.assert_authenticated_as(&user);

    let replay = app.get(&callback).await;
    replay.assert_guest();
    replay.assert_redirect_to(website("/"));

    Ok(())
}

#[laravel::test]
async fn grants_expire_after_a_minute(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    support::accept_terms(&user).await?;
    let callback = location(&authorize(&app, &user, &app_url("/dashboard")).await);

    app.travel(2.minutes());

    app.get(&callback).await.assert_guest();

    Ok(())
}

#[laravel::test]
async fn an_app_grant_does_not_open_administration(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    support::accept_terms(&user).await?;
    user.grant_administrator().await?;
    let callback = location(&authorize(&app, &user, &app_url("/dashboard")).await);
    let code = callback.split("code=").nth(1).expect("a code");

    app.get(admin(&format!("/auth/callback?code={code}")))
        .await
        .assert_guest();
    app.get(&callback).await.assert_guest();

    Ok(())
}

#[laravel::test]
async fn forged_or_malformed_codes_are_rejected(app: Application) {
    for code in ["", "abc", &"A".repeat(64), "../../etc/passwd"] {
        app.get(app_url(&format!("/auth/callback?code={}", urlencode(code))))
            .await
            .assert_guest();
    }
}

#[laravel::test]
async fn return_destinations_outside_our_products_fall_back_to_the_dashboard(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    support::accept_terms(&user).await?;

    for destination in [
        "https://evil.test/phish",
        "http://app.careerdocket.test@evil.test/",
        "http://app.careerdocket.test.evil.test/",
        "//evil.test/",
        "http://app.careerdocket.test//evil.test",
        "javascript:alert(1)",
        "/dashboard",
        "http://agency.careerdocket.test/",
    ] {
        let callback = location(&authorize(&app, &user, destination).await);
        assert!(
            callback.starts_with(&app_url("/auth/callback?code=")),
            "{destination} -> {callback}"
        );

        app.get(&callback).await.assert_redirect_to(app_url("/dashboard"));
    }

    Ok(())
}

#[laravel::test]
async fn accounts_and_website_destinations_need_no_grant(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    authorize(&app, &user, &accounts("/settings/profile"))
        .await
        .assert_redirect_to(accounts("/settings/profile"));
    authorize(&app, &user, &website("/"))
        .await
        .assert_redirect_to(website("/"));

    Ok(())
}

#[laravel::test]
async fn unverified_users_verify_before_entering_the_app(app: Application) -> laravel::Result<()> {
    let user = User::factory().unverified().create().await?;

    authorize(&app, &user, &app_url("/dashboard"))
        .await
        .assert_redirect_to(accounts("/verify-email"));

    Ok(())
}

#[laravel::test]
async fn suspended_users_cannot_redeem_grants(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    support::accept_terms(&user).await?;
    let callback = location(&authorize(&app, &user, &app_url("/dashboard")).await);
    let mut user = user;
    laravel::model::update!(user {
        suspended_at: laravel::now()
    })
    .await?;

    app.get(&callback).await.assert_forbidden().assert_guest();

    Ok(())
}

#[laravel::test]
async fn administration_requires_the_role(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    authorize(&app, &user, &admin("/")).await.assert_forbidden();

    Ok(())
}

#[laravel::test]
async fn administration_requires_a_recent_password_confirmation(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    user.grant_administrator().await?;

    let response = authorize(&app, &user, &admin("/users")).await;
    assert!(location(&response).starts_with(&accounts("/confirm-password?return=")));

    let confirmed = app
        .post(accounts("/confirm-password"))
        .acting_as(&user)
        .form([("password", "password"), ("return", admin("/users").as_str())])
        .await;
    let next = location(&confirmed);
    assert!(next.starts_with(&accounts("/authorize?return=")), "{next}");

    let callback = location(
        &app.get(&next)
            .acting_as(&user)
            .with_session(serde_json::json!({
                "auth.family": "family-for-tests",
                "auth.password_confirmed_at": laravel::now().timestamp().as_second(),
            }))
            .await,
    );
    assert!(callback.starts_with(&admin("/auth/callback?code=")), "{callback}");

    app.get(&callback)
        .await
        .assert_redirect_to(admin("/users"))
        .assert_authenticated_as(&user);

    Ok(())
}

#[laravel::test]
async fn an_admin_callback_never_replaces_an_existing_session(app: Application) -> laravel::Result<()> {
    let original = User::factory().create().await?;
    original.grant_administrator().await?;
    let successor = User::factory().create().await?;
    successor.grant_administrator().await?;
    app.freeze_second();
    let destination = admin("/users");
    let response = app
        .get(accounts(&format!("/authorize?return={}", urlencode(&destination))))
        .acting_as(&original)
        .with_session(serde_json::json!({
            "auth.family": "original-family",
            "auth.password_confirmed_at": laravel::now().timestamp().as_second(),
        }))
        .await;
    let callback = location(&response);
    assert!(callback.starts_with(&admin("/auth/callback?code=")));

    let successor_callback = location(
        &app.get(accounts(&format!("/authorize?return={}", urlencode(&destination))))
            .acting_as(&successor)
            .with_session(serde_json::json!({
                "auth.family": "newer-admin-family",
                "auth.password_confirmed_at": laravel::now().timestamp().as_second(),
            }))
            .await,
    );
    let session = app.get(&successor_callback).await;
    session.assert_authenticated_as(&successor);
    let authorized_at = laravel::now().timestamp().as_second();
    app.travel(1.seconds());

    for _ in 0..2 {
        app.get(&callback)
            .with_cookies_from(&session)
            .await
            .assert_redirect_to(website("/"))
            .assert_authenticated_as(&successor)
            .assert_session_has("auth.family", "newer-admin-family")
            .assert_session_has("auth.authorized_at", authorized_at);
    }

    Ok(())
}

#[laravel::test]
async fn a_fresh_matching_admin_grant_renews_authorization_without_replacing_the_session(
    app: Application,
) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    user.grant_administrator().await?;
    app.freeze_second();
    let destination = admin("/users");
    let authorize_url = accounts(&format!("/authorize?return={}", urlencode(&destination)));
    let accounts_session = serde_json::json!({
        "auth.family": "admin-family",
        "auth.password_confirmed_at": laravel::now().timestamp().as_second(),
    });

    let first_callback = location(
        &app.get(&authorize_url)
            .acting_as(&user)
            .with_session(accounts_session.clone())
            .await,
    );
    let session = app.get(&first_callback).await;
    session.assert_authenticated_as(&user);

    let fresh_callback = location(
        &app.get(&authorize_url)
            .acting_as(&user)
            .with_session(accounts_session)
            .await,
    );
    app.travel(1.seconds());
    let authorized_at = laravel::now().timestamp().as_second();

    let renewed = app
        .get(&fresh_callback)
        .with_cookies_from(&session)
        .with_session(serde_json::json!({
            "auth.authorized_at": authorized_at - 9 * 3600,
            "test.session_marker": "preserved",
        }))
        .await;
    renewed
        .assert_redirect_to(&destination)
        .assert_authenticated_as(&user)
        .assert_session_has("auth.family", "admin-family")
        .assert_session_has("auth.authorized_at", authorized_at)
        .assert_session_has("test.session_marker", "preserved");

    app.get(&destination)
        .with_cookies_from(&renewed)
        .await
        .assert_ok()
        .assert_authenticated_as(&user);

    app.travel(1.seconds());
    app.get(&fresh_callback)
        .with_cookies_from(&renewed)
        .await
        .assert_redirect_to(website("/"))
        .assert_authenticated_as(&user)
        .assert_session_has("auth.authorized_at", authorized_at);

    Ok(())
}

#[laravel::test]
async fn refused_admin_callbacks_do_not_restart_an_expired_admin_sign_in(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    user.grant_administrator().await?;
    let callback = location(
        &app.get(accounts(&format!("/authorize?return={}", urlencode(&admin("/users")))))
            .acting_as(&user)
            .with_session(serde_json::json!({
                "auth.family": "admin-family",
                "auth.password_confirmed_at": laravel::now().timestamp().as_second(),
            }))
            .await,
    );
    let session = app.get(&callback).await;
    session.assert_authenticated_as(&user);

    // Keep an authenticated session but simulate an expired Admin authorization.
    let expired_at = laravel::now().timestamp().as_second() - 9 * 3600;
    let refused = app
        .get(&callback)
        .with_cookies_from(&session)
        .with_session(serde_json::json!({ "auth.authorized_at": expired_at }))
        .await;
    refused
        .assert_redirect_to(website("/"))
        .assert_authenticated_as(&user)
        .assert_session_has("auth.family", "admin-family")
        .assert_session_has("auth.authorized_at", expired_at);

    app.get(location(&refused)).await.assert_ok();

    Ok(())
}

#[laravel::test]
async fn signing_out_revokes_pending_grants(app: Application) -> laravel::Result<()> {
    let user = User::factory().accepted_terms().create().await?;
    let callback = location(&authorize(&app, &user, &app_url("/applications")).await);

    app.post(accounts("/logout"))
        .acting_as(&user)
        .with_session(serde_json::json!({ "auth.family": "family-for-tests" }))
        .await
        .assert_guest();

    app.get(&callback).await.assert_redirect_to(website("/")).assert_guest();

    Ok(())
}

#[laravel::test]
async fn wrong_passwords_do_not_confirm(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.post(accounts("/confirm-password"))
        .acting_as(&user)
        .from(&accounts("/confirm-password"))
        .form([("password", "not it")])
        .await
        .assert_redirect_back_with_errors(&["password"]);

    Ok(())
}

#[laravel::test]
async fn stale_administration_sessions_sign_in_again(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    user.grant_administrator().await?;

    let response = app.get(admin("/")).acting_as(&user).await;
    assert!(location(&response).starts_with(&accounts("/authorize?return=")));
    response.assert_guest();

    app.get(admin("/"))
        .acting_as(&user)
        .with_session(support::admin_session())
        .await
        .assert_ok();

    Ok(())
}

#[laravel::test]
async fn signing_out_anywhere_signs_out_every_product(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let family = serde_json::json!({ "auth.family": "shared-family" });

    app.post("/logout")
        .acting_as(&user)
        .with_session(family.clone())
        .await
        .assert_redirect_to(website("/"))
        .assert_guest();

    // A session on another host in the same sign-in ends on its next request...
    app.get(accounts("/settings/profile"))
        .acting_as(&user)
        .with_session(family)
        .await
        .assert_redirect_to(accounts("/login"))
        .assert_guest();

    // Sessions from other sign-ins are untouched...
    app.get(accounts("/settings/profile"))
        .acting_as(&user)
        .with_session(serde_json::json!({ "auth.family": "another-device" }))
        .await
        .assert_ok();

    Ok(())
}

#[laravel::test]
async fn shared_links_never_offer_administration_to_other_users(app: Application) -> laravel::Result<()> {
    let user = User::factory().accepted_terms().create().await?;

    app.get("/dashboard")
        .acting_as(&user)
        .await
        .assert_inertia()
        .equals("product", "app")
        .equals("links.account.profile", accounts("/settings/profile"))
        .equals("links.logout", app_url("/logout"))
        .missing("links.admin");

    let administrator = User::factory().accepted_terms().create().await?;
    administrator.grant_administrator().await?;

    app.get("/dashboard")
        .acting_as(&administrator)
        .await
        .assert_inertia()
        .equals("links.admin", admin(""));

    Ok(())
}
