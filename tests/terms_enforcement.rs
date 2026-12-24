//! The App requires the Terms in effect now on every request and at every sign-in, not only when
//! Accounts issues a hand-off (ADR 0009).
mod support;

use app::models::{AcceptanceContext, TermsAcceptance, User};
use laravel::model::{create, update};
use laravel::testing::prelude::*;

use support::{accounts, app as app_url, location, urlencode, website};

fn review() -> String {
    app_url("/terms-acceptances/create")
}

fn accounts_review() -> String {
    accounts("/terms-acceptances/create")
}

fn acceptance_form(account: &User) -> Vec<(&'static str, String)> {
    vec![
        ("terms", "1".to_owned()),
        ("terms_version", app::legal::TERMS.version.to_owned()),
        ("privacy_policy_version", app::legal::PRIVACY.version.to_owned()),
        ("account", account.id.to_string()),
    ]
}

/// What a deployment that makes new documents active looks like to an account that accepted the previous ones: its
/// rows stay as they were, and none of them matches the versions in effect now.
async fn activate_new_documents_for(user: &User) -> laravel::Result<()> {
    let rows = TermsAcceptance::query()
        .filter(TermsAcceptance::user_id.eq(user.id))
        .get()
        .await?;
    for mut row in rows {
        update!(row {
            terms_version: "2000-01-01"
        })
        .await?;
    }

    Ok(())
}

async fn issue_grant(app: &Application, user: &User, destination: &str, remember: bool) -> String {
    issue_grant_in_family(app, user, destination, remember, "family-for-tests").await
}

async fn issue_grant_in_family(
    app: &Application,
    user: &User,
    destination: &str,
    remember: bool,
    family: &str,
) -> String {
    let response = app
        .get(accounts(&format!("/authorize?return={}", urlencode(destination))))
        .acting_as(user)
        .with_session(serde_json::json!({ "auth.family": family, "auth.remember": remember }))
        .await;

    location(&response)
}

async fn signed_in(app: &Application, user: &User, family: &str) -> laravel::testing::TestResponse {
    let callback = issue_grant_in_family(app, user, &app_url("/dashboard"), false, family).await;
    let response = app.get(&callback).await;
    response.assert_authenticated_as(user);
    response
}

#[laravel::test]
async fn accounts_that_accepted_the_current_documents_use_the_app(app: Application) -> laravel::Result<()> {
    let user = User::factory().accepted_terms().create().await?;

    app.get(app_url("/dashboard")).acting_as(&user).await.assert_ok();

    Ok(())
}

#[laravel::test]
async fn existing_sessions_without_acceptance_are_sent_to_review(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.get(app_url("/applications?status=applied"))
        .acting_as(&user)
        .await
        .assert_redirect_to(review());

    Ok(())
}

#[laravel::test]
async fn outdated_acceptances_do_not_satisfy_the_requirement(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    create!(TermsAcceptance {
        user: &user,
        terms_version: "2000-01-01",
        privacy_policy_version: app::legal::PRIVACY.version,
        context: AcceptanceContext::Registration,
        accepted_at: laravel::now(),
    })
    .await?;

    app.get(app_url("/dashboard"))
        .acting_as(&user)
        .await
        .assert_redirect_to(review());

    Ok(())
}

#[laravel::test]
async fn new_documents_apply_to_a_session_that_is_already_open(app: Application) -> laravel::Result<()> {
    let user = User::factory().accepted_terms().create().await?;
    app.get(app_url("/dashboard")).acting_as(&user).await.assert_ok();

    activate_new_documents_for(&user).await?;

    app.get(app_url("/dashboard"))
        .acting_as(&user)
        .await
        .assert_redirect_to(review());
    assert_eq!(
        TermsAcceptance::query()
            .filter(TermsAcceptance::user_id.eq(user.id))
            .count()
            .await?,
        1,
        "nothing is accepted on the user's behalf, and the earlier acceptance is kept"
    );

    Ok(())
}

