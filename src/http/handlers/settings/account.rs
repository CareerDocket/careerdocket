use laravel::auth::Auth;
use laravel::hash::Password;
use laravel::inertia::{self, Inertia, Page, props};
use laravel::prelude::*;

use crate::audit;
use crate::models::User;

#[laravel::input]
#[validate(authenticated)]
pub struct DeleteAccount {
    #[validate(required, current_password)]
    password: Password,
    #[validate(required, one_of("DELETE"))]
    confirmation: String,
}

pub async fn edit() -> Page {
    inertia::render("settings/Account", props! {})
}

/// Deletes the account and, through cascading foreign keys, every record the user owns...
pub async fn destroy(
    auth: Auth<User>,
    inertia: Inertia,
    Valid(_form): Valid<DeleteAccount>,
) -> laravel::Result<Redirect> {
    let user = auth.user().await?.or_abort(401)?;

    let id = user.id;

    auth.logout().await?;
    user.delete().await?;
    audit::record(
        "account_deleted",
        "Account and its records deleted by the account holder",
        None,
        Some(id),
    )
    .await?;

    inertia.clear_history();

    Ok(Redirect::to("/").with("status", "Your account and all of its records have been deleted."))
}
