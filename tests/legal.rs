//! Public legal pages, Terms acceptance at registration and on review, and the versions the server records.
mod support;

use app::config::legal::{LegalSettings, Operator};
use app::legal;
use app::models::{AcceptanceContext, TermsAcceptance, User};
use laravel::model::create;
use laravel::testing::prelude::*;

use support::{accounts, app as app_url, website};

const LEGAL_PAGES: [(&str, &str); 3] = [
    ("/privacy", "website/PrivacyPolicy"),
    ("/terms", "website/TermsOfService"),
    ("/security", "website/Security"),
];

fn registration<'a>(overrides: &[(&'a str, &'a str)]) -> Vec<(&'a str, &'a str)> {
    let mut form = vec![
        ("name", "Jordan Rivera"),
        ("email", "jordan@example.com"),
        ("password", "correct horse 42"),
        ("password_confirmation", "correct horse 42"),
        ("terms", "1"),
        ("terms_version", legal::TERMS.version),
        ("privacy_policy_version", legal::PRIVACY.version),
    ];
    for (key, value) in overrides {
        form.retain(|(field, _)| field != key);
        if !value.is_empty() {
            form.push((key, value));
        }
    }
    form
}

async fn acceptances(user: &User) -> laravel::Result<Vec<TermsAcceptance>> {
    TermsAcceptance::query()
        .filter(TermsAcceptance::user_id.eq(user.id))
        .order_by(TermsAcceptance::accepted_at)
        .get()
        .await
}

async fn accepted_an_older_version(user: &User) -> laravel::Result<TermsAcceptance> {
    create!(TermsAcceptance {
        user,
        terms_version: "2000-01-01",
        privacy_policy_version: legal::PRIVACY.version,
        context: AcceptanceContext::Registration,
        accepted_at: laravel::now(),
    })
    .await
}

#[laravel::test]
async fn legal_pages_are_public_on_the_website(app: Application) {
    for (path, component) in LEGAL_PAGES {
        app.get(website(path))
            .await
            .assert_ok()
            .assert_guest()
            .assert_inertia()
            .component(component)
            .equals("legal.terms.version", legal::TERMS.version)
            .equals("legal.privacy.version", legal::PRIVACY.version)
            .equals("legal.terms.status", "approved")
            .equals("legal.terms.effective_on", legal::TERMS.effective_on)
            .equals("legal.privacy.status", "approved")
            .equals("legal.privacy.effective_on", legal::PRIVACY.effective_on);
    }
}

#[laravel::test]
async fn legal_pages_exist_only_on_the_website(app: Application) {
    for (path, _) in LEGAL_PAGES {
        app.get(accounts(path)).await.assert_not_found();
        app.get(app_url(path)).await.assert_not_found();
    }
}

#[laravel::test]
async fn every_product_links_to_the_legal_pages_on_the_website_host(app: Application) -> laravel::Result<()> {
    let user = User::factory().accepted_terms().create().await?;

    let guest_pages = [website("/"), accounts("/login"), accounts("/register")];
    let signed_in_pages = [accounts("/settings/account"), app_url("/dashboard")];

    for (url, signed_in) in guest_pages
        .into_iter()
        .map(|url| (url, false))
        .chain(signed_in_pages.into_iter().map(|url| (url, true)))
    {
        let request = app.get(&url);
        let request = if signed_in { request.acting_as(&user) } else { request };

        request
            .await
            .assert_ok()
            .assert_inertia()
            .equals("links.privacy", website("/privacy"))
            .equals("links.terms", website("/terms"))
            .equals("links.security", website("/security"));
    }

    Ok(())
}

fn beta_without_an_operator() -> Application {
    app::testing::configure()
        .with_env("CAREERDOCKET_ENVIRONMENT", "beta")
        .with_env("CAREERDOCKET_OPERATOR_NAME", "null")
        .with_env("CAREERDOCKET_LEGAL_CONTACT", "null")
        .create()
}

