pub mod activities;
pub mod status_changes;

use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::time::civil::Date;
use laravel::validation::{Rule, Rules, ValidatesRequest, invalid};
use serde::Serialize;

use crate::actions;
use crate::http::ownership;
use crate::models::{
    ApplicationActivity, ApplicationMethod, ApplicationStatus, ApplicationStatusChange, Campaign, EmployerContact,
    EmploymentBarrier, Interview, JobApplication, JobApplicationPolicy, Opportunity, OpportunityPolicy, Reminder, User,
};
use crate::support::choices;

#[laravel::input(fills = JobApplication)]
pub struct NewApplication {
    #[validate(required)]
    #[fill(skip)]
    opportunity_id: u64,
    campaign_id: Option<u64>,
    status: ApplicationStatus,
    #[validate(today_or_before)]
    submitted_on: Option<Date>,
    method: ApplicationMethod,
    #[validate(max_length(255))]
    referral_source: Option<String>,
    #[validate(max_length(255))]
    resume_version: Option<String>,
    #[validate(max_length(255))]
    cover_letter_version: Option<String>,
    #[validate(max_length(10000))]
    notes: Option<String>,
    expected_response_on: Option<Date>,
    follow_up_on: Option<Date>,
    #[serde(default = "enabled")]
    reminders_enabled: bool,
}

impl ValidatesRequest for NewApplication {
    async fn authorize(request: &Request) -> laravel::Result<bool> {
        Ok(request.authenticated().await?)
    }

    async fn rules(&self, request: &Request, rules: Rules) -> laravel::Result<Rules> {
        let user_id = ownership::user_id(request).await?;

        Ok(rules
            .field(
                "opportunity_id",
                [Rule::exists(Opportunity::id).filter(Opportunity::user_id.eq(user_id))],
            )
            .field(
                "campaign_id",
                [Rule::exists(Campaign::id).filter(Campaign::user_id.eq(user_id))],
            ))
    }
}

/// Editing details; the status changes through its own form so history stays complete...
#[laravel::input(fills = JobApplication)]
pub struct ApplicationDetails {
    campaign_id: Option<u64>,
    #[validate(today_or_before)]
    submitted_on: Option<Date>,
    method: ApplicationMethod,
    #[validate(max_length(255))]
    referral_source: Option<String>,
    #[validate(max_length(255))]
    resume_version: Option<String>,
    #[validate(max_length(255))]
    cover_letter_version: Option<String>,
    #[validate(max_length(10000))]
    notes: Option<String>,
    expected_response_on: Option<Date>,
    follow_up_on: Option<Date>,
    closed_on: Option<Date>,
    #[validate(max_length(5000))]
    closing_reason: Option<String>,
    #[validate(max_length(10000))]
    offer_details: Option<String>,
    #[serde(default)]
    reminders_enabled: bool,
}

impl ValidatesRequest for ApplicationDetails {
    async fn authorize(request: &Request) -> laravel::Result<bool> {
        Ok(request.authenticated().await?)
    }

    async fn rules(&self, request: &Request, rules: Rules) -> laravel::Result<Rules> {
        let user_id = ownership::user_id(request).await?;

        Ok(rules.field(
            "campaign_id",
            [Rule::exists(Campaign::id).filter(Campaign::user_id.eq(user_id))],
        ))
    }
}

fn enabled() -> bool {
    true
}

#[derive(Clone, Copy, Debug, Serialize, serde::Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum ApplicationSort {
    Newest,
    Oldest,
    Updated,
}

#[laravel::query]
#[derive(Serialize)]
pub struct ApplicationFilters {
    #[validate(max_length(100))]
    search: Option<String>,
    status: Option<ApplicationStatus>,
    #[serde(default)]
    open: bool,
    campaign_id: Option<u64>,
    employer_id: Option<u64>,
    from: Option<Date>,
    to: Option<Date>,
    sort: Option<ApplicationSort>,
    #[default = 1]
    #[validate(min_value(1))]
    page: u32,
}

#[laravel::query]
pub struct NewApplicationDefaults {
    opportunity_id: Option<u64>,
}

pub async fn index(
    Authenticated(user): Authenticated<User>,
    Query(filters): Query<ApplicationFilters>,
) -> laravel::Result<Page> {
    let mut query = JobApplication::query()
        .filter(JobApplication::user_id.eq(user.id))
        .filter(filters.status.map(|status| JobApplication::status.eq(status)))
        .filter(
            filters
                .open
                .then(|| JobApplication::status.is_not_in(ApplicationStatus::CLOSED)),
        )
        .filter(filters.campaign_id.map(|id| JobApplication::campaign_id.eq(id)))
        .filter(filters.employer_id.map(|id| JobApplication::employer_id.eq(id)))
        .filter(filters.from.map(|date| JobApplication::submitted_on.ge(date)))
        .filter(filters.to.map(|date| JobApplication::submitted_on.le(date)));

    if let Some(term) = &filters.search {
        let opportunities = Opportunity::query()
            .filter(Opportunity::user_id.eq(user.id))
            .join("employers", crate::models::Employer::id.eq(Opportunity::employer_id))
            .filter(
                Opportunity::title.contains(term)
                    | Opportunity::description.contains(term)
                    | crate::models::Employer::name.contains(term),
            )
            .select_column(Opportunity::id);
        query =
            query.filter(JobApplication::opportunity_id.is_in(opportunities) | JobApplication::notes.contains(term));
    }

    query = match filters.sort.unwrap_or(ApplicationSort::Newest) {
        ApplicationSort::Newest => query
            .order_by(JobApplication::submitted_on.desc())
            .order_by(JobApplication::id.desc()),
        ApplicationSort::Oldest => query
            .order_by(JobApplication::submitted_on)
            .order_by(JobApplication::id),
        ApplicationSort::Updated => query
            .order_by(JobApplication::updated_at.desc())
            .order_by(JobApplication::id.desc()),
    };

    let applications = query
        .with((
            JobApplication::opportunity,
            JobApplication::employer,
            JobApplication::campaign,
        ))
        .paginate(25)
        .await?
        .appends(&filters);

    Ok(inertia::render(
        "applications/Index",
        props! {
            applications,
            filters,
            employers => choices::employers(&user).await?,
            campaigns => choices::campaigns(&user).await?,
        },
    ))
}

