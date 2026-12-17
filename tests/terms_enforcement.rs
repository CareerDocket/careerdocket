//! The App requires the Terms in effect now on every request and at every sign-in, not only when
//! Accounts issues a hand-off (ADR 0009).
mod support;

use app::models::{AcceptanceContext, TermsAcceptance, User};
use laravel::model::{create, update};
use laravel::testing::prelude::*;

use support::{accounts, app as app_url, location, urlencode, website};

fn review(destination: &str, account: &User) -> String {
    app_url(&format!(
        "/terms-acceptances/create?return={}&account={}",
        urlencode(destination),
        account.id
    ))
}

fn accounts_review(destination: &str, account: &User) -> String {
    accounts(&format!(
        "/terms-acceptances/create?return={}&account={}",
        urlencode(destination),
        account.id
    ))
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
        .assert_redirect_to(review(&app_url("/applications?status=applied"), &user));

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
        .assert_redirect_to(review(&app_url("/dashboard"), &user));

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
        .assert_redirect_to(review(&app_url("/dashboard"), &user));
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
        let response = app.get(app_url(path)).acting_as(&user).await;
        assert!(
            location(&response).starts_with(&app_url("/terms-acceptances/create?return=")),
            "{path} -> {}",
            location(&response)
        );
    }

    app.post(app_url("/campaigns"))
        .acting_as(&user)
        .form([("name", "Spring search"), ("starts_on", "2027-01-04")])
        .await
        .assert_redirect_to(review(&app_url("/"), &user));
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
        .assert_redirect_to(accounts_review(&app_url("/applications"), &user))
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
        .assert_redirect_to(review(&app_url("/dashboard"), &user));

    Ok(())
}

#[laravel::test]
async fn the_review_page_does_not_loop_back_to_the_app(app: Application) -> laravel::Result<()> {
    let user = User::factory().accepted_terms().create().await?;
    let destination = app_url("/applications?status=applied");
    app.freeze_second();
    let signed_in = signed_in(&app, &user, "existing-app-family").await;
    let authorized_at = laravel::now().timestamp().as_second();
    app.travel(1.minutes());
    activate_new_documents_for(&user).await?;

    let review_url = location(&app.get(&destination).with_cookies_from(&signed_in).await);
    let page = app.get(&review_url).with_cookies_from(&signed_in).await;
    page.assert_ok()
        .assert_inertia()
        .component("app/TermsReview")
        .equals("boundTo", user.id.to_string())
        .equals("continueTo", destination.as_str());

    let accepted = app
        .post(app_url("/terms-acceptances"))
        .with_cookies_from(&signed_in)
        .form([
            ("terms", "1"),
            ("terms_version", app::legal::TERMS.version),
            ("privacy_policy_version", app::legal::PRIVACY.version),
            ("return", destination.as_str()),
            ("account", user.id.to_string().as_str()),
        ])
        .await;
    accepted
        .assert_redirect_to(&destination)
        .assert_authenticated_as(&user)
        .assert_session_has("auth.family", "existing-app-family")
        .assert_session_has("auth.authorized_at", authorized_at);
    assert!(TermsAcceptance::is_current(&user).await?);

    app.get(&destination)
        .with_cookies_from(&signed_in)
        .await
        .assert_ok()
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
        .form([("password", "password"), ("confirmation", "DELETE")])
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
        .assert_redirect_to(review(&app_url("/dashboard"), &other));

    Ok(())
}