/// Outside production an operator may be left unset; the documents then show a placeholder rather than a guess.
#[laravel::test(app = beta_without_an_operator)]
async fn operator_details_are_never_guessed(app: Application) {
    app.get(website("/privacy"))
        .await
        .assert_inertia()
        .equals("legal.operator.name", serde_json::Value::Null)
        .equals("legal.operator.contact", serde_json::Value::Null);
}

fn operated() -> Application {
    app::testing::configure()
        .with_env("CAREERDOCKET_OPERATOR_NAME", "Example Operator")
        .with_env("CAREERDOCKET_LEGAL_CONTACT", "privacy@example.org")
        .create()
}

#[laravel::test(app = operated)]
async fn a_configured_operator_is_shown_in_the_documents(app: Application) {
    app.get(website("/terms"))
        .await
        .assert_inertia()
        .equals("legal.operator.name", "Example Operator")
        .equals("legal.operator.contact", "mailto:privacy@example.org");
}

#[test]
fn production_does_not_start_without_an_operator_for_approved_documents() {
    let approved = [legal::TERMS, legal::PRIVACY]
        .iter()
        .any(|document| document.status == legal::Status::Approved);
    let started = std::panic::catch_unwind(|| {
        app::testing::configure()
            .with_env("CAREERDOCKET_OPERATOR_NAME", "null")
            .with_env("CAREERDOCKET_LEGAL_CONTACT", "null")
            .create()
    });

    assert_eq!(started.is_err(), approved);
}

#[test]
fn operator_contacts_must_be_an_email_address_or_https_url() {
    let settings = |contact: &str| LegalSettings {
        operator_name: None,
        legal_contact: Some(contact.to_owned()),
    };

    assert!(settings("privacy@example.org").validate().is_ok());
    assert!(settings("https://example.org/privacy").validate().is_ok());
    assert!(settings("http://example.org/privacy").validate().is_err());
    assert!(settings("javascript:alert(1)").validate().is_err());
    assert!(settings("not a contact").validate().is_err());
    assert!(settings("someone@localhost").validate().is_err());
    assert_eq!(
        settings("https://example.org/privacy").operator(),
        Operator {
            name: None,
            contact: Some("https://example.org/privacy".to_owned())
        }
    );
    assert!(
        LegalSettings {
            operator_name: Some("  ".to_owned()),
            legal_contact: None
        }
        .validate()
        .is_err()
    );
}

#[laravel::test]
async fn registration_records_the_accepted_versions_with_the_server_clock(app: Application) -> laravel::Result<()> {
    app.freeze_second();
    let now = laravel::now().timestamp();

    app.post(accounts("/register"))
        .form(registration(&[]))
        .await
        .assert_redirect_to(accounts("/verify-email"));

    let user = User::first_where(User::email.eq("jordan@example.com"))
        .await?
        .expect("the user was created");
    let recorded = acceptances(&user).await?;
    assert_eq!(recorded.len(), 1);
    assert_eq!(recorded[0].terms_version, legal::TERMS.version);
    assert_eq!(recorded[0].privacy_policy_version, legal::PRIVACY.version);
    assert_eq!(recorded[0].context, AcceptanceContext::Registration);
    assert_eq!(recorded[0].accepted_at, now);
    assert!(TermsAcceptance::is_current(&user).await?);

    Ok(())
}

#[laravel::test]
async fn registration_requires_agreeing_to_the_terms(app: Application) -> laravel::Result<()> {
    for terms in ["", "0", "no"] {
        app.post(accounts("/register"))
            .from(&accounts("/register"))
            .form(registration(&[("terms", terms)]))
            .await
            .assert_redirect_back_with_errors(&["terms"])
            .assert_guest();
    }

    assert!(User::first_where(User::email.eq("jordan@example.com")).await?.is_none());
    assert_eq!(TermsAcceptance::query().count().await?, 0);

    Ok(())
}

