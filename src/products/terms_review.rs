use laravel::db;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::validation::{Rules, ValidRequest, ValidatesRequest};

use super::{Destination, accounts, app};
use crate::config::domains::Product;
use crate::legal;
use crate::models::{AcceptanceContext, TermsAcceptance, User};

#[laravel::query]
pub struct Review {
    #[serde(rename = "return")]
    return_to: Option<String>,
    account: Option<String>,
}

#[laravel::input]
pub struct AcceptTerms {
    #[serde(default)]
    #[validate(accepted.message("Please agree to the Terms of Service to continue to CareerDocket."))]
    terms: bool,
    terms_version: String,
    privacy_policy_version: String,
    #[serde(rename = "return")]
    return_to: Option<String>,
    #[validate(required)]
    account: String,
}

impl ValidatesRequest for AcceptTerms {
    async fn authorize(request: &Request) -> laravel::Result<bool> {
        request.authenticated().await
    }

    async fn rules(&self, _request: &Request, rules: Rules) -> laravel::Result<Rules> {
        Ok(legal::current_version_rules(rules))
    }
}

pub fn for_another_account(account: Option<&str>, user: &User) -> bool {
    account.is_some_and(|account| account != user.id.to_string())
}

/// Review is hosted on the product whose session is already authenticated.
pub fn review_url(product: Product, destination: &str, user: &User) -> laravel::Result<String> {
    review_route(product, Some(destination), &user.id.to_string())
}

pub async fn render(product: Product, user: User, query: Review) -> laravel::Result<Page> {
    let return_to = app_destination(query.return_to.as_deref());
    let another_account = for_another_account(query.account.as_deref(), &user);
    let previous = TermsAcceptance::latest(&user).await?;
    let account = user.id.to_string();
    let continue_to = continuation(product, return_to.as_deref(), &account)?;
    let page = if product == Product::App {
        "app/TermsReview"
    } else {
        "accounts/TermsReview"
    };

    Ok(inertia::render(
        page,
        props! {
            returnTo => return_to,
            continueTo => continue_to,
            current => TermsAcceptance::is_current(&user).await?,
            previousVersion => previous.map(|acceptance| acceptance.terms_version),
            account => user.email.clone(),
            boundTo => (!another_account).then_some(account),
            anotherAccount => another_account,
        },
    ))
}

pub async fn accept(product: Product, user: User, form: ValidRequest<AcceptTerms>) -> laravel::Result<Redirect> {
    let return_to = app_destination(form.return_to.as_deref());
    let account = user.id.to_string();
    if form.account != account {
        // A form left open across a sign-in must never accept on the new account's behalf.
        let review = review_route(product, return_to.as_deref(), &form.account)?;
        return Ok(Redirect::to(review));
    }

    if !TermsAcceptance::is_current(&user).await? {
        // Concurrent submissions may have recorded the same acceptance first.
        if let Err(error) = TermsAcceptance::record(&user, AcceptanceContext::Review).await
            && !db::is_unique_violation(&error)
        {
            return Err(error);
        }
    }

    Ok(Redirect::to(continuation(product, return_to.as_deref(), &account)?))
}

fn review_route(product: Product, destination: Option<&str>, account: &str) -> laravel::Result<String> {
    match (product, destination) {
        (Product::App, Some(url)) => route!(
            app::handlers::terms_acceptances::create,
            "return" = url,
            "account" = account
        ),
        (Product::App, None) => route!(app::handlers::terms_acceptances::create, "account" = account),
        (_, Some(url)) => route!(
            accounts::handlers::terms_acceptances::create,
            "return" = url,
            "account" = account
        ),
        (_, None) => route!(accounts::handlers::terms_acceptances::create, "account" = account),
    }
}

fn app_destination(url: Option<&str>) -> Option<String> {
    url.and_then(Destination::parse)
        .filter(|destination| destination.product == Product::App)
        .map(|destination| destination.url())
}

fn continuation(product: Product, destination: Option<&str>, account: &str) -> laravel::Result<String> {
    if product == Product::App {
        // The App already knows who is signed in: no grant or session replacement is needed.
        return Ok(destination
            .map(str::to_owned)
            .unwrap_or_else(|| Destination::dashboard().url()));
    }

    match destination {
        Some(url) => route!(
            accounts::handlers::authorizations::show,
            "return" = url,
            "account" = account
        ),
        None => route!(accounts::handlers::authorizations::show, "account" = account),
    }
}
