use laravel::hash::Password;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::validation::ValidRequest;

use super::authorizations::{self, PASSWORD_CONFIRMED_AT};
use crate::products::Destination;

#[laravel::query]
pub struct Confirmation {
    #[serde(rename = "return")]
    return_to: Option<String>,
}

#[laravel::input]
#[validate(authenticated)]
pub struct ConfirmPassword {
    #[validate(required, current_password)]
    password: Password,
    #[serde(rename = "return")]
    return_to: Option<String>,
}

/// Asks for the password again before sensitive areas such as administration.
pub async fn create(Query(query): Query<Confirmation>) -> Page {
    let return_to = query.return_to.filter(|url| Destination::parse(url).is_some());

    inertia::render("accounts/auth/ConfirmPassword", props! { returnTo => return_to })
}

pub async fn store(form: ValidRequest<ConfirmPassword>) -> laravel::Result<Redirect> {
    form.request()
        .session()?
        .put(PASSWORD_CONFIRMED_AT, laravel::now().timestamp().as_second());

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