#[laravel::test]
async fn registration_rejects_versions_that_are_not_current(app: Application) -> laravel::Result<()> {
    for (field, version) in [
        ("terms_version", "2000-01-01"),
        ("terms_version", ""),
        ("privacy_policy_version", "2000-01-01"),
        ("privacy_policy_version", ""),
    ] {
        app.post(accounts("/register"))
            .from(&accounts("/register"))
            .form(registration(&[(field, version)]))
            .await
            .assert_redirect_back_with_errors(&[field])
            .assert_guest();
    }

    assert!(User::first_where(User::email.eq("jordan@example.com")).await?.is_none());

    Ok(())
}

#[laravel::test]
async fn existing_accounts_have_not_accepted_anything(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    assert!(acceptances(&user).await?.is_empty());
    assert!(!TermsAcceptance::is_current(&user).await?);
    app.get(accounts("/settings/account"))
        .acting_as(&user)
        .await
        .assert_inertia()
        .equals("termsAcceptance", serde_json::Value::Null);

    Ok(())
}

#[laravel::test]
async fn accounts_without_current_terms_review_them_before_the_app(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let destination = app_url("/applications");

    let response = app
        .get(accounts(&format!("/authorize?return={destination}")))
        .acting_as(&user)
        .await;
    let location = response.header("location").expect("a redirect").to_owned();
    assert!(
        location.starts_with(&accounts("/terms-acceptances/create?return=")),
        "{location}"
    );

    app.get(&location)
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_inertia()
        .component("accounts/TermsReview")
        .equals("returnTo", destination.as_str())
        .equals(
            "continueTo",
            accounts(&format!(
                "/authorize?return={}&account={}",
                support::urlencode(&destination),
                user.id
            )),
        )
        .equals("current", false)
        .equals("previousVersion", serde_json::Value::Null);

    Ok(())
}

#[laravel::test]
async fn the_review_page_ignores_destinations_outside_our_products(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.get(accounts("/terms-acceptances/create?return=https://evil.test/"))
        .acting_as(&user)
        .await
        .assert_inertia()
        .equals("returnTo", serde_json::Value::Null)
        .equals("continueTo", accounts(&format!("/authorize?account={}", user.id)));

    Ok(())
}

#[laravel::test]
async fn accepting_on_review_records_it_and_continues(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    app.freeze_second();
    let now = laravel::now().timestamp();
    let destination = app_url("/applications");

    app.post(accounts("/terms-acceptances"))
        .acting_as(&user)
        .form([
            ("terms", "1"),
            ("terms_version", legal::TERMS.version),
            ("privacy_policy_version", legal::PRIVACY.version),
            ("account", user.id.to_string().as_str()),
            ("return", destination.as_str()),
        ])
        .await
        .assert_redirect_contains(&accounts("/authorize?return="))
        .assert_redirect_contains("applications");

    let recorded = acceptances(&user).await?;
    assert_eq!(recorded.len(), 1);
    assert_eq!(recorded[0].context, AcceptanceContext::Review);
    assert_eq!(recorded[0].accepted_at, now);

    let response = app
        .get(accounts(&format!("/authorize?return={destination}")))
        .acting_as(&user)
        .await;
    let location = response.header("location").expect("a redirect");
    assert!(location.starts_with(&app_url("/auth/callback?code=")), "{location}");

    Ok(())
}

#[laravel::test]
async fn a_new_version_asks_again_and_keeps_the_earlier_acceptance(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let earlier = accepted_an_older_version(&user).await?;
    assert!(!TermsAcceptance::is_current(&user).await?);

    app.get(accounts("/terms-acceptances/create"))
        .acting_as(&user)
        .await
        .assert_inertia()
        .equals("previousVersion", "2000-01-01");

    app.post(accounts("/terms-acceptances"))
        .acting_as(&user)
        .form([
            ("terms", "1"),
            ("terms_version", legal::TERMS.version),
            ("privacy_policy_version", legal::PRIVACY.version),
            ("account", user.id.to_string().as_str()),
        ])
        .await
        .assert_redirect_to(accounts(&format!("/authorize?account={}", user.id)));

    let recorded = acceptances(&user).await?;
    assert_eq!(recorded.len(), 2);
    assert_eq!(recorded[0].id, earlier.id);
    assert_eq!(recorded[0].terms_version, "2000-01-01");
    assert_eq!(recorded[1].terms_version, legal::TERMS.version);
    assert!(TermsAcceptance::is_current(&user).await?);

    Ok(())
}

