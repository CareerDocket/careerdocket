use laravel::inertia::{self, Page, props};
use laravel::model::update;
use laravel::prelude::*;

use crate::models::{Appearance, User, UserPreference};

/// Account-wide preferences that every product uses. Job-search preferences live in the App.
#[laravel::input]
#[validate(authenticated)]
pub struct UpdatePreferences {
    #[validate(required, timezone)]
    timezone: String,
    #[validate(required, one_of("en"))]
    locale: String,
    #[transform(uppercase)]
    #[validate(required, regex(r"\A[A-Z]{3}\z"))]
    currency: String,
    #[validate(required, one_of("%b %-d, %Y", "%Y-%m-%d", "%m/%d/%Y", "%d/%m/%Y"))]
    date_format: String,
    appearance: Appearance,
}

pub async fn edit(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    let preferences = UserPreference::for_user(&user).await?;

    Ok(inertia::render("accounts/settings/Preferences", props! { preferences }))
}

pub async fn update(
    Authenticated(user): Authenticated<User>,
    Valid(form): Valid<UpdatePreferences>,
) -> laravel::Result<Redirect> {
    let mut preferences = UserPreference::for_user(&user).await?;

    update!(preferences {
        timezone: &form.timezone,
        locale: &form.locale,
        currency: &form.currency,
        date_format: &form.date_format,
        appearance: form.appearance,
    })
    .await?;

    inertia::flash("toast", "Preferences saved.")?;

    Ok(Redirect::back())
}