pub async fn create(
    Authenticated(user): Authenticated<User>,
    Query(defaults): Query<NewApplicationDefaults>,
) -> laravel::Result<Page> {
    let opportunity = match defaults.opportunity_id {
        Some(id) => Opportunity::first_where(Opportunity::id.eq(id) & Opportunity::user_id.eq(user.id)).await?,
        None => None,
    };

    Ok(inertia::render(
        "applications/Create",
        props! {
            opportunityId => opportunity.as_ref().map(|o| o.id),
            campaignId => opportunity.and_then(|o| o.campaign_id),
            today => laravel::time::today(),
            opportunities => choices::opportunities(&user).await?,
            campaigns => choices::campaigns(&user).await?,
        },
    ))
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    Valid(form): Valid<NewApplication>,
) -> laravel::Result<Redirect> {
    let mut opportunity = Opportunity::find_or_fail(form.opportunity_id).await?;
    user.authorize(OpportunityPolicy::manage, &opportunity).await?;

    if form.submitted_on.is_none() && !ApplicationStatus::NOT_YET_SUBMITTED.contains(&form.status) {
        invalid!(submitted_on => "Enter the date you submitted this application.");
    }

    let campaign_id = form.campaign_id.or(opportunity.campaign_id);
    let pending = create!(JobApplication {
        user: &user,
        opportunity: &opportunity,
        employer_id: opportunity.employer_id,
        ..form
    });
    let mut application = actions::applications::submit(&user, &mut opportunity, pending).await?;

    if application.campaign_id.is_none() && campaign_id.is_some() {
        update!(application {
            campaign_id: campaign_id
        })
        .await?;
    }

    inertia::flash("toast", "Application recorded.")?;

    Ok(redirect!(show, &application))
}

pub async fn show(Authenticated(user): Authenticated<User>, application: JobApplication) -> laravel::Result<Page> {
    user.authorize(JobApplicationPolicy::manage, &application).await?;

    let application = JobApplication::query()
        .with((
            JobApplication::opportunity,
            JobApplication::employer,
            JobApplication::campaign,
        ))
        .find_or_fail(application.id)
        .await?;
    let history = ApplicationStatusChange::query()
        .filter(ApplicationStatusChange::job_application_id.eq(application.id))
        .order_by(ApplicationStatusChange::effective_at.desc())
        .order_by(ApplicationStatusChange::id.desc())
        .get()
        .await?;
    let activities = ApplicationActivity::query()
        .filter(ApplicationActivity::job_application_id.eq(application.id))
        .with(ApplicationActivity::employer_contact)
        .order_by(ApplicationActivity::occurred_at.desc())
        .order_by(ApplicationActivity::id.desc())
        .get()
        .await?;
    let interviews = Interview::query()
        .filter(Interview::job_application_id.eq(application.id))
        .order_by(Interview::scheduled_at.desc())
        .get()
        .await?;
    let barriers = EmploymentBarrier::query()
        .filter(
            (EmploymentBarrier::job_application_id.eq(application.id)
                | EmploymentBarrier::opportunity_id.eq(application.opportunity_id))
                & EmploymentBarrier::user_id.eq(user.id),
        )
        .with(EmploymentBarrier::barrier_category)
        .order_by(EmploymentBarrier::identified_on.desc())
        .get()
        .await?;
    let reminders = Reminder::query()
        .filter(Reminder::job_application_id.eq(application.id) & Reminder::completed_at.is_null())
        .order_by(Reminder::due_at)
        .get()
        .await?;
    let contacts = EmployerContact::query()
        .filter(EmployerContact::employer_id.eq(application.employer_id) & EmployerContact::user_id.eq(user.id))
        .order_by(EmployerContact::name)
        .get()
        .await?;
    let responsiveness = crate::analytics::responsiveness(&user, &application, &activities).await?;

    Ok(inertia::render(
        "applications/Show",
        props! { application, history, activities, interviews, barriers, reminders, contacts, responsiveness },
    ))
}

pub async fn edit(Authenticated(user): Authenticated<User>, application: JobApplication) -> laravel::Result<Page> {
    user.authorize(JobApplicationPolicy::manage, &application).await?;

    let application = JobApplication::query()
        .with((JobApplication::opportunity, JobApplication::employer))
        .find_or_fail(application.id)
        .await?;

    Ok(inertia::render(
        "applications/Edit",
        props! { application, campaigns => choices::campaigns(&user).await? },
    ))
}

pub async fn update(
    Authenticated(user): Authenticated<User>,
    mut application: JobApplication,
    Valid(form): Valid<ApplicationDetails>,
) -> laravel::Result<Redirect> {
    user.authorize(JobApplicationPolicy::manage, &application).await?;

    update!(application { ..form }).await?;
    actions::reminders::sync_application(&application).await?;

    inertia::flash("toast", "Application saved.")?;

    Ok(redirect!(show, &application))
}

pub async fn destroy(
    Authenticated(user): Authenticated<User>,
    application: JobApplication,
) -> laravel::Result<Redirect> {
    user.authorize(JobApplicationPolicy::manage, &application).await?;

    application.delete().await?;

    inertia::flash("toast", "Application deleted.")?;

    Ok(redirect!(index))
}
