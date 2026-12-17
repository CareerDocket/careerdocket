use laravel::auth::MustVerifyEmail;
use laravel::inertia::{self, HttpResponse};
use laravel::prelude::*;

use super::{email_verification, password_confirmations, terms_acceptances};
use crate::config::domains::Product;
use crate::models::{TermsAcceptance, User};
use crate::products::{Destination, handoff, terms_review};

pub const REMEMBER: &str = "auth.remember";
pub const PASSWORD_CONFIRMED_AT: &str = "auth.password_confirmed_at";

/// Administration needs a password confirmed this recently, on top of the administrator role...
const ADMIN_CONFIRMATION_SECONDS: i64 = 15 * 60;

#[laravel::query]
pub struct Authorization {
    #[serde(rename = "return")]
    return_to: Option<String>,
    /// The account a Terms review was completed for. If another account has signed in to Accounts since, no grant is
    /// issued: the review page explains the mismatch instead.
    account: Option<String>,
}

/// Sends a signed-in user on to a product they may use, by way of a single-use grant.
///
/// The destination comes from `return`, and only an exact URL on one of our implemented products
/// is accepted; anything else falls back to the App dashboard.
#[laravel::auth::page(home)]
pub async fn show(
    Authenticated(user): Authenticated<User>,
    Query(query): Query<Authorization>,
    request: Request,
) -> laravel::Result<HttpResponse> {
    let destination = query
        .return_to
        .as_deref()
        .and_then(Destination::parse)
        .unwrap_or_else(Destination::dashboard);
    if terms_review::for_another_account(query.account.as_deref(), &user) {
        let account = query.account.unwrap_or_default();
        return inertia::location(route!(
            terms_acceptances::create,
            "return" = destination.url(),
            "account" = account
        )?);
    }
    let session = request.session()?;

    match destination.product {
        Product::Website | Product::Accounts => return inertia::location(destination.url()),
        Product::App => {
            if !user.has_verified_email() {
                return inertia::location(route!(email_verification::show)?);
            }
            if !TermsAcceptance::is_current(&user).await? {
                return inertia::location(terms_review::review_url(Product::Accounts, &destination.url(), &user)?);
            }
        }
        Product::Admin => {
            if !user.is_administrator().await? {
                laravel::abort!(403, "Your account doesn't have access to CareerDocket administration.");
            }

            let confirmed_at = session.get::<i64>(PASSWORD_CONFIRMED_AT).unwrap_or(0);
            if laravel::now().timestamp().as_second() - confirmed_at > ADMIN_CONFIRMATION_SECONDS {
                return inertia::location(route!(password_confirmations::create, "return" = destination.url())?);
            }
        }
        _ => laravel::abort!(404),
    }

    let family = match session.get::<String>(handoff::FAMILY) {
        Some(family) => family,
        None => handoff::start_family(session)?,
    };
    let remember = session.get::<bool>(REMEMBER).unwrap_or(false);
    let callback = handoff::issue(&user, destination.product, &destination.path, &family, remember).await?;

    inertia::location(callback)
}