#[laravel::test]
async fn every_protected_app_route_requires_acceptance(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    for path in [
        "/",
        "/dashboard",
        "/campaigns",
        "/applications",
        "/applications/export?format=csv",
        "/reports",
        "/preferences",
    ] {
        app.get(app_url(path))
            .acting_as(&user)
            .await
            .assert_redirect_to(review());
    }

    app.post(app_url("/campaigns"))
        .acting_as(&user)
        .form([("name", "Spring search"), ("starts_on", "2027-01-04")])
        .await
        .assert_redirect_to(review());
    assert_eq!(app::models::Campaign::query().count().await?, 0);

    Ok(())
}

#[laravel::test]
async fn grants_issued_before_new_documents_do_not_start_a_session(app: Application) -> laravel::Result<()> {
    let user = User::factory().accepted_terms().create().await?;
    let callback = issue_grant(&app, &user, &app_url("/applications"), false).await;
    assert!(callback.starts_with(&app_url("/auth/callback?code=")), "{callback}");

    activate_new_documents_for(&user).await?;

    app.get(&callback)
        .await
        .assert_redirect_to(accounts_review())
        .assert_guest();
    // The grant was spent; replaying it starts nothing either.
    app.get(&callback).await.assert_guest();

    Ok(())
}

#[laravel::test]
async fn remembered_sign_ins_require_the_current_documents(app: Application) -> laravel::Result<()> {
    let user = User::factory().accepted_terms().create().await?;
    let callback = issue_grant(&app, &user, &app_url("/dashboard"), true).await;
    let signed_in = app.get(&callback).await;
    signed_in.assert_authenticated_as(&user);

    // Past the session lifetime only the remember-me cookie can sign the user in.
    app.travel(3.hours());
    app.get(app_url("/dashboard"))
        .with_cookies_from(&signed_in)
        .await
        .assert_ok()
        .assert_authenticated_as(&user);

    activate_new_documents_for(&user).await?;

    app.get(app_url("/dashboard"))
        .with_cookies_from(&signed_in)
        .await
        .assert_redirect_to(review());

    Ok(())
}

#[laravel::test]
async fn accepting_in_the_app_continues_to_the_dashboard_in_the_same_session(app: Application) -> laravel::Result<()> {
    let user = User::factory().accepted_terms().create().await?;
    let destination = app_url("/applications?status=applied");
    app.freeze_second();
    let signed_in = signed_in(&app, &user, "existing-app-family").await;
    let authorized_at = laravel::now().timestamp().as_second();
    app.travel(1.minutes());
    activate_new_documents_for(&user).await?;

    let review_url = location(&app.get(&destination).with_cookies_from(&signed_in).await);
    assert_eq!(
        review_url,
        review(),
        "the requested page isn't carried through the review"
    );
    app.get(&review_url)
        .with_cookies_from(&signed_in)
        .await
        .assert_ok()
        .assert_inertia()
        .component("app/TermsReview")
        .equals("account", user.id.to_string())
        .equals("continueTo", app_url("/dashboard"));

    app.post(app_url("/terms-acceptances"))
        .with_cookies_from(&signed_in)
        .form(acceptance_form(&user))
        .await
        .assert_redirect_to(app_url("/dashboard"))
        .assert_authenticated_as(&user)
        .assert_session_has("auth.family", "existing-app-family")
        .assert_session_has("auth.authorized_at", authorized_at);
    assert!(TermsAcceptance::is_current(&user).await?);

    // The user can reopen the page they wanted.
    app.get(&destination)
        .with_cookies_from(&signed_in)
        .await
        .assert_ok()
        .assert_authenticated_as(&user);

    Ok(())
}

