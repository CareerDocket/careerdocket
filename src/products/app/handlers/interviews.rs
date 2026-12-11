use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::str::Uuid;
use laravel::time::civil::{Date, DateTime};
use laravel::validation::{Rule, Rules, ValidatesRequest};
use serde::Serialize;

use crate::actions;
use crate::http::ownership;
use crate::models::{
    Interview, InterviewKind, InterviewPolicy, InterviewStatus, JobApplication, JobApplicationPolicy, ThankYouStatus,
    User, UserPreference,
};
use crate::support::{choices, dates};

#[laravel::input]
pub struct InterviewForm {
    #[validate(required)]
    job_application_id: Uuid,
    #[validate(required, date_format("%Y-%m-%dT%H:%M"))]
    scheduled_at: String,
    #[validate(required, timezone)]
    timezone: String,
    #[validate(min_value(5), max_value(1440))]
    duration_minutes: Option<i32>,
    kind: InterviewKind,
    #[validate(max_length(255))]
    stage: Option<String>,
    status: InterviewStatus,
    #[validate(max_length(2000))]
    interviewers: Option<String>,
    #[validate(max_length(255))]
    location: Option<String>,
    #[validate(url, max_length(2048))]
    meeting_url: Option<String>,
    #[validate(max_length(20000))]
    preparation_notes: Option<String>,
    #[validate(max_length(20000))]
    questions_asked: Option<String>,
    #[validate(max_length(20000))]
    follow_up_notes: Option<String>,
    #[validate(max_length(255))]
    outcome: Option<String>,
    expected_response_on: Option<Date>,
    thank_you_status: ThankYouStatus,
}

impl ValidatesRequest for InterviewForm {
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

impl InterviewForm {
    fn scheduled_at(&self) -> laravel::Result<laravel::time::Timestamp> {
        dates::at(
            DateTime::strptime("%Y-%m-%dT%H:%M", &self.scheduled_at)?,
            &self.timezone,
        )
    }
}

#[laravel::query]
#[derive(Serialize)]
pub struct InterviewFilters {
    #[serde(default)]
    past: bool,
}

#[laravel::query]
pub struct NewInterview {
    application_id: Option<Uuid>,
}

pub async fn index(
    Authenticated(user): Authenticated<User>,
    Query(filters): Query<InterviewFilters>,
) -> laravel::Result<Page> {
    let now = laravel::now().timestamp();
    let mut query = Interview::query()
        .filter(Interview::user_id.eq(user.id))
        .with(Interview::application.with((JobApplication::opportunity, JobApplication::employer)));

    query = if filters.past {
        query
            .filter(Interview::scheduled_at.lt(now))
            .order_by(Interview::scheduled_at.desc())
    } else {
        query
            .filter(Interview::scheduled_at.ge(now))
            .order_by(Interview::scheduled_at)
    };

    let interviews = query.order_by(Interview::id).paginate(25).await?.appends(&filters);

    Ok(inertia::render("app/interviews/Index", props! { interviews, filters }))
}

pub async fn create(
    Authenticated(user): Authenticated<User>,
    Query(defaults): Query<NewInterview>,
) -> laravel::Result<Page> {
    let preferences = UserPreference::for_user(&user).await?;

    Ok(inertia::render(
        "app/interviews/Form",
        props! {
            interview => None::<Interview>,
            applicationId => defaults.application_id,
            timezone => preferences.timezone,
            applications => choices::applications(&user).await?,
        },
    ))
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    Valid(form): Valid<InterviewForm>,
) -> laravel::Result<Redirect> {
    let application = JobApplication::find_or_fail(form.job_application_id).await?;
    user.authorize(JobApplicationPolicy::manage, &application).await?;

    let interview = create!(Interview {
        user_id: user.id,
        application: &application,
        scheduled_at: form.scheduled_at()?,
        timezone: &form.timezone,
        duration_minutes: form.duration_minutes,
        kind: form.kind,
        stage: form.stage,
        status: form.status,
        interviewers: form.interviewers,
        location: form.location,
        meeting_url: form.meeting_url,
        preparation_notes: form.preparation_notes,
        questions_asked: form.questions_asked,
        follow_up_notes: form.follow_up_notes,
        outcome: form.outcome,
        expected_response_on: form.expected_response_on,
        thank_you_status: form.thank_you_status,
    })
    .await?;

    actions::reminders::sync_interview(&interview).await?;

    inertia::flash("toast", "Interview saved.")?;

    Ok(redirect!(
        crate::products::app::handlers::applications::show,
        &application
    ))
}

pub async fn edit(Authenticated(user): Authenticated<User>, interview: Interview) -> laravel::Result<Page> {
    user.authorize(InterviewPolicy::manage, &interview).await?;

    Ok(inertia::render(
        "app/interviews/Form",
        props! {
            applicationId => Some(interview.job_application_id),
            timezone => interview.timezone.clone(),
            interview => Some(interview),
            applications => choices::applications(&user).await?,
        },
    ))
}

pub async fn update(
    Authenticated(user): Authenticated<User>,
    mut interview: Interview,
    Valid(form): Valid<InterviewForm>,
) -> laravel::Result<Redirect> {
    user.authorize(InterviewPolicy::manage, &interview).await?;

    let scheduled_at = form.scheduled_at()?;

    update!(interview {
        job_application_id: form.job_application_id,
        scheduled_at,
        timezone: &form.timezone,
        duration_minutes: form.duration_minutes,
        kind: form.kind,
        stage: form.stage,
        status: form.status,
        interviewers: form.interviewers,
        location: form.location,
        meeting_url: form.meeting_url,
        preparation_notes: form.preparation_notes,
        questions_asked: form.questions_asked,
        follow_up_notes: form.follow_up_notes,
        outcome: form.outcome,
        expected_response_on: form.expected_response_on,
        thank_you_status: form.thank_you_status,
    })
    .await?;

    actions::reminders::sync_interview(&interview).await?;

    inertia::flash("toast", "Interview saved.")?;

    Ok(redirect!(
        crate::products::app::handlers::applications::show,
        interview.job_application_id
    ))
}

pub async fn destroy(Authenticated(user): Authenticated<User>, interview: Interview) -> laravel::Result<Redirect> {
    user.authorize(InterviewPolicy::manage, &interview).await?;

    interview.delete().await?;

    inertia::flash("toast", "Interview removed.")?;

    Ok(Redirect::back())
}
