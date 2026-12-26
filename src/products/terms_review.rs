use laravel::db;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::validation::{Rule, Rules, ValidRequest, ValidatesRequest};

use super::{Destination, accounts, app};
use crate::config::domains::Product;
use crate::http::ownership;
use crate::legal;
use crate::models::{AcceptanceContext, TermsAcceptance, User};

#[laravel::input]
pub struct AcceptTerms {
    #[serde(default)]
    #[validate(accepted.message("Please agree to the Terms of Service to continue to CareerDocket."))]
    terms: bool,
    terms_version: String,
    privacy_policy_version: String,
    account: String,
}

impl ValidatesRequest for AcceptTerms {
    async fn authorize(request: &Request) -> laravel::Result<bool> {
        request.authenticated().await
    }

    async fn rules(&self, request: &Request, rules: Rules) -> laravel::Result<Rules> {
        // A form left open in another tab across a sign-out and sign-in must not accept for the new account.
        let user_id = ownership::user_id(request).await?;

        Ok(legal::current_version_rules(rules).field(
            "account",
            [
                Rule::required(),
                Rule::one_of([user_id.to_string()])
                    .message("This page was opened for a different account. Please review the Terms again."),
            ],
        ))
    }
}

/// The review page on `product`: the App when its session already exists, otherwise Accounts.
pub fn url(product: Product) -> laravel::Result<String> {
    match product {
        Product::App => route!(app::handlers::terms_acceptances::create),
        _ => route!(accounts::handlers::terms_acceptances::create),
    }
}

pub async fn render(product: Product, user: User) -> laravel::Result<Page> {
    let previous = TermsAcceptance::latest(&user).await?;
    let page = if product == Product::App {
        "app/TermsReview"
    } else {
        "accounts/TermsReview"
    };

    Ok(inertia::render(
        page,
        props! {
            continueTo => continuation(product)?,
            current => TermsAcceptance::is_current(&user).await?,
            previousVersion => previous.map(|acceptance| acceptance.terms_version),
            account => user.id.to_string(),
        },
    ))
}

pub async fn accept(product: Product, user: User, _form: ValidRequest<AcceptTerms>) -> laravel::Result<Redirect> {
    if !TermsAcceptance::is_current(&user).await? {
        // Concurrent submissions may have recorded the same acceptance first.
        if let Err(error) = TermsAcceptance::record(&user, AcceptanceContext::Review).await
            && !db::is_unique_violation(&error)
        {
            return Err(error);
        }
    }

    Ok(Redirect::to(continuation(product)?))
}

/// The App dashboard: directly when the App session exists, otherwise through the ordinary Accounts hand-off.
fn continuation(product: Product) -> laravel::Result<String> {
    match product {
        Product::App => Ok(Destination::dashboard().url()),
        _ => route!(accounts::handlers::authorizations::show),
    }
}
