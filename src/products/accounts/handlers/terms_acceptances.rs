use laravel::db;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::validation::{Rules, ValidRequest, ValidatesRequest};

use super::authorizations;
use crate::legal;
use crate::models::{AcceptanceContext, TermsAcceptance, User};
use crate::products::Destination;

#[laravel::query]
pub struct Review {
    #[serde(rename = "return")]
    return_to: Option<String>,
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
}

impl ValidatesRequest for AcceptTerms {
    async fn authorize(request: &Request) -> laravel::Result<bool> {
        request.authenticated().await
    }

    async fn rules(&self, _request: &Request, rules: Rules) -> laravel::Result<Rules> {
        Ok(legal::current_version_rules(rules))
    }
}

/// Where a user who hasn't accepted the current documents goes to review them, then on to `destination` (a URL on one
/// of our products; anything else is dropped by the review page and the hand-off).
pub fn review_url(destination: &str) -> laravel::Result<String> {
    route!(create, "return" = destination)
}

/// Asks an existing account to review Terms that are new to it or have materially changed. Account settings, data
/// export and account deletion stay available without accepting.
pub async fn create(Authenticated(user): Authenticated<User>, Query(query): Query<Review>) -> laravel::Result<Page> {
    let return_to = query.return_to.filter(|url| Destination::parse(url).is_some());
    let previous = TermsAcceptance::latest(&user).await?;
    let continue_to = match &return_to {
        Some(url) => route!(authorizations::show, "return" = url)?,
        None => route!(authorizations::show)?,
    };

    Ok(inertia::render(
        "accounts/TermsReview",
        props! {
            returnTo => return_to,
            continueTo => continue_to,
            current => TermsAcceptance::is_current(&user).await?,
            previousVersion => previous.map(|acceptance| acceptance.terms_version),
            // Accounts and the App keep separate sessions, so name the account that would accept.
            account => user.email.clone(),
        },
    ))
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    form: ValidRequest<AcceptTerms>,
) -> laravel::Result<Redirect> {
    if !TermsAcceptance::is_current(&user).await? {
        // A concurrent submission may have recorded the same acceptance first; that's the outcome we want.
        if let Err(error) = TermsAcceptance::record(&user, AcceptanceContext::Review).await
            && !db::is_unique_violation(&error)
        {
            return Err(error);
        }
    }

    let destination = form
        .return_to
        .as_deref()
        .and_then(Destination::parse)
        .map(|destination| destination.url());

    Ok(match destination {
        Some(url) => redirect!(authorizations::show, "return" = url),
        None => redirect!(authorizations::show),
    })
}