#[laravel::test]
async fn a_new_privacy_policy_version_does_not_ask_for_the_terms_again(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    create!(TermsAcceptance {
        user: &user,
        terms_version: legal::TERMS.version,
        privacy_policy_version: "2000-01-01",
        context: AcceptanceContext::Registration,
        accepted_at: laravel::now(),
    })
    .await?;

    assert!(TermsAcceptance::is_current(&user).await?);
    app.get(app_url("/dashboard")).acting_as(&user).await.assert_ok();

    Ok(())
}

#[laravel::test]
async fn accepting_again_does_not_duplicate_a_current_acceptance(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    support::accept_terms(&user).await?;

    app.post(accounts("/terms-acceptances"))
        .acting_as(&user)
        .form([
            ("terms", "1"),
            ("terms_version", legal::TERMS.version),
            ("privacy_policy_version", legal::PRIVACY.version),
            ("account", user.id.to_string().as_str()),
        ])
        .await
        .assert_redirect_to(accounts(&format!("/authorize?account={}", user.id)));

    assert_eq!(acceptances(&user).await?.len(), 1);

    Ok(())
}

#[laravel::test]
async fn review_rejects_a_missing_agreement_or_stale_versions(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let account = user.id.to_string();
    let current = [
        ("terms", "1"),
        ("terms_version", legal::TERMS.version),
        ("privacy_policy_version", legal::PRIVACY.version),
        ("account", account.as_str()),
    ];

    for (field, value) in [
        ("terms", ""),
        ("terms_version", "2000-01-01"),
        ("privacy_policy_version", "2000-01-01"),
    ] {
        let form: Vec<_> = current
            .iter()
            .filter(|(key, _)| *key != field)
            .copied()
            .chain((!value.is_empty()).then_some((field, value)))
            .collect();

        app.post(accounts("/terms-acceptances"))
            .acting_as(&user)
            .from(&accounts("/terms-acceptances/create"))
            .form(form)
            .await
            .assert_redirect_back_with_errors(&[field]);
    }

    assert!(acceptances(&user).await?.is_empty());

    Ok(())
}

#[laravel::test]
async fn reviewing_terms_requires_signing_in(app: Application) {
    app.get(accounts("/terms-acceptances/create"))
        .await
        .assert_redirect_contains("/login");
    app.post(accounts("/terms-acceptances"))
        .form([("terms", "1")])
        .await
        .assert_redirect_contains("/login");

    assert_eq!(TermsAcceptance::query().count().await.unwrap_or(1), 0);
}

#[laravel::test]
async fn export_and_deletion_stay_available_without_accepting(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    accepted_an_older_version(&user).await?;

    let export = app.get(accounts("/settings/export")).acting_as(&user).await;
    export.assert_ok();
    let body: serde_json::Value = serde_json::from_str(&export.text())?;
    assert_eq!(body["terms_acceptances"][0]["terms_version"], "2000-01-01");

    app.get(accounts("/settings/account"))
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_inertia()
        .equals("termsAcceptance.version", "2000-01-01")
        .equals("termsAcceptance.current", false);

    app.delete(accounts("/settings/account"))
        .acting_as(&user)
        .form([("password", "password"), ("confirmation", "DELETE")])
        .await
        .assert_redirect_to(website("/"));

    assert!(User::find(user.id).await?.is_none());
    assert!(
        acceptances(&user).await?.is_empty(),
        "acceptances are deleted with the account"
    );

    Ok(())
}

