use laravel::auth::Auth;
use laravel::hash::Password;
use laravel::inertia::{self, HttpResponse, Page, props};
use laravel::prelude::*;
use laravel::validation::{Rule, Rules, ValidRequest, ValidatesRequest};

use crate::audit;
use crate::config::domains::Product;
use crate::http::ownership;
use crate::models::{TermsAcceptance, User};
use crate::products::{self, handoff};

#[laravel::input]
pub struct DeleteAccount {
    #[validate(required, current_password)]
    password: Password,
    #[validate(required, one_of("DELETE"))]
    confirmation: String,
    account: String,
}

impl ValidatesRequest for DeleteAccount {
    async fn authorize(request: &Request) -> laravel::Result<bool> {
        request.authenticated().await
    }

    async fn rules(&self, request: &Request, rules: Rules) -> laravel::Result<Rules> {
        // A form left open in another tab across a sign-out and sign-in must not delete the new account.
        let user_id = ownership::user_id(request).await?;

        Ok(rules.field(
            "account",
            [
                Rule::required(),
                Rule::one_of([user_id.to_string()])
                    .message("This page was opened for a different account. Reload it before deleting an account."),
            ],
        ))
    }
}

pub async fn edit(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    let acceptance = TermsAcceptance::latest(&user).await?;
    let current = TermsAcceptance::is_current(&user).await?;

    Ok(inertia::render(
        "accounts/settings/Account",
        props! {
            account => serde_json::json!({ "id": user.id.to_string(), "email": user.email }),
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