#[laravel::test]
async fn accepting_never_starts_a_download(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    // An export requested before accepting isn't remembered.
    app.get(app_url("/applications/export?format=csv"))
        .acting_as(&user)
        .await
        .assert_redirect_to(review());

    for (post, continuation) in [
        (app_url("/terms-acceptances"), app_url("/dashboard")),
        (accounts("/terms-acceptances"), accounts("/authorize")),
    ] {
        for download in [accounts("/settings/export"), app_url("/applications/export?format=csv")] {
            let mut form = acceptance_form(&user);
            form.push(("return", download));
            app.post(&post)
                .acting_as(&user)
                .form(form)
                .await
                .assert_redirect_to(&continuation);
        }
    }

    let response = app
        .get(accounts("/authorize"))
        .acting_as(&user)
        .with_session(serde_json::json!({ "auth.family": "family-for-tests" }))
        .await;
    let callback = location(&response);
    assert!(callback.starts_with(&app_url("/auth/callback?code=")), "{callback}");
    app.get(&callback)
        .await
        .assert_redirect_to(app_url("/dashboard"))
        .assert_authenticated_as(&user);

    Ok(())
}

#[laravel::test]
async fn declining_keeps_sign_out_export_deletion_and_the_documents(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    for path in ["/privacy", "/terms"] {
        app.get(website(path)).acting_as(&user).await.assert_ok();
    }
    app.get(accounts("/settings/account"))
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_inertia()
        .equals("auth.user.email", user.email.as_str())
        .equals("links.account.export", accounts("/settings/export"))
        .missing("links.applicationsCsv")
        .missing("links.applicationsXlsx");
    app.get(accounts("/settings/export")).acting_as(&user).await.assert_ok();
    app.post(app_url("/logout"))
        .acting_as(&user)
        .await
        .assert_redirect_to(website("/"))
        .assert_guest();
    app.delete(accounts("/settings/account"))
        .acting_as(&user)
        .form([
            ("password", "password"),
            ("confirmation", "DELETE"),
            ("account", user.id.to_string().as_str()),
        ])
        .await
        .assert_redirect_to(website("/"));
    app.assert_model_missing(&user).await;

    Ok(())
}

#[laravel::test]
async fn recovery_and_sign_in_need_no_acceptance(app: Application) {
    for path in ["/login", "/register", "/forgot-password"] {
        app.get(accounts(path)).await.assert_ok();
    }
}

#[laravel::test]
async fn suspended_accounts_are_signed_out_rather_than_asked_to_review(app: Application) -> laravel::Result<()> {
    let user = User::factory().suspended().create().await?;

    app.get(app_url("/dashboard"))
        .acting_as(&user)
        .await
        .assert_redirect_to(website("/"))
        .assert_guest();

    Ok(())
}

#[laravel::test]
async fn suspended_accounts_cannot_redeem_grants_even_after_accepting(app: Application) -> laravel::Result<()> {
    let user = User::factory().accepted_terms().create().await?;
    let callback = issue_grant(&app, &user, &app_url("/dashboard"), false).await;
    let mut user = user;
    update!(user {
        suspended_at: laravel::now()
    })
    .await?;

    app.get(&callback).await.assert_forbidden().assert_guest();

    Ok(())
}

#[laravel::test]
async fn one_accounts_acceptance_never_admits_another(app: Application) -> laravel::Result<()> {
    let accepted = User::factory().accepted_terms().create().await?;
    let other = User::factory().create().await?;

    app.get(app_url("/dashboard")).acting_as(&accepted).await.assert_ok();
    app.get(app_url("/dashboard"))
        .acting_as(&other)
        .await
        .assert_redirect_to(review());

    Ok(())
}

