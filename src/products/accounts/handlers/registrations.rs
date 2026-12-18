use laravel::auth::{Auth, EmailVerification};
use laravel::db;
use laravel::hash::Password;
use laravel::inertia::{self, Page, props};
use laravel::model::create;
use laravel::prelude::*;
use laravel::validation::{Rules, ValidRequest, ValidatesRequest};

use super::email_verification;
use crate::models::{AcceptanceContext, TermsAcceptance, User, UserPreference};
use crate::products::handoff;
use crate::{audit, legal};

#[laravel::input]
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
    #[serde(default)]
    #[validate(accepted.message("Please agree to the Terms of Service to create an account."))]
    terms: bool,
    terms_version: String,
    privacy_policy_version: String,
}

impl ValidatesRequest for Registration {
    async fn authorize(_request: &Request) -> laravel::Result<bool> {
        Ok(true)
    }

    async fn rules(&self, _request: &Request, rules: Rules) -> laravel::Result<Rules> {
        Ok(legal::current_version_rules(rules))
    }
}

pub async fn create() -> Page {
    inertia::render("accounts/auth/Register", props! {})
}

pub async fn store(
    auth: Auth<User>,
    verification: EmailVerification<User>,
    request: ValidRequest<Registration>,
) -> laravel::Result<Redirect> {
    let (form, request) = request.into_parts();

    // An account never exists without the acceptance it registered with.
    let user = db::transaction(async |_| {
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
        TermsAcceptance::record(&user, AcceptanceContext::Registration).await?;

        Ok(user)
    })
    .await?;

    auth.login(&user).await?;
    audit::record("registered", "Account registered", Some(user.id), None).await?;
    handoff::start_family(request.session()?)?;
    verification.send_link(&user).await?;

    Ok(redirect!(email_verification::show))
}
