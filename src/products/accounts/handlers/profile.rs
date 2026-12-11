use laravel::auth::EmailVerification;
use laravel::inertia::{self, Page, props};
use laravel::model::update;
use laravel::prelude::*;

use crate::models::User;

#[laravel::input]
#[validate(authenticated)]
pub struct UpdateProfile {
    #[validate(required, max_length(255))]
    name: String,
    #[transform(lowercase)]
    #[validate(required, email, max_length(255), unique(User::email, ignore = user))]
    email: String,
}

pub async fn edit(Authenticated(user): Authenticated<User>) -> Page {
    inertia::render(
        "accounts/settings/Profile",
        props! {
            name => &user.name,
            email => &user.email,
            emailVerified => user.email_verified_at.is_some(),
        },
    )
}

pub async fn update(
    Authenticated(mut user): Authenticated<User>,
    verification: EmailVerification<User>,
    Valid(form): Valid<UpdateProfile>,
) -> laravel::Result<Redirect> {
    if form.email != user.email {
        update!(user {
            name: &form.name,
            email: &form.email,
            email_verified_at: None
        })
        .await?;
        verification.send_link(&user).await?;
    } else {
        update!(user { name: &form.name }).await?;
    }

    inertia::flash("toast", "Profile saved.")?;

    Ok(Redirect::back())
}