#[laravel::test]
async fn a_stale_app_review_form_cannot_accept_for_another_account(app: Application) -> laravel::Result<()> {
    let original = User::factory().accepted_terms().create().await?;
    let successor = User::factory().accepted_terms().create().await?;
    let old_session = signed_in(&app, &original, "original-family").await;
    let new_session = signed_in(&app, &successor, "successor-family").await;
    activate_new_documents_for(&original).await?;
    activate_new_documents_for(&successor).await?;

    // A form rendered for the original account, submitted after the successor signed in to the App.
    app.post(app_url("/terms-acceptances"))
        .with_cookies_from(&new_session)
        .from(&review())
        .form(acceptance_form(&original))
        .await
        .assert_redirect_back_with_errors(&["account"])
        .assert_authenticated_as(&successor);
    assert!(!TermsAcceptance::is_current(&original).await?);
    assert!(!TermsAcceptance::is_current(&successor).await?);

    // Reloaded, the page is for the account signed in now.
    app.get(review())
        .with_cookies_from(&new_session)
        .await
        .assert_inertia()
        .equals("account", successor.id.to_string());
    app.post(app_url("/terms-acceptances"))
        .with_cookies_from(&new_session)
        .form(acceptance_form(&successor))
        .await
        .assert_redirect_to(app_url("/dashboard"));
    assert!(TermsAcceptance::is_current(&successor).await?);
    assert!(!TermsAcceptance::is_current(&original).await?);

    app.post(app_url("/terms-acceptances"))
        .with_cookies_from(&old_session)
        .form(acceptance_form(&original))
        .await
        .assert_redirect_to(app_url("/dashboard"))
        .assert_authenticated_as(&original);
    assert!(TermsAcceptance::is_current(&original).await?);

    Ok(())
}

#[laravel::test]
async fn accepting_in_accounts_continues_through_an_ordinary_hand_off(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.get(accounts_review())
        .acting_as(&user)
        .await
        .assert_inertia()
        .component("accounts/TermsReview")
        .equals("account", user.id.to_string())
        .equals("continueTo", accounts("/authorize"));

    let accepted = app
        .post(accounts("/terms-acceptances"))
        .acting_as(&user)
        .form(acceptance_form(&user))
        .await;
    accepted.assert_redirect_to(accounts("/authorize"));

    let response = app
        .get(location(&accepted))
        .acting_as(&user)
        .with_session(serde_json::json!({ "auth.family": "family-for-tests" }))
        .await;
    let callback = location(&response);
    assert!(callback.starts_with(&app_url("/auth/callback?code=")), "{callback}");
    app.get(&callback)
        .await
        .assert_redirect_to(app_url("/dashboard"))
        .assert_authenticated_as(&user);

    Ok(())
}

#[laravel::test]
async fn a_stale_accounts_review_form_cannot_accept_for_another_account(app: Application) -> laravel::Result<()> {
    let shown = User::factory().create().await?;
    let signed_in_since = User::factory().create().await?;

    app.post(accounts("/terms-acceptances"))
        .acting_as(&signed_in_since)
        .from(&accounts_review())
        .form(acceptance_form(&shown))
        .await
        .assert_redirect_back_with_errors(&["account"]);
    assert_eq!(TermsAcceptance::query().count().await?, 0);

    Ok(())
}

#[laravel::test]
async fn an_existing_app_session_reviews_after_a_matching_grant(app: Application) -> laravel::Result<()> {
    let user = User::factory().accepted_terms().create().await?;
    let session = signed_in(&app, &user, "family-for-tests").await;
    let destination = app_url("/applications");
    let callback = issue_grant(&app, &user, &destination, false).await;
    activate_new_documents_for(&user).await?;

    let continued = app.get(&callback).with_cookies_from(&session).await;
    continued
        .assert_redirect_to(&destination)
        .assert_authenticated_as(&user);
    app.get(&destination)
        .with_cookies_from(&continued)
        .await
        .assert_redirect_to(review());

    Ok(())
}

#[laravel::test]
async fn a_spent_grant_keeps_the_current_product_session(app: Application) -> laravel::Result<()> {
    let original = User::factory().accepted_terms().create().await?;
    let successor = User::factory().accepted_terms().create().await?;
    let destination = app_url("/applications?status=applied");
    let callback = issue_grant(&app, &original, &destination, false).await;
    app.get(&callback).await.assert_authenticated_as(&original);

    // Neither the original destination nor Accounts can decide what happens to a newer App session.
    for user in [&original, &successor] {
        let session = signed_in(&app, user, "current-family").await;
        app.get(&callback)
            .with_cookies_from(&session)
            .await
            .assert_redirect_to(website("/"))
            .assert_authenticated_as(user)
            .assert_session_has("auth.family", "current-family");
    }

    app.get(&callback).await.assert_redirect_to(website("/")).assert_guest();

    Ok(())
}

