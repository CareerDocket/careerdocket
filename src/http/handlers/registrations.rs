use laravel::auth::{Auth, EmailVerification};
use laravel::hash::Password;
use laravel::inertia::{self, Page, props};
use laravel::model::create;
use laravel::prelude::*;

use crate::audit;
use crate::http::handlers::dashboard;
use crate::models::{User, UserPreference};

#[laravel::input]
#[validate(anyone)]
pub struct Registration {
    #[validate(required, max_length(255))]
    name: String,
    #[transform(lowercase)]
    #[validate(required, email, max_length(255), unique(User::email))]
    email: String,
    #[validate(required, password, confirmed)]
    password: Password,
    #[validate(timezone)]
    timezone: Option<String>,
}

pub async fn create() -> Page {
    inertia::render("auth/Register", props! {})
}

pub async fn store(
    auth: Auth<User>,
    verification: EmailVerification<User>,
    Valid(form): Valid<Registration>,
) -> laravel::Result<Redirect> {
    let user = create!(User {
        name: &form.name,
        email: &form.email,
        password: &form.password,
    })
    .await?;

    create!(UserPreference {
        user: &user,
        timezone: form.timezone.as_deref().unwrap_or("UTC"),
    })
    .await?;

    auth.login(&user).await?;
    audit::record("registered", "Account registered", Some(user.id), None).await?;
    verification.send_link(&user).await?;

    Ok(redirect!(dashboard::show))
}
