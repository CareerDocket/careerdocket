use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::str::Uuid;
use serde::Serialize;

use crate::models::{AdminPolicy, User};

#[laravel::query]
#[derive(Serialize)]
pub struct UserFilters {
    #[validate(max_length(100))]
    search: Option<String>,
    #[default = 1]
    #[validate(min_value(1))]
    page: u32,
}

#[derive(Serialize)]
struct Account {
    id: Uuid,
    name: String,
    email: String,
    verified: bool,
    suspended: bool,
    created_at: laravel::time::Timestamp,
}

pub async fn index(
    Authenticated(user): Authenticated<User>,
    Query(filters): Query<UserFilters>,
) -> laravel::Result<Page> {
    user.authorize(AdminPolicy::access, ()).await?;

    let users = User::query()
        .filter(
            filters
                .search
                .as_ref()
                .map(|term| User::email.contains(term) | User::name.contains(term)),
        )
        .order_by(User::created_at.desc())
        .order_by(User::id.desc())
        .paginate(50)
        .await?
        .appends(&filters)
        .map(|u| Account {
            id: u.id,
            verified: u.email_verified_at.is_some(),
            suspended: u.suspended_at.is_some(),
            name: u.name,
            email: u.email,
            created_at: u.created_at,
        });

    Ok(inertia::render("admin/Users", props! { users, filters }))
}
