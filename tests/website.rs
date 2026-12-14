//! The public marketing website: its pages, metadata, sitemap and links into Accounts.
mod support;

use app::config::website::WebsiteSettings;
use app::models::User;
use app::products::website::routes::PAGES;
use laravel::testing::prelude::*;

use support::{accounts, admin, app as app_url, website};

fn paths() -> Vec<&'static str> {
    std::iter::once("/").chain(PAGES.iter().map(|page| page.path)).collect()
}

#[laravel::test]
async fn every_marketing_page_renders_on_the_website(app: Application) {
    app.get(website("/"))
        .await
        .assert_ok()
        .assert_inertia()
        .component("website/Home");

    for page in &PAGES {
        app.get(website(page.path))
            .await
            .assert_ok()
            .assert_inertia()
            .component(page.component);
    }
}

#[laravel::test]
async fn marketing_pages_exist_only_on_the_website_host(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    for page in &PAGES {
        for url in [accounts(page.path), app_url(page.path), admin(page.path)] {
            app.get(&url).acting_as(&user).await.assert_not_found();
        }
    }
    for path in ["/sitemap.xml", "/robots.txt"] {
        for url in [accounts(path), app_url(path), admin(path)] {
            app.get(&url).await.assert_not_found();
        }
    }

    Ok(())
}

#[laravel::test]
async fn pages_have_titles_descriptions_canonical_urls_and_social_tags(app: Application) {
    app.get(website("/"))
        .await
        .assert_head()
        .title("Every application. Every response. Every opportunity. · CareerDocket")
        .meta("description", app::products::website::routes::HOME_DESCRIPTION)
        .link("canonical", "http://careerdocket.test")
        .meta("og:site_name", "CareerDocket")
        .meta("og:image", "http://careerdocket.test/images/website/social-card.png")
        .meta("twitter:card", "summary_large_image")
        .missing("robots");

    for page in &PAGES {
        app.get(website(&format!("{}?utm_source=test", page.path)))
            .await
            .assert_head()
            .title(&format!("{} · CareerDocket", page.title))
            .meta("description", page.description)
            .meta("og:description", page.description)
            .link("canonical", &website(page.path));
    }
}

#[laravel::test]
async fn the_sitemap_lists_only_public_website_pages(app: Application) {
    let response = app.get(website("/sitemap.xml")).await;
    response
        .assert_ok()
        .assert_header("content-type", "application/xml; charset=utf-8");
    let body = response.text();

    for path in paths() {
        assert!(
            body.contains(&format!("<loc>{}</loc>", website(path))),
            "{path} is missing"
        );
    }
    assert_eq!(body.matches("<loc>").count(), paths().len());
    for private in [
        "accounts.careerdocket.test",
        "app.careerdocket.test",
        "admin.careerdocket.test",
    ] {
        assert!(!body.contains(private), "the sitemap mentions {private}");
    }
}

#[laravel::test]
async fn robots_txt_points_to_the_sitemap(app: Application) {
    app.get(website("/robots.txt"))
        .await
        .assert_ok()
        .assert_header("content-type", "text/plain; charset=utf-8")
        .assert_see("Sitemap: http://careerdocket.test/sitemap.xml");
}

#[laravel::test]
async fn sign_in_and_registration_go_to_accounts(app: Application) {
    app.get(website("/features"))
        .await
        .assert_inertia()
        .equals("links.login", accounts("/login"))
        .equals("links.register", accounts("/register"))
        .equals("links.donate", serde_json::Value::Null);
}

fn with_donations() -> Application {
    app::testing::configure()
        .with_env("CAREERDOCKET_DONATION_URL", "https://donate.example.org/careerdocket")
        .create()
}

#[laravel::test(app = with_donations)]
async fn a_configured_donation_link_is_shared(app: Application) {
    app.get(website("/support"))
        .await
        .assert_inertia()
        .equals("links.donate", "https://donate.example.org/careerdocket");
}

fn beta() -> Application {
    app::testing::configure()
        .with_env("CAREERDOCKET_ENVIRONMENT", "beta")
        .create()
}

#[laravel::test(app = beta)]
async fn beta_marketing_pages_keep_the_banner_and_ask_not_to_be_indexed(app: Application) {
    for path in paths().into_iter().chain(["/sitemap.xml", "/robots.txt"]) {
        app.get(website(path))
            .await
            .assert_ok()
            .assert_header("x-robots-tag", "noindex, nofollow");
    }
    app.get(website("/features"))
        .await
        .assert_see_html(r#"<meta name="robots" content="noindex, nofollow">"#)
        .assert_inertia()
        .equals("environment", "beta");
}

#[test]
fn donation_links_must_use_https() {
    let settings = |url: Option<&str>| WebsiteSettings {
        donation_url: url.map(str::to_owned),
    };

    assert!(settings(None).validate().is_ok());
    assert!(settings(Some("https://donate.example.org")).validate().is_ok());
    assert!(settings(Some("http://donate.example.org")).validate().is_err());
    assert!(settings(Some("javascript:alert(1)")).validate().is_err());
    assert!(settings(Some("https://")).validate().is_err());
    assert!(settings(Some("https://#")).validate().is_err());
    assert!(settings(Some("https://[invalid")).validate().is_err());
    assert!(settings(Some("not a url")).validate().is_err());
    assert!(
        settings(Some("https:donate.example.org/careerdocket"))
            .validate()
            .is_err()
    );
    assert!(settings(Some("https:/donate.example.org")).validate().is_err());
    assert_eq!(
        settings(Some("https://Donate.Example.org")).donation_link().as_deref(),
        Some("https://donate.example.org/")
    );
    assert_eq!(settings(None).donation_link(), None);
}

fn renamed() -> Application {
    app::testing::configure()
        .with_env("APP_NAME", "Example Careers")
        .create()
}

#[laravel::test(app = renamed)]
async fn titles_and_the_site_name_follow_app_name(app: Application) {
    app.get(website("/features"))
        .await
        .assert_head()
        .title("Features · Example Careers")
        .meta("og:site_name", "Example Careers");
    app.get(website("/"))
        .await
        .assert_head()
        .title("Every application. Every response. Every opportunity. · Example Careers");
}