fn beta() -> Application {
    app::testing::configure()
        .with_env("CAREERDOCKET_ENVIRONMENT", "beta")
        .create()
}

#[laravel::test(app = beta)]
async fn beta_legal_pages_keep_the_banner_and_ask_not_to_be_indexed(app: Application) {
    for url in LEGAL_PAGES
        .iter()
        .map(|(path, _)| website(path))
        .chain([accounts("/register")])
    {
        app.get(&url)
            .await
            .assert_ok()
            .assert_header("x-robots-tag", "noindex, nofollow")
            .assert_see_html(r#"<meta name="robots" content="noindex, nofollow">"#)
            .assert_inertia()
            .equals("environment", "beta");
    }
}

#[laravel::test]
async fn production_legal_pages_may_be_indexed(app: Application) {
    for (path, _) in LEGAL_PAGES {
        app.get(website(path))
            .await
            .assert_ok()
            .assert_header_missing("x-robots-tag")
            .assert_dont_see_html(r#"<meta name="robots""#);
    }
}

#[laravel::test]
async fn the_same_acceptance_cannot_be_recorded_twice(_app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    support::accept_terms(&user).await?;

    let duplicate = TermsAcceptance::record(&user, AcceptanceContext::Review).await;

    assert!(duplicate.is_err_and(|error| laravel::db::is_unique_violation(&error)));
    assert_eq!(acceptances(&user).await?.len(), 1);

    Ok(())
}

#[laravel::test]
async fn settings_report_current_acceptance_as_the_hand_off_does(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    support::accept_terms(&user).await?;
    app.travel(1.hours());
    // A later acceptance of another version, as after a rollback to the current documents.
    accepted_an_older_version(&user).await?;

    assert!(TermsAcceptance::is_current(&user).await?);
    app.get(accounts("/settings/account"))
        .acting_as(&user)
        .await
        .assert_inertia()
        .equals("termsAcceptance.version", "2000-01-01")
        .equals("termsAcceptance.current", true);

    Ok(())
}

#[test]
fn approved_documents_need_an_operator_and_an_effective_date() {
    let approved = legal::Document {
        status: legal::Status::Approved,
        effective_on: Some("2027-01-15"),
        ..legal::TERMS
    };
    let operator = Operator {
        name: Some("Example Operator".to_owned()),
        contact: Some("mailto:privacy@example.org".to_owned()),
    };
    let nobody = Operator {
        name: None,
        contact: None,
    };

    assert!(legal::publication_problems(&[approved], &operator).is_empty());
    assert_eq!(legal::publication_problems(&[approved], &nobody).len(), 2);
    assert_eq!(
        legal::publication_problems(
            &[legal::Document {
                effective_on: None,
                ..approved
            }],
            &operator
        )
        .len(),
        1
    );
    let draft = legal::Document {
        status: legal::Status::Draft,
        effective_on: None,
        ..legal::TERMS
    };
    assert!(legal::publication_problems(&[draft], &nobody).is_empty());
}

/// Gaps in a document's text are written with the `Placeholder` component; an approved document may not have any.
#[test]
fn approved_documents_have_no_placeholders() {
    let pages = [
        (legal::TERMS, "TermsOfService.tsx"),
        (legal::PRIVACY, "PrivacyPolicy.tsx"),
    ];

    for (document, file) in pages {
        let path = format!("{}/resources/js/pages/website/{file}", env!("CARGO_MANIFEST_DIR"));
        let source = std::fs::read_to_string(&path).expect("the document's page");
        if document.status == legal::Status::Approved {
            assert!(
                !source.contains("<Placeholder"),
                "{} is approved but {file} still has a placeholder",
                document.title
            );
        }
    }
}

#[laravel::test]
async fn the_security_page_is_information_without_a_version(app: Application) {
    app.get(website("/security"))
        .await
        .assert_ok()
        .assert_inertia()
        .equals("legal.security.updated_on", legal::SECURITY.updated_on)
        .missing("legal.security.version")
        .missing("legal.security.status");
}
