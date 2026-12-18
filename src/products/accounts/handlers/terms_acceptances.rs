use laravel::inertia::Page;
use laravel::prelude::*;
use laravel::validation::ValidRequest;

use crate::config::domains::Product;
use crate::models::User;
use crate::products::terms_review::{self, AcceptTerms};

pub async fn create(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    terms_review::render(Product::Accounts, user).await
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    form: ValidRequest<AcceptTerms>,
) -> laravel::Result<Redirect> {
    terms_review::accept(Product::Accounts, user, form).await
}
