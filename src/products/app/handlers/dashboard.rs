use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::str::Uuid;
use laravel::time::ToSpan;
use laravel::time::civil::Date;
use serde::Serialize;

use crate::analytics::{self, Filters, Period};
use crate::models::{
    ApplicationStatus, DiscoveryChannel, EmploymentType, Interview, InterviewStatus, JobApplication, Reminder, User,
    UserPreference, WorkplaceArrangement,
};
use crate::support::{choices, dates};

#[laravel::query]
#[derive(Serialize)]
pub struct DashboardFilters {
    from: Option<Date>,
    to: Option<Date>,
    campaign_id: Option<Uuid>,
    employer_id: Option<Uuid>,
    channel: Option<DiscoveryChannel>,
    provider_id: Option<Uuid>,
    employment_type: Option<EmploymentType>,
    workplace_arrangement: Option<WorkplaceArrangement>,
    status: Option<ApplicationStatus>,
}

#[derive(Serialize)]
struct Snapshot {
    total_submitted: u64,
    active: u64,
    this_week: u64,
    this_month: u64,
    upcoming_interviews: u64,
    completed_interviews: u64,
    open_reminders: u64,
}

pub async fn show(
    Authenticated(user): Authenticated<User>,
    Query(filters): Query<DashboardFilters>,
) -> laravel::Result<Page> {
    let preferences = UserPreference::for_user(&user).await?;
    let today = dates::local_date(laravel::now().timestamp(), &preferences.timezone);
    let to = filters.to.unwrap_or(today).min(today);
    let from = filters
        .from
        .unwrap_or_else(|| to.checked_sub(89.days()).unwrap_or(to))
        .min(to);
    let period = Period::new(from, to, &preferences.timezone);

    let mut data = analytics::load(&user, filters.campaign_id).await?;
    analytics::restrict(
        &mut data,
        &Filters {
            employer_id: filters.employer_id,
            channel: filters.channel,
            employment_type: filters.employment_type,
            workplace_arrangement: filters.workplace_arrangement,
            provider_id: filters.provider_id,
            status: filters.status,
        },
    );
    let summary = analytics::compute(&data, &period, i64::from(preferences.response_threshold_days));

    let now = laravel::now().timestamp();
    let submitted: Vec<&JobApplication> = data.applications.iter().filter(|a| a.is_submitted()).collect();
    let week_start = today.checked_sub(i64::from(today.weekday().to_monday_zero_offset()).days())?;
    let snapshot = Snapshot {
        total_submitted: submitted.len() as u64,
        active: submitted.iter().filter(|a| !a.status.is_closed()).count() as u64,
        this_week: submitted
            .iter()
            .filter(|a| a.submitted_on.is_some_and(|d| d >= week_start))
            .count() as u64,
        this_month: submitted
            .iter()
            .filter(|a| a.submitted_on.is_some_and(|d| d >= today.first_of_month()))
            .count() as u64,
        upcoming_interviews: data
            .interviews
            .iter()
            .filter(|i| {
                i.scheduled_at >= now && matches!(i.status, InterviewStatus::Scheduled | InterviewStatus::Rescheduled)
            })
            .count() as u64,
        completed_interviews: data
            .interviews
            .iter()
            .filter(|i| i.status == InterviewStatus::Completed)
            .count() as u64,
        open_reminders: Reminder::query()
            .filter(Reminder::user_id.eq(user.id) & Reminder::completed_at.is_null())
            .count()
            .await?,
    };

    let interviews = Interview::query()
        .filter(Interview::user_id.eq(user.id) & Interview::scheduled_at.ge(now))
        .filter(Interview::status.is_in([InterviewStatus::Scheduled, InterviewStatus::Rescheduled]))
        .with(Interview::application.with((JobApplication::opportunity, JobApplication::employer)))
        .order_by(Interview::scheduled_at)
        .limit(5)
        .get()
        .await?;
    let reminders = Reminder::query()
        .filter(Reminder::user_id.eq(user.id) & Reminder::completed_at.is_null())
        .filter(Reminder::due_at.le(now.checked_add(168.hours())?))
        .with(Reminder::application.with((JobApplication::opportunity, JobApplication::employer)))
        .order_by(Reminder::due_at)
        .limit(8)
        .get()
        .await?;
    let has_records = !data.opportunities.is_empty() || filters_applied(&filters);

    Ok(inertia::render(
        "app/Dashboard",
        props! {
            summary,
            snapshot,
            interviews,
            reminders,
            filters,
            hasRecords => has_records,
            range => serde_json::json!({ "from": from, "to": to }),
            campaigns => choices::campaigns(&user).await?,
            employers => choices::employers(&user).await?,
            providers => choices::providers(&user).await?,
        },
    ))
}

fn filters_applied(filters: &DashboardFilters) -> bool {
    filters.campaign_id.is_some()
        || filters.employer_id.is_some()
        || filters.channel.is_some()
        || filters.provider_id.is_some()
        || filters.employment_type.is_some()
        || filters.workplace_arrangement.is_some()
        || filters.status.is_some()
}
