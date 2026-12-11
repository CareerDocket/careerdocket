use laravel::inertia;
use laravel::model::update;
use laravel::prelude::*;
use laravel::time::Timestamp;
use laravel::validation::invalid;

use crate::audit;
use crate::models::{AdminPolicy, User};

pub async fn store(Authenticated(admin): Authenticated<User>, mut user: User) -> laravel::Result<Redirect> {
    admin.authorize(AdminPolicy::access, ()).await?;

    if user.id == admin.id {
        invalid!(user => "You can't suspend your own account.");
    }

    update!(user {
        suspended_at: laravel::now()
    })
    .await?;
    audit::record(
        "account_suspended",
        "Account suspended by an administrator",
        Some(admin.id),
        Some(user.id),
    )
    .await?;

    inertia::flash("toast", "Account suspended.")?;

    Ok(Redirect::back())
}

pub async fn destroy(Authenticated(admin): Authenticated<User>, mut user: User) -> laravel::Result<Redirect> {
    admin.authorize(AdminPolicy::access, ()).await?;

    update!(user {
        suspended_at: None::<Timestamp>
    })
    .await?;
    audit::record(
        "account_reinstated",
        "Account reinstated by an administrator",
        Some(admin.id),
        Some(user.id),
    )
    .await?;

    inertia::flash("toast", "Account reinstated.")?;

    Ok(Redirect::back())
}
