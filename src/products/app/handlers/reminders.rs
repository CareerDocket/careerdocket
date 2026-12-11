use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::str::Uuid;
use laravel::time::civil::DateTime;
use laravel::validation::{Rule, Rules, ValidatesRequest};
use serde::Serialize;

use crate::http::ownership;
use crate::models::{JobApplication, Reminder, ReminderKind, ReminderPolicy, User, UserPreference};
use crate::support::{choices, dates};

#[laravel::input]
pub struct ReminderForm {
    kind: ReminderKind,
    #[validate(required, max_length(255))]
    title: String,
    #[validate(max_length(5000))]
    notes: Option<String>,
    #[validate(required, date_format("%Y-%m-%dT%H:%M"))]
    due_at: String,
    job_application_id: Option<Uuid>,
}

impl ValidatesRequest for ReminderForm {
    async fn authorize(request: &Request) -> laravel::Result<bool> {
        request.authenticated().await
    }

    async fn rules(&self, request: &Request, rules: Rules) -> laravel::Result<Rules> {
        let user_id = ownership::user_id(request).await?;

        Ok(rules.field(
            "job_application_id",
            [Rule::exists(JobApplication::id).filter(JobApplication::user_id.eq(user_id))],
        ))
    }
}

#[laravel::query]
#[derive(Serialize)]
pub struct ReminderFilters {
    #[serde(default)]
    completed: bool,
}

pub async fn index(
    Authenticated(user): Authenticated<User>,
    Query(filters): Query<ReminderFilters>,
) -> laravel::Result<Page> {
    let query = Reminder::query()
        .filter(Reminder::user_id.eq(user.id))
        .with(Reminder::application.with((JobApplication::opportunity, JobApplication::employer)));

    let query = if filters.completed {
        query
            .filter(Reminder::completed_at.is_not_null())
            .order_by(Reminder::completed_at.desc())
    } else {
        query
            .filter(Reminder::completed_at.is_null())
            .order_by(Reminder::due_at)
    };

    let reminders = query.order_by(Reminder::id).paginate(50).await?.appends(&filters);
    let timezone = UserPreference::for_user(&user).await?.timezone;

    Ok(inertia::render(
        "app/reminders/Index",
        props! { reminders, filters, timezone, applications => choices::applications(&user).await? },
    ))
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    Valid(form): Valid<ReminderForm>,
) -> laravel::Result<Redirect> {
    let timezone = UserPreference::for_user(&user).await?.timezone;
    let due_at = dates::at(DateTime::strptime("%Y-%m-%dT%H:%M", &form.due_at)?, &timezone)?;

    create!(Reminder {
        user_id: user.id,
        kind: form.kind,
        title: &form.title,
        notes: form.notes,
        due_at,
        job_application_id: form.job_application_id,
    })
    .await?;

    inertia::flash("toast", "Reminder added.")?;

    Ok(Redirect::back())
}

pub async fn update(
    Authenticated(user): Authenticated<User>,
    mut reminder: Reminder,
    Valid(form): Valid<ReminderForm>,
) -> laravel::Result<Redirect> {
    user.authorize(ReminderPolicy::manage, &reminder).await?;

    let timezone = UserPreference::for_user(&user).await?.timezone;
    let due_at = dates::at(DateTime::strptime("%Y-%m-%dT%H:%M", &form.due_at)?, &timezone)?;
    let rescheduled = due_at != reminder.due_at;

    update!(reminder {
        kind: form.kind,
        title: &form.title,
        notes: form.notes,
        due_at,
        job_application_id: form.job_application_id,
    })
    .await?;

    if rescheduled {
        update!(reminder { notified_at: None }).await?;
    }

    inertia::flash("toast", "Reminder saved.")?;

    Ok(Redirect::back())
}

pub async fn destroy(Authenticated(user): Authenticated<User>, reminder: Reminder) -> laravel::Result<Redirect> {
    user.authorize(ReminderPolicy::manage, &reminder).await?;

    reminder.delete().await?;

    inertia::flash("toast", "Reminder deleted.")?;

    Ok(Redirect::back())
}
