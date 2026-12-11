use laravel::inertia;
use laravel::prelude::*;
use laravel::time::civil::DateTime;

use crate::actions;
use crate::models::{ApplicationStatus, JobApplication, JobApplicationPolicy, User, UserPreference};
use crate::support::dates;

#[laravel::input]
#[validate(authenticated)]
pub struct StatusChange {
    status: ApplicationStatus,
    #[validate(date_format("%Y-%m-%dT%H:%M"))]
    effective_at: Option<String>,
    #[validate(max_length(2000))]
    explanation: Option<String>,
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    mut application: JobApplication,
    Valid(form): Valid<StatusChange>,
) -> laravel::Result<Redirect> {
    user.authorize(JobApplicationPolicy::manage, &application).await?;

    let timezone = UserPreference::for_user(&user).await?.timezone;
    let effective_at = match &form.effective_at {
        Some(text) => dates::at(DateTime::strptime("%Y-%m-%dT%H:%M", text)?, &timezone)?,
        None => laravel::now().timestamp(),
    };

    if effective_at > laravel::now().timestamp() {
        laravel::validation::invalid!(effective_at => "The status can't change in the future.");
    }

    actions::applications::change_status(&user, &mut application, form.status, effective_at, form.explanation).await?;

    inertia::flash("toast", "Status updated.")?;

    Ok(Redirect::back())
}