#[laravel::test]
async fn a_review_started_in_the_app_is_bound_to_that_account(app: Application) -> laravel::Result<()> {
    let original = User::factory().accepted_terms().create().await?;
    let successor = User::factory().accepted_terms().create().await?;
    let destination = app_url("/dashboard");
    let review_page = review(&destination, &original);
    let original_id = original.id.to_string();
    let old_session = signed_in(&app, &original, "original-family").await;
    let new_session = signed_in(&app, &successor, "successor-family").await;
    activate_new_documents_for(&original).await?;
    activate_new_documents_for(&successor).await?;

    app.get(&destination)
        .with_cookies_from(&old_session)
        .await
        .assert_redirect_to(&review_page);

    app.get(&review_page)
        .with_cookies_from(&new_session)
        .await
        .assert_ok()
        .assert_inertia()
        .component("app/TermsReview")
        .equals("account", successor.email.as_str())
        .equals("anotherAccount", true)
        .equals("boundTo", serde_json::Value::Null);

    app.post(app_url("/terms-acceptances"))
        .with_cookies_from(&new_session)
        .form([
            ("terms", "1"),
            ("terms_version", app::legal::TERMS.version),
            ("privacy_policy_version", app::legal::PRIVACY.version),
            ("return", destination.as_str()),
            ("account", original_id.as_str()),
        ])
        .await
        .assert_redirect_to(&review_page)
        .assert_authenticated_as(&successor);
    assert_eq!(TermsAcceptance::query().count().await?, 2);
    assert!(!TermsAcceptance::is_current(&original).await?);
    assert!(!TermsAcceptance::is_current(&successor).await?);

    // The original App account can review without ever visiting Accounts.
    app.get(&review_page)
        .with_cookies_from(&old_session)
        .await
        .assert_ok()
        .assert_inertia()
        .equals("account", original.email.as_str())
        .equals("anotherAccount", false)
        .equals("boundTo", original_id.as_str());
    app.post(app_url("/terms-acceptances"))
        .with_cookies_from(&old_session)
        .form([
            ("terms", "1"),
            ("terms_version", app::legal::TERMS.version),
            ("privacy_policy_version", app::legal::PRIVACY.version),
            ("return", destination.as_str()),
            ("account", original_id.as_str()),
        ])
        .await
        .assert_redirect_to(&destination)
        .assert_authenticated_as(&original);
    assert!(TermsAcceptance::is_current(&original).await?);
    assert!(!TermsAcceptance::is_current(&successor).await?);

    Ok(())
}

#[laravel::test]
async fn continuing_after_review_needs_the_same_account(app: Application) -> laravel::Result<()> {
    let reviewed = User::factory().accepted_terms().create().await?;
    let signed_in_since = User::factory().accepted_terms().create().await?;
    let destination = app_url("/dashboard");
    let continuation = accounts(&format!(
        "/authorize?return={}&account={}",
        urlencode(&destination),
        reviewed.id
    ));

    let review_page = accounts_review(&destination, &reviewed);
    app.get(&review_page)
        .acting_as(&reviewed)
        .await
        .assert_inertia()
        .equals("continueTo", &continuation);

    let accepted = app
        .post(accounts("/terms-acceptances"))
        .acting_as(&reviewed)
        .form([
            ("terms", "1"),
            ("terms_version", app::legal::TERMS.version),
            ("privacy_policy_version", app::legal::PRIVACY.version),
            ("return", destination.as_str()),
            ("account", reviewed.id.to_string().as_str()),
        ])
        .await;
    accepted.assert_redirect_to(&continuation);
    let continuation = location(&accepted);

    // Another account signed in to Accounts between the review and the hand-off: no grant.
    app.get(&continuation)
        .acting_as(&signed_in_since)
        .with_session(serde_json::json!({ "auth.family": "family-for-tests" }))
        .await
        .assert_redirect_to(&review_page);

    app.get(&review_page)
        .acting_as(&signed_in_since)
        .await
        .assert_inertia()
        .equals("anotherAccount", true)
        .equals("boundTo", serde_json::Value::Null);

    let response = app
        .get(&continuation)
        .acting_as(&reviewed)
        .with_session(serde_json::json!({ "auth.family": "family-for-tests" }))
        .await;
    assert!(
        location(&response).starts_with(&app_url("/auth/callback")),
        "{}",
        location(&response)
    );

    Ok(())
}

#[laravel::test]
async fn a_review_opened_in_accounts_is_bound_to_the_account_shown(app: Application) -> laravel::Result<()> {
    let shown = User::factory().create().await?;
    let signed_in_since = User::factory().create().await?;
    let shown_id = shown.id.to_string();

    app.get(accounts("/terms-acceptances/create"))
        .acting_as(&shown)
        .await
        .assert_ok()
        .assert_inertia()
        .equals("anotherAccount", false)
        .equals("boundTo", shown_id.as_str());

    app.post(accounts("/terms-acceptances"))
        .acting_as(&signed_in_since)
        .form([
            ("terms", "1"),
            ("terms_version", app::legal::TERMS.version),
            ("privacy_policy_version", app::legal::PRIVACY.version),
            ("account", shown_id.as_str()),
        ])
        .await
        .assert_redirect_to(accounts(&format!("/terms-acceptances/create?account={shown_id}")));
    assert_eq!(TermsAcceptance::query().count().await?, 0);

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
async fn an_app_review_requires_sign_in_and_cannot_return_to_another_host(app: Application) -> laravel::Result<()> {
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
        .equals("returnTo", serde_json::Value::Null)
        .equals("continueTo", app_url("/dashboard"));

    assert!(!TermsAcceptance::is_current(&user).await?);

    Ok(())
}
