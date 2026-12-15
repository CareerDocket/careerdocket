use laravel::inertia::{self, Props, props};
use laravel::prelude::*;
use serde_json::json;

use crate::config::deployment::Deployment;
use crate::config::domains::Product;
use crate::config::legal::LegalSettings;
use crate::config::website::WebsiteSettings;
use crate::legal;
use crate::models::{User, UserPreference};
use crate::products::{self, accounts, admin, app, website};
use crate::support::dates;

pub struct HandleInertiaRequests;

impl inertia::Middleware for HandleInertiaRequests {
    async fn share(&self, request: &Request) -> laravel::Result<Props> {
        let user: Option<User> = request.user().await?;
        let product = products::current(request);
        let administrator = match &user {
            Some(user) => user.is_administrator().await?,
            None => false,
        };

        let now = laravel::now().timestamp();
        let mut today = laravel::time::today();

        let auth = match &user {
            Some(user) => {
                let preferences = UserPreference::for_user(user).await?;
                today = dates::local_date(now, &preferences.timezone);
                json!({
                    "user": {
                        "id": user.id,
                        "name": &user.name,
                        "email": &user.email,
                        "emailVerified": user.email_verified_at.is_some(),
                        "isAdministrator": administrator,
                    },
                    "preferences": {
                        "timezone": preferences.timezone,
                        "appearance": preferences.appearance,
                        "dateFormat": preferences.date_format,
                        "currency": preferences.currency,
                    },
                })
            }
            None => json!({ "user": null, "preferences": null }),
        };

        Ok(props! {
            name => laravel::config().app.name.clone(),
            product => product,
            environment => Deployment::current(),
            links => links(product, user.is_some(), administrator)?,
            legal => json!({
                "operator": laravel::config().section::<LegalSettings>().operator(),
                "terms": legal::TERMS,
                "privacy": legal::PRIVACY,
                "security": legal::SECURITY,
            }),
            auth => auth,
            clock => json!({ "now": now, "today": today }),
            status => request.session().ok().and_then(|session| session.get::<String>("status")),
        })
    }

    fn error_page(&self) -> Option<&str> {
        Some("Error")
    }

    fn configure(&self, config: inertia::Config) -> inertia::Config {
        config.encrypt_history(true)
    }
}

/// Links between products, generated on the server from each product's configured host, so the
/// frontend never builds a host name itself...
fn links(product: Option<Product>, signed_in: bool, administrator: bool) -> laravel::Result<serde_json::Value> {
    use accounts::handlers as accounts;

    let logout = match product {
        Some(Product::Accounts) if signed_in => Some(route!(accounts::sessions::destroy)?),
        Some(Product::App) if signed_in => Some(route!(app::handlers::sessions::destroy)?),
        Some(Product::Admin) if signed_in => Some(route!(admin::handlers::sessions::destroy)?),
        _ => None,
    };

    let mut links = json!({
        "website": route!(website::handlers::home::show)?,
        "login": route!(accounts::sessions::create)?,
        "register": route!(accounts::registrations::create)?,
        "openApp": route!(accounts::authorizations::show)?,
        "logout": logout,
        "donate": laravel::config().section::<WebsiteSettings>().donation_link(),
        "terms": products::url(Product::Website, legal::TERMS.path),
        "privacy": products::url(Product::Website, legal::PRIVACY.path),
        "security": products::url(Product::Website, legal::SECURITY.path),
    });

    if signed_in {
        links["dashboard"] = json!(route!(app::handlers::dashboard::show)?);
        links["jobSearchPreferences"] = json!(route!(app::handlers::job_search_preferences::edit)?);
        links["applicationsCsv"] = json!(route!(app::handlers::application_exports::show, format = "csv")?);
        links["applicationsXlsx"] = json!(route!(app::handlers::application_exports::show, format = "xlsx")?);
        links["verifyEmail"] = json!(route!(accounts::email_verification::show)?);
        links["account"] = json!({
            "profile": route!(accounts::profile::edit)?,
            "password": route!(accounts::password::edit)?,
            "preferences": route!(accounts::preferences::edit)?,
            "data": route!(accounts::account::edit)?,
            "export": route!(accounts::data_exports::show)?,
        });
    }
    if administrator {
        links["admin"] = json!(route!(admin::handlers::overview::show)?);
    }

    Ok(links)
}
