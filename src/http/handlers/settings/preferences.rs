use laravel::db::Json;
use laravel::inertia::{self, Page, props};
use laravel::model::update;
use laravel::prelude::*;

use crate::models::{Appearance, EmploymentType, User, UserPreference, WorkplaceArrangement};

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
    #[serde(default)]
    #[validate(max_items(8))]
    preferred_employment_types: Vec<EmploymentType>,
    #[serde(default)]
    #[validate(max_items(4))]
    preferred_workplace_arrangements: Vec<WorkplaceArrangement>,
    /// One title per line...
    #[validate(max_length(2000))]
    target_job_titles: Option<String>,
    #[validate(required, min_value(1), max_value(90))]
    follow_up_after_days: i32,
    #[validate(required, min_value(1), max_value(180))]
    response_threshold_days: i32,
    #[serde(default)]
    email_reminders: bool,
    #[serde(default)]
    in_app_reminders: bool,
}

pub async fn edit(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    let preferences = UserPreference::for_user(&user).await?;

    Ok(inertia::render("settings/Preferences", props! { preferences }))
}

pub async fn update(
    Authenticated(user): Authenticated<User>,
    Valid(form): Valid<UpdatePreferences>,
) -> laravel::Result<Redirect> {
    let mut preferences = UserPreference::for_user(&user).await?;

    let employment_types = form
        .preferred_employment_types
        .iter()
        .map(enum_name)
        .collect::<Vec<_>>();
    let arrangements = form
        .preferred_workplace_arrangements
        .iter()
        .map(enum_name)
        .collect::<Vec<_>>();
    let titles = form
        .target_job_titles
        .as_deref()
        .unwrap_or_default()
        .lines()
        .map(|title| title.trim().to_owned())
        .filter(|title| !title.is_empty())
        .take(20)
        .collect::<Vec<_>>();

    update!(preferences {
        timezone: &form.timezone,
        locale: &form.locale,
        currency: &form.currency,
        date_format: &form.date_format,
        appearance: form.appearance,
        preferred_employment_types: Json(employment_types),
        preferred_workplace_arrangements: Json(arrangements),
        target_job_titles: Json(titles),
        follow_up_after_days: form.follow_up_after_days,
        response_threshold_days: form.response_threshold_days,
        email_reminders: form.email_reminders,
        in_app_reminders: form.in_app_reminders,
    })
    .await?;

    inertia::flash("toast", "Preferences saved.")?;

    Ok(Redirect::back())
}

fn enum_name(value: &impl serde::Serialize) -> String {
    serde_json::to_value(value)
        .ok()
        .and_then(|value| value.as_str().map(str::to_owned))
        .unwrap_or_default()
}
