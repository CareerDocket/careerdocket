use laravel::auth::Auth;
use laravel::inertia::HttpResponse;
use laravel::prelude::*;

use crate::config::domains::Product;
use crate::models::User;
use crate::products::handoff;

#[laravel::query]
pub struct Callback {
    #[default]
    code: String,
}

/// Completes sign-in to administration from Accounts.
pub async fn create(
    auth: Auth<User>,
    Query(callback): Query<Callback>,
    request: Request,
) -> laravel::Result<HttpResponse> {
    handoff::complete(Product::Admin, auth, &request, &callback.code).await
}

pub async fn destroy(auth: Auth<User>, request: Request) -> laravel::Result<HttpResponse> {
    handoff::sign_out(auth, &request).await
}
