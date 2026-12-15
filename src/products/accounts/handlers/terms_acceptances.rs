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
    account: Option<String>,
}

impl ValidatesRequest for AcceptTerms {
    async fn authorize(request: &Request) -> laravel::Result<bool> {
        request.authenticated().await
    }

    async fn rules(&self, _request: &Request, rules: Rules) -> laravel::Result<Rules> {
        Ok(legal::current_version_rules(rules))
    }
}

/// Where `account`, which hasn't accepted the current documents, goes to review them, then on to `destination` (a URL
/// on one of our products; anything else is dropped by the review page and the hand-off).
///
/// Accounts and the App keep separate sessions, so the account the App was serving may not be the one signed in to
/// Accounts. Naming it binds the review to it: Accounts records nothing while a different account is signed in.
pub fn review_url(destination: &str, account: &User) -> laravel::Result<String> {
    route!(create, "return" = destination, "account" = account.id.to_string())
}

/// Whether the review was started for an account other than the one signed in to Accounts. A review without an
/// account (opened directly in Accounts) is for the signed-in account.
pub fn for_another_account(account: Option<&str>, user: &User) -> bool {
    account.is_some_and(|account| account != user.id.to_string())
}

/// Asks an existing account to review Terms that are new to it or have materially changed. Account settings, data
/// export and account deletion stay available without accepting.
pub async fn create(Authenticated(user): Authenticated<User>, Query(query): Query<Review>) -> laravel::Result<Page> {
    let return_to = query.return_to.filter(|url| Destination::parse(url).is_some());
    let another_account = for_another_account(query.account.as_deref(), &user);
    let previous = TermsAcceptance::latest(&user).await?;
    let account = user.id.to_string();
    let continue_to = match &return_to {
        Some(url) => route!(authorizations::show, "return" = url, "account" = &account)?,
        None => route!(authorizations::show, "account" = &account)?,
    };

    Ok(inertia::render(
        "accounts/TermsReview",
        props! {
            returnTo => return_to,
            continueTo => continue_to,
            current => TermsAcceptance::is_current(&user).await?,
            previousVersion => previous.map(|acceptance| acceptance.terms_version),
            account => user.email.clone(),
            // The form is always for the account shown, so a sign-in as another account before submitting records
            // nothing, whether the review came from the App or was opened here.
            boundTo => (!another_account).then_some(account),
            anotherAccount => another_account,
        },
    ))
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    form: ValidRequest<AcceptTerms>,
) -> laravel::Result<Redirect> {
    // Another account signed in to Accounts after the page was shown: record nothing and explain on the review page.
    if for_another_account(form.account.as_deref(), &user) {
        return Ok(match &form.return_to {
            Some(url) => redirect!(
                create,
                "return" = url,
                "account" = form.account.clone().unwrap_or_default()
            ),
            None => redirect!(create, "account" = form.account.clone().unwrap_or_default()),
        });
    }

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

    let account = user.id.to_string();
    Ok(match destination {
        Some(url) => redirect!(authorizations::show, "return" = url, "account" = account),
        None => redirect!(authorizations::show, "account" = account),
    })
}
