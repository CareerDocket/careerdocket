use laravel::auth::Auth;
use laravel::hash::Password;
use laravel::inertia::{self, HttpResponse, Page, props};
use laravel::prelude::*;
use laravel::validation::ValidRequest;

use crate::audit;
use crate::config::domains::Product;
use crate::models::{TermsAcceptance, User};
use crate::products::{self, handoff};

#[laravel::input]
#[validate(authenticated)]
pub struct DeleteAccount {
    #[validate(required, current_password)]
    password: Password,
    #[validate(required, one_of("DELETE"))]
    confirmation: String,
}

pub async fn edit(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    let acceptance = TermsAcceptance::latest(&user).await?;
    let current = TermsAcceptance::is_current(&user).await?;

    Ok(inertia::render(
        "accounts/settings/Account",
        props! {
            termsAcceptance => acceptance.map(|acceptance| serde_json::json!({
                "current": current,
                "version": acceptance.terms_version,
                "privacyPolicyVersion": acceptance.privacy_policy_version,
                "acceptedAt": acceptance.accepted_at,
            })),
        },
    ))
}

/// Deletes the account and, through cascading foreign keys, every record the user owns...
pub async fn destroy(auth: Auth<User>, request: ValidRequest<DeleteAccount>) -> laravel::Result<HttpResponse> {
    let (_form, request) = request.into_parts();
    let user = auth.user().await?.or_abort(401)?;
    let id = user.id;

    if let Some(family) = request.session()?.get::<String>(handoff::FAMILY) {
        handoff::revoke(&family).await?;
    }

    auth.logout().await?;
    user.delete().await?;
    audit::record(
        "account_deleted",
        "Account and its records deleted by the account holder",
        None,
        Some(id),
    )
    .await?;

    inertia::location(products::url(Product::Website, "/"))
}
