use laravel::auth::Auth;
use laravel::hash::Password;
use laravel::inertia::{self, HttpResponse, Page, props};
use laravel::prelude::*;
use laravel::rate_limit::{self, Limit};
use laravel::validation::{ValidRequest, invalid};

use super::authorizations;
use crate::audit;
use crate::models::User;
use crate::products::handoff;

#[laravel::input]
#[validate(anyone)]
pub struct Login {
    #[transform(lowercase)]
    #[validate(required, email, max_length(255))]
    email: String,
    #[validate(required)]
    password: Password,
    #[serde(default)]
    remember: bool,
}

#[laravel::auth::page(login)]
pub async fn create() -> Page {
    inertia::render("accounts/auth/Login", props! {})
}

pub async fn store(auth: Auth<User>, login: ValidRequest<Login>) -> laravel::Result<Redirect> {
    let limit = Limit::per_minute(5);
    let key = format!("login:{}|{}", login.email, login.request().ip());

    rate_limit::check(&key, limit).await??;

    let Some(user) = auth.validate(&login.email, &login.password).await? else {
        rate_limit::hit(&key, limit).await?;
        audit::record("login_failed", "Failed sign-in attempt", None, None).await?;
        invalid!(email => "These credentials do not match our records.");
    };

    if user.is_suspended() {
        audit::record(
            "login_blocked",
            "Sign-in refused for a suspended account",
            None,
            Some(user.id),
        )
        .await?;
        invalid!(email => "This account has been suspended. Contact the site administrator.");
    }

    rate_limit::clear(&key).await?;
    auth.login(&user).remember(login.remember).await?;
    audit::record("login", "Signed in", Some(user.id), None).await?;

    let session = login.request().session()?;
    handoff::start_family(session)?;
    session.put(authorizations::REMEMBER, login.remember);

    Ok(Redirect::intended(authorizations::show, ()))
}

/// Signing out of Accounts signs out of every product in this sign-in...
pub async fn destroy(auth: Auth<User>, request: Request) -> laravel::Result<HttpResponse> {
    if let Some(id) = auth.id().await? {
        audit::record("logout", "Signed out", Some(id), None).await?;
    }

    handoff::sign_out(auth, &request).await
}
