//! The App requires the Terms and Privacy Policy in effect now on every request and at every sign-in, not only when
//! Accounts issues a hand-off (ADR 0009).
mod support;

use app::models::{AcceptanceContext, TermsAcceptance, User};
use laravel::model::{create, update};
use laravel::testing::prelude::*;

use support::{accounts, app as app_url, location, urlencode, website};

fn review(destination: &str, account: &User) -> String {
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
    let response = app
        .get(accounts(&format!("/authorize?return={}", urlencode(destination))))
        .acting_as(user)
        .with_session(serde_json::json!({ "auth.family": "family-for-tests", "auth.remember": remember }))
        .await;

    location(&response)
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
            location(&response).starts_with(&accounts("/terms-acceptances/create?return=")),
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
        .assert_redirect_to(review(&app_url("/applications"), &user))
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
    let user = User::factory().create().await?;
    let review_url = location(&app.get(app_url("/dashboard")).acting_as(&user).await);

    app.get(&review_url)
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_inertia()
        .component("accounts/TermsReview");

    app.post(accounts("/terms-acceptances"))
        .acting_as(&user)
        .form([
            ("terms", "1"),
            ("terms_version", app::legal::TERMS.version),
            ("privacy_policy_version", app::legal::PRIVACY.version),
            ("return", app_url("/dashboard").as_str()),
        ])
        .await
        .assert_redirect_contains(&accounts("/authorize?return="));
    let callback = issue_grant(&app, &user, &app_url("/dashboard"), false).await;
    app.get(&callback)
        .await
        .assert_redirect_to(app_url("/dashboard"))
        .assert_authenticated_as(&user);
    app.get(app_url("/dashboard")).acting_as(&user).await.assert_ok();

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
        .assert_ok();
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
    let in_the_app = User::factory().create().await?;
    let in_accounts = User::factory().create().await?;
    let destination = app_url("/dashboard");
    let review_page = review(&destination, &in_the_app);

    app.get(&destination)
        .acting_as(&in_the_app)
        .await
        .assert_redirect_to(&review_page);

    // Signed in to Accounts as someone else: the page names that account and offers nothing to accept.
    app.get(&review_page)
        .acting_as(&in_accounts)
        .await
        .assert_ok()
        .assert_inertia()
        .component("accounts/TermsReview")
        .equals("account", in_accounts.email.as_str())
        .equals("anotherAccount", true)
        .equals("boundTo", serde_json::Value::Null);

    // A form submitted for the App's account while another is signed in records nothing for either.
    let in_the_app_id = in_the_app.id.to_string();
    app.post(accounts("/terms-acceptances"))
        .acting_as(&in_accounts)
        .form([
            ("terms", "1"),
            ("terms_version", app::legal::TERMS.version),
            ("privacy_policy_version", app::legal::PRIVACY.version),
            ("return", destination.as_str()),
            ("account", in_the_app_id.as_str()),
        ])
        .await
        .assert_redirect_to(&review_page);
    assert_eq!(TermsAcceptance::query().count().await?, 0);

    // The App's own account sees the form, bound to itself, and its acceptance continues to the App.
    app.get(&review_page)
        .acting_as(&in_the_app)
        .await
        .assert_ok()
        .assert_inertia()
        .equals("account", in_the_app.email.as_str())
        .equals("anotherAccount", false)
        .equals("boundTo", in_the_app_id.as_str());
    app.post(accounts("/terms-acceptances"))
        .acting_as(&in_the_app)
        .form([
            ("terms", "1"),
            ("terms_version", app::legal::TERMS.version),
            ("privacy_policy_version", app::legal::PRIVACY.version),
            ("return", destination.as_str()),
            ("account", in_the_app_id.as_str()),
        ])
        .await
        .assert_redirect_contains(&accounts("/authorize?return="));
    assert!(TermsAcceptance::is_current(&in_the_app).await?);
    assert!(!TermsAcceptance::is_current(&in_accounts).await?);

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

    // Another account signed in to Accounts between the review and the hand-off: no grant, back to the review page.
    app.get(&continuation)
        .acting_as(&signed_in_since)
        .with_session(serde_json::json!({ "auth.family": "family-for-tests" }))
        .await
        .assert_redirect_to(review(&destination, &reviewed));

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
async fn a_spent_grant_falls_back_to_the_same_destination_and_account(app: Application) -> laravel::Result<()> {
    let in_the_app = User::factory().accepted_terms().create().await?;
    let in_accounts = User::factory().accepted_terms().create().await?;
    let destination = app_url("/applications?status=applied");
    let callback = issue_grant(&app, &in_the_app, &destination, false).await;
    app.get(&callback).await;

    // Replaying the spent grant from the signed-in App goes back through Accounts to the same page, for the App's
    // account rather than whoever is signed in to Accounts now.
    let fallback = accounts(&format!(
        "/authorize?return={}&account={}",
        urlencode(&destination),
        in_the_app.id
    ));
    app.get(&callback)
        .acting_as(&in_the_app)
        .await
        .assert_redirect_to(&fallback);

    app.get(&fallback)
        .acting_as(&in_accounts)
        .with_session(serde_json::json!({ "auth.family": "family-for-tests" }))
        .await
        .assert_redirect_to(review(&destination, &in_the_app));

    // Signed out of the App, the fallback keeps the destination and leaves the account to Accounts.
    app.get(&callback)
        .await
        .assert_redirect_to(accounts(&format!("/authorize?return={}", urlencode(&destination))));

    Ok(())
}

#[laravel::test]
async fn an_expired_grant_falls_back_to_the_same_destination(app: Application) -> laravel::Result<()> {
    let user = User::factory().accepted_terms().create().await?;
    let destination = app_url("/applications?status=applied");
    let callback = issue_grant(&app, &user, &destination, false).await;

    app.travel(2.minutes());

    app.get(&callback)
        .acting_as(&user)
        .await
        .assert_redirect_to(accounts(&format!(
            "/authorize?return={}&account={}",
            urlencode(&destination),
            user.id
        )));

    Ok(())
}

#[laravel::test]
async fn an_unknown_code_falls_back_without_a_destination(app: Application) -> laravel::Result<()> {
    let code = "a".repeat(64);

    app.get(app_url(&format!("/auth/callback?code={code}")))
        .await
        .assert_redirect_to(accounts("/authorize"));

    Ok(())
}

#[laravel::test]
async fn a_grant_first_used_late_in_the_recovery_period_keeps_its_destination(app: Application) -> laravel::Result<()> {
    let user = User::factory().accepted_terms().create().await?;
    let destination = app_url("/applications?status=applied");
    let callback = issue_grant(&app, &user, &destination, false).await;

    // Past the point where the grant itself is gone from the cache, but within ten minutes of its expiry.
    app.travel(630.seconds());

    app.get(&callback)
        .await
        .assert_redirect_to(accounts(&format!("/authorize?return={}", urlencode(&destination))));

    Ok(())
}