#[laravel::test]
async fn an_expired_grant_does_not_recover_a_private_destination(app: Application) -> laravel::Result<()> {
    let user = User::factory().accepted_terms().create().await?;
    let session = signed_in(&app, &user, "current-family").await;
    let destination = app_url("/applications?status=applied");
    let callback = issue_grant(&app, &user, &destination, false).await;
    app.travel(2.minutes());

    app.get(&callback)
        .with_cookies_from(&session)
        .await
        .assert_redirect_to(website("/"))
        .assert_authenticated_as(&user);
    app.get(&callback).await.assert_redirect_to(website("/")).assert_guest();

    Ok(())
}

#[laravel::test]
async fn an_unknown_code_falls_back_without_a_destination(app: Application) {
    let code = "a".repeat(64);

    app.get(app_url(&format!("/auth/callback?code={code}")))
        .await
        .assert_redirect_to(website("/"))
        .assert_guest();
}

#[laravel::test]
async fn a_grant_first_used_after_expiry_cannot_recover_its_destination(app: Application) -> laravel::Result<()> {
    let user = User::factory().accepted_terms().create().await?;
    let destination = app_url("/applications?status=applied");
    let callback = issue_grant(&app, &user, &destination, false).await;
    app.travel(630.seconds());

    app.get(&callback).await.assert_redirect_to(website("/")).assert_guest();

    Ok(())
}

#[laravel::test]
async fn live_grants_do_not_replace_an_existing_product_session(app: Application) -> laravel::Result<()> {
    let original = User::factory().accepted_terms().create().await?;
    let successor = User::factory().accepted_terms().create().await?;
    let destination = app_url("/applications?status=applied");

    app.freeze_second();
    for user in [&original, &successor] {
        let callback = issue_grant(&app, &original, &destination, false).await;
        let session = signed_in(&app, user, "newer-family").await;
        let authorized_at = laravel::now().timestamp().as_second();
        app.travel(1.seconds());
        app.get(&callback)
            .with_cookies_from(&session)
            .await
            .assert_redirect_to(website("/"))
            .assert_authenticated_as(user)
            .assert_session_has("auth.family", "newer-family")
            .assert_session_has("auth.authorized_at", authorized_at);
    }

    let session = signed_in(&app, &original, "family-for-tests").await;
    let authorized_at = laravel::now().timestamp().as_second();
    app.travel(1.seconds());
    let callback = issue_grant(&app, &original, &destination, false).await;
    app.get(&callback)
        .with_cookies_from(&session)
        .await
        .assert_redirect_to(&destination)
        .assert_authenticated_as(&original)
        .assert_session_has("auth.authorized_at", authorized_at);

    Ok(())
}

#[laravel::test]
async fn a_review_requires_the_account_shown_on_the_form(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    for (post, page) in [
        (accounts("/terms-acceptances"), accounts("/terms-acceptances/create")),
        (app_url("/terms-acceptances"), app_url("/terms-acceptances/create")),
    ] {
        app.post(&post)
            .acting_as(&user)
            .from(&page)
            .form([
                ("terms", "1"),
                ("terms_version", app::legal::TERMS.version),
                ("privacy_policy_version", app::legal::PRIVACY.version),
            ])
            .await
            .assert_redirect_back_with_errors(&["account"]);
    }
    assert!(!TermsAcceptance::is_current(&user).await?);

    Ok(())
}

#[laravel::test]
async fn an_app_review_requires_sign_in_and_ignores_destinations(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    app.get(app_url("/terms-acceptances/create"))
        .await
        .assert_redirect_contains("/login")
        .assert_guest();
    app.post(app_url("/terms-acceptances"))
        .form([("terms", "1")])
        .await
        .assert_redirect_contains("/login")
        .assert_guest();

    app.get(app_url("/terms-acceptances/create?return=https://evil.test/"))
        .acting_as(&user)
        .await
        .assert_inertia()
        .missing("returnTo")
        .equals("continueTo", app_url("/dashboard"));

    assert!(!TermsAcceptance::is_current(&user).await?);

    Ok(())
}
