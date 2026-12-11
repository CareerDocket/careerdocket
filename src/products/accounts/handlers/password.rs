use laravel::auth::Auth;
use laravel::hash::Password;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;

use crate::audit;
use crate::models::User;

#[laravel::input]
#[validate(authenticated)]
pub struct UpdatePassword {
    #[validate(required, current_password)]
    current_password: Password,
    #[validate(required, password, confirmed)]
    password: Password,
}

pub async fn edit() -> Page {
    inertia::render("accounts/settings/Password", props! {})
}

/// Changing the password also signs the user out of every other device...
pub async fn update(auth: Auth<User>, Valid(form): Valid<UpdatePassword>) -> laravel::Result<Redirect> {
    auth.update_password(&form.password).await?;
    audit::record("password_changed", "Password changed", auth.id().await?, None).await?;

    inertia::flash("toast", "Password updated. Your other sessions have been signed out.")?;

    Ok(Redirect::back())
}
