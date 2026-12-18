//! Deployment identification: the beta banner's prop and the requests not to index non-production deployments.
mod support;

use app::config::deployment::Deployment;
use app::models::User;
use laravel::testing::prelude::*;

use support::{accounts, admin, app as app_url, website};

fn beta() -> Application {
    app::testing::configure()
        .with_env("CAREERDOCKET_ENVIRONMENT", "beta")
        .create()
}

fn local() -> Application {
    app::testing::configure()
        .with_env("CAREERDOCKET_ENVIRONMENT", "local")
        .create()
}

async fn administrator() -> laravel::Result<User> {
    let user = User::factory().accepted_terms().create().await?;
    user.grant_administrator().await?;

    Ok(user)
}

#[laravel::test(app = beta)]
async fn every_product_identifies_beta_and_asks_not_to_be_indexed(app: Application) -> laravel::Result<()> {
    let user = User::factory().accepted_terms().create().await?;
    let administrator = administrator().await?;

    app.get(website("/"))
        .await
        .assert_ok()
        .assert_header("x-robots-tag", "noindex, nofollow")
        .assert_see_html(r#"<meta name="robots" content="noindex, nofollow">"#)
        .assert_inertia()
        .component("website/Home")
        .equals("environment", "beta");
    app.get(accounts("/login"))
        .await
        .assert_ok()
        .assert_header("x-robots-tag", "noindex, nofollow")
        .assert_inertia()
        .equals("environment", "beta");
    app.get(app_url("/dashboard"))
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_header("x-robots-tag", "noindex, nofollow")
        .assert_inertia()
        .component("app/Dashboard")
        .equals("environment", "beta");
    app.get(admin("/"))
        .acting_as(&administrator)
        .with_session(support::admin_session())
        .await
        .assert_ok()
        .assert_header("x-robots-tag", "noindex, nofollow")
        .assert_inertia()
        .component("admin/Overview")
        .equals("environment", "beta");

    Ok(())
}

#[laravel::test(app = beta)]
async fn beta_keeps_product_and_sign_in_boundaries(app: Application) {
    app.get(app_url("/dashboard")).await.assert_redirect();
    app.get(admin("/")).await.assert_redirect();
    app.get(website("/dashboard")).await.assert_not_found();
}

#[laravel::test(app = beta)]
async fn redirects_and_errors_are_not_indexed_either(app: Application) {
    app.get("http://www.careerdocket.test/")
        .await
        .assert_header("x-robots-tag", "noindex, nofollow");
    app.get(website("/missing"))
        .await
        .assert_not_found()
        .assert_header("x-robots-tag", "noindex, nofollow");
}

#[laravel::test]
async fn production_has_no_banner_and_no_indexing_restrictions(app: Application) {
    app.get(website("/"))
        .await
        .assert_ok()
        .assert_header_missing("x-robots-tag")
        .assert_dont_see_html(r#"<meta name="robots""#)
        .assert_inertia()
        .equals("environment", "production");
}

#[laravel::test(app = local)]
async fn local_development_is_not_indexed_and_shows_no_banner(app: Application) {
    app.get(website("/"))
        .await
        .assert_header("x-robots-tag", "noindex, nofollow")
        .assert_inertia()
        .equals("environment", "local");
}

#[test]
fn deployments_parse_from_their_names() {
    assert_eq!("beta".parse::<Deployment>(), Ok(Deployment::Beta));
    assert_eq!(" Production ".parse::<Deployment>(), Ok(Deployment::Production));
    assert_eq!("staging".parse::<Deployment>(), Ok(Deployment::Staging));
    assert_eq!("demo".parse::<Deployment>(), Ok(Deployment::Demo));
    assert_eq!("local".parse::<Deployment>(), Ok(Deployment::Local));
    assert!("prod".parse::<Deployment>().is_err());
    assert_eq!(Deployment::default(), Deployment::Production);
}

#[test]
fn only_production_is_indexable() {
    assert!(Deployment::Production.is_indexable());
    for deployment in [
        Deployment::Beta,
        Deployment::Staging,
        Deployment::Demo,
        Deployment::Local,
    ] {
        assert!(!deployment.is_indexable());
    }
}
