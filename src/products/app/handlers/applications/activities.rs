use laravel::inertia;
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::str::Uuid;
use laravel::time::civil::{Date, DateTime};
use laravel::validation::{Rule, Rules, ValidatesRequest, invalid};

use crate::actions;
use crate::http::ownership;
use crate::models::{
    ActivityKind, ApplicationActivity, ApplicationActivityPolicy, EmployerContact, JobApplication,
    JobApplicationPolicy, ResponseType, User, UserPreference,
};
use crate::support::dates;

#[laravel::input]
pub struct ActivityForm {
    kind: ActivityKind,
    response_type: Option<ResponseType>,
    #[validate(required, date_format("%Y-%m-%dT%H:%M"))]
    occurred_at: String,
    #[validate(max_length(10000))]
    description: Option<String>,
    employer_contact_id: Option<Uuid>,
    #[validate(max_length(255))]
    follow_up_action: Option<String>,
    follow_up_on: Option<Date>,
}

impl ValidatesRequest for ActivityForm {
    async fn authorize(request: &Request) -> laravel::Result<bool> {
        request.authenticated().await
    }

    async fn rules(&self, request: &Request, rules: Rules) -> laravel::Result<Rules> {
        let user_id = ownership::user_id(request).await?;

        Ok(rules.field(
            "employer_contact_id",
            [Rule::exists(EmployerContact::id).filter(EmployerContact::user_id.eq(user_id))],
        ))
    }
}

impl ActivityForm {
    async fn occurred_at(&self, user: &User) -> laravel::Result<laravel::time::Timestamp> {
        let timezone = UserPreference::for_user(user).await?.timezone;
        let occurred_at = dates::at(DateTime::strptime("%Y-%m-%dT%H:%M", &self.occurred_at)?, &timezone)?;

        if occurred_at > laravel::now().timestamp() {
            invalid!(occurred_at => "Record activities once they've happened. Use reminders for future plans.");
        }

        Ok(occurred_at)
    }

    fn response_type(&self) -> ResponseType {
        self.response_type.unwrap_or_else(|| self.kind.default_response_type())
    }
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    application: JobApplication,
    Valid(form): Valid<ActivityForm>,
) -> laravel::Result<Redirect> {
    user.authorize(JobApplicationPolicy::manage, &application).await?;

    let occurred_at = form.occurred_at(&user).await?;

    create!(ApplicationActivity {
        user_id: user.id,
        application: &application,
        kind: form.kind,
        response_type: form.response_type(),
        occurred_at,
        description: form.description,
        employer_contact_id: form.employer_contact_id,
        follow_up_action: form.follow_up_action,
        follow_up_on: form.follow_up_on,
    })
    .await?;

    actions::reminders::sync_application(&application).await?;

    inertia::flash("toast", "Activity recorded.")?;

    Ok(Redirect::back())
}

/// Corrections keep the original `created_at`, and `updated_at` shows when the entry changed...
pub async fn update(
    Authenticated(user): Authenticated<User>,
    mut activity: ApplicationActivity,
    Valid(form): Valid<ActivityForm>,
) -> laravel::Result<Redirect> {
    user.authorize(ApplicationActivityPolicy::manage, &activity).await?;

    let occurred_at = form.occurred_at(&user).await?;
    let response_type = form.response_type();

    update!(activity {
        kind: form.kind,
        response_type,
        occurred_at,
        description: form.description,
        employer_contact_id: form.employer_contact_id,
        follow_up_action: form.follow_up_action,
        follow_up_on: form.follow_up_on,
    })
    .await?;

    let application = JobApplication::find_or_fail(activity.job_application_id).await?;
    actions::reminders::sync_application(&application).await?;

    inertia::flash("toast", "Activity updated.")?;

    Ok(Redirect::back())
}

pub async fn destroy(
    Authenticated(user): Authenticated<User>,
    activity: ApplicationActivity,
) -> laravel::Result<Redirect> {
    user.authorize(ApplicationActivityPolicy::manage, &activity).await?;

    let application_id = activity.job_application_id;
    activity.delete().await?;

    let application = JobApplication::find_or_fail(application_id).await?;
    actions::reminders::sync_application(&application).await?;

    inertia::flash("toast", "Activity removed.")?;

    Ok(Redirect::back())
}
