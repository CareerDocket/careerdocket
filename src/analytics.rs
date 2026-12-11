//! Employment search metrics.
//!
//! Every figure is computed from one user's records, as of a reporting cutoff, so a report for
//! last month never changes because of something recorded today with an effective date after
//! the cutoff. The definitions here are documented in `docs/analytics.md`; keep them in sync.

use std::collections::{BTreeMap, HashMap, HashSet};

use laravel::str::Uuid;
use laravel::time::Timestamp;
use laravel::time::civil::Date;
use serde::Serialize;

use crate::models::{
    ActivityKind, ApplicationActivity, ApplicationStatus, ApplicationStatusChange, AssistanceProvider, BarrierCategory,
    Campaign, DiscoveryChannel, EmploymentBarrier, Interview, InterviewStatus, JobApplication, Opportunity,
    PursuitStatus, Referral, ResponseType, User, UserPreference,
};
use crate::support::dates;

/// Never load more than this many applications for one report...
const MAX_APPLICATIONS: u64 = 20_000;

/// The inclusive range of dates a report covers, and the instant after which nothing counts.
#[derive(Clone, Debug, Serialize)]
pub struct Period {
    pub from: Date,
    pub to: Date,
    pub cutoff: Timestamp,
    pub timezone: String,
}

impl Period {
    /// A period ending at the end of `to` in the user's timezone, or now if that's sooner.
    pub fn new(from: Date, to: Date, timezone: &str) -> Self {
        let end_of_day = to
            .tomorrow()
            .ok()
            .and_then(|next| dates::start_of_day(next, timezone).ok())
            .map(|start| {
                start
                    .checked_sub(laravel::time::SignedDuration::from_micros(1))
                    .unwrap_or(start)
            });
        let now = laravel::now().timestamp();
        let cutoff = end_of_day.map_or(now, |end| end.min(now));

        Self {
            from,
            to,
            cutoff,
            timezone: timezone.to_owned(),
        }
    }

    pub fn for_campaign(campaign: &Campaign) -> Self {
        let to = campaign.ends_on.unwrap_or_else(laravel::time::today);

        Self::new(campaign.starts_on, to.max(campaign.starts_on), "UTC")
    }

    pub fn contains(&self, date: Date) -> bool {
        date >= self.from && date <= self.to
    }
}

/// A rate together with the counts it was computed from, so reports can show the denominator.
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
pub struct Rate {
    pub numerator: u64,
    pub denominator: u64,
    /// `None` when there's nothing to divide by, rather than a misleading 0%...
    pub percent: Option<f64>,
}

impl Rate {
    pub fn of(numerator: u64, denominator: u64) -> Self {
        let percent = (denominator > 0).then(|| (numerator as f64 / denominator as f64 * 1000.0).round() / 10.0);

        Self {
            numerator,
            denominator,
            percent,
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq, Serialize)]
pub struct Durations {
    pub count: u64,
    pub average_days: Option<f64>,
    pub median_days: Option<f64>,
}

impl Durations {
    fn of(mut days: Vec<f64>) -> Self {
        if days.is_empty() {
            return Self::default();
        }

        days.sort_by(f64::total_cmp);
        let count = days.len();
        let average = days.iter().sum::<f64>() / count as f64;
        let median = if count % 2 == 1 {
            days[count / 2]
        } else {
            (days[count / 2 - 1] + days[count / 2]) / 2.0
        };

        Self {
            count: count as u64,
            average_days: Some(round(average)),
            median_days: Some(round(median)),
        }
    }
}

#[derive(Clone, Debug, Default, Serialize)]
pub struct SourceRow {
    pub channel: DiscoveryChannel,
    pub applications: u64,
    pub human_responses: u64,
    pub interviews: u64,
    pub offers: u64,
}

#[derive(Clone, Debug, Default, Serialize)]
pub struct ProviderRow {
    pub provider_id: Option<Uuid>,
    pub provider: String,
    pub referrals: u64,
    pub referred_opportunities: u64,
    pub applications: u64,
    pub interviews: u64,
    pub unsuitable: u64,
    pub application_rate: Rate,
    pub interview_rate: Rate,
}

#[derive(Clone, Debug, Serialize)]
pub struct CountRow {
    pub key: String,
    pub label: String,
    pub count: u64,
}

#[derive(Clone, Debug, Default, Serialize)]
pub struct Summary {
    pub period: Option<Period>,
    pub threshold_days: i64,
    pub opportunities_identified: u64,
    pub opportunities_not_pursued: u64,
    pub applications_submitted: u64,
    pub acknowledged: u64,
    pub automated_only: u64,
    pub human_responses: u64,
    pub awaiting_within_threshold: u64,
    pub over_threshold_without_human_response: u64,
    pub no_human_response_after: BTreeMap<u32, u64>,
    pub closed_without_meaningful_response: u64,
    pub interviews_invited: u64,
    pub interviews_completed: u64,
    pub rejections: u64,
    pub offers: u64,
    pub human_response_rate: Rate,
    pub acknowledgment_rate: Rate,
    pub interview_rate: Rate,
    pub offer_rate: Rate,
    pub time_to_first_acknowledgment: Durations,
    pub time_to_first_human_response: Durations,
    pub time_to_first_interview: Durations,
    pub status_distribution: Vec<CountRow>,
    pub sources: Vec<SourceRow>,
    pub referrals: u64,
    pub referred_opportunities: u64,
    pub referral_application_rate: Rate,
    pub providers: Vec<ProviderRow>,
    pub barriers: Vec<CountRow>,
    pub barriers_preventing_application: u64,
    pub applications_by_week: Vec<CountRow>,
}

/// Everything a summary is computed from, already limited to one user's records.
#[derive(Default)]
pub struct Dataset {
    pub opportunities: Vec<Opportunity>,
    pub applications: Vec<JobApplication>,
    pub activities: Vec<ApplicationActivity>,
    pub status_changes: Vec<ApplicationStatusChange>,
    pub interviews: Vec<Interview>,
    pub referrals: Vec<Referral>,
    pub providers: Vec<AssistanceProvider>,
    pub barriers: Vec<EmploymentBarrier>,
    pub barrier_categories: Vec<BarrierCategory>,
}

pub async fn summary(user: &User, period: &Period, campaign_id: Option<Uuid>) -> laravel::Result<Summary> {
    let threshold = UserPreference::for_user(user).await?.response_threshold_days;
    let dataset = load(user, campaign_id).await?;

    Ok(compute(&dataset, period, i64::from(threshold)))
}

/// Loads the user's records. Authorization happens here, before anything is aggregated...
pub async fn load(user: &User, campaign_id: Option<Uuid>) -> laravel::Result<Dataset> {
    let mut opportunities = Opportunity::query().filter(Opportunity::user_id.eq(user.id));
    let mut applications = JobApplication::query().filter(JobApplication::user_id.eq(user.id));

    if let Some(campaign_id) = campaign_id {
        opportunities = opportunities.filter(Opportunity::campaign_id.eq(campaign_id));
        applications = applications.filter(JobApplication::campaign_id.eq(campaign_id));
    }

    let opportunities = opportunities.order_by(Opportunity::id).get().await?;
    let applications = applications
        .order_by(JobApplication::created_at)
        .order_by(JobApplication::id)
        .limit(MAX_APPLICATIONS)
        .get()
        .await?;
    let application_ids: Vec<Uuid> = applications.iter().map(|a| a.id).collect();
    let opportunity_ids: Vec<Uuid> = opportunities.iter().map(|o| o.id).collect();

    let activities = ApplicationActivity::query()
        .filter(ApplicationActivity::user_id.eq(user.id))
        .filter(ApplicationActivity::job_application_id.is_in(application_ids.clone()))
        .get()
        .await?;
    let status_changes = ApplicationStatusChange::query()
        .filter(ApplicationStatusChange::user_id.eq(user.id))
        .filter(ApplicationStatusChange::job_application_id.is_in(application_ids.clone()))
        .get()
        .await?;
    let interviews = Interview::query()
        .filter(Interview::user_id.eq(user.id))
        .filter(Interview::job_application_id.is_in(application_ids))
        .get()
        .await?;
    let referrals = Referral::query()
        .filter(Referral::user_id.eq(user.id))
        .filter(Referral::opportunity_id.is_in(opportunity_ids.clone()))
        .get()
        .await?;
    let providers = AssistanceProvider::query()
        .filter(AssistanceProvider::user_id.eq(user.id))
        .get()
        .await?;
    let barriers = EmploymentBarrier::query()
        .filter(EmploymentBarrier::user_id.eq(user.id))
        .get()
        .await?
        .into_iter()
        .filter(|b| campaign_id.is_none() || b.opportunity_id.is_some_and(|id| opportunity_ids.contains(&id)))
        .collect();
    let barrier_categories = BarrierCategory::query()
        .filter(BarrierCategory::available_to(user))
        .get()
        .await?;

    Ok(Dataset {
        opportunities,
        applications,
        activities,
        status_changes,
        interviews,
        referrals,
        providers,
        barriers,
        barrier_categories,
    })
}

/// Computes a summary. Pure, so the methodology can be tested without a database.
pub fn compute(data: &Dataset, period: &Period, threshold_days: i64) -> Summary {
    let cutoff = period.cutoff;
    let cutoff_date = dates::local_date(cutoff, &period.timezone);

    let activities = group(&data.activities, |a| a.job_application_id, |a| a.occurred_at <= cutoff);
    let changes = group(
        &data.status_changes,
        |c| c.job_application_id,
        |c| c.effective_at <= cutoff,
    );
    let interviews = group(
        &data.interviews,
        |i| i.job_application_id,
        |i| interview_known_at(i) <= cutoff,
    );
    let opportunities: HashMap<Uuid, &Opportunity> = data.opportunities.iter().map(|o| (o.id, o)).collect();

    let eligible: Vec<&JobApplication> = data
        .applications
        .iter()
        .filter(|a| a.submitted_on.is_some_and(|date| period.contains(date)))
        .filter(|a| !ApplicationStatus::NOT_YET_SUBMITTED.contains(&status_at(a, &data.status_changes, cutoff)))
        .collect();

    let mut summary = Summary {
        period: Some(period.clone()),
        threshold_days,
        applications_submitted: eligible.len() as u64,
        ..Summary::default()
    };

    let mut ack_days = Vec::new();
    let mut human_days = Vec::new();
    let mut interview_days = Vec::new();
    let mut statuses: BTreeMap<String, u64> = BTreeMap::new();
    let mut sources: BTreeMap<String, SourceRow> = BTreeMap::new();
    let mut weeks: BTreeMap<Date, u64> = BTreeMap::new();
    let tiers = [14_u32, 30, 60];

    for application in &eligible {
        let submitted = application
            .submitted_on
            .expect("eligible applications have a submission date");
        let submitted_at = dates::start_of_day(submitted, &period.timezone).unwrap_or(application.created_at);
        let empty = Vec::new();
        let events = activities.get(&application.id).unwrap_or(&empty);
        let status = status_at(application, &data.status_changes, cutoff);
        let history = changes.get(&application.id).map(Vec::as_slice).unwrap_or(&[]);

        let first_ack = first(events, |a| {
            matches!(a.response_type, ResponseType::Automated | ResponseType::Human)
        });
        let first_human = first(events, |a| a.response_type == ResponseType::Human);
        let first_interview = interviews
            .get(&application.id)
            .and_then(|list| {
                list.iter()
                    .filter(|i| i.status != InterviewStatus::Canceled)
                    .map(|i| i.created_at)
                    .min()
            })
            .or_else(|| first(events, |a| a.kind == ActivityKind::InterviewInvitation));
        let completed_interview = interviews.get(&application.id).is_some_and(|list| {
            list.iter()
                .any(|i| i.status == InterviewStatus::Completed && i.scheduled_at <= cutoff)
        });
        let offered = reached(
            history,
            &[
                ApplicationStatus::OfferReceived,
                ApplicationStatus::OfferAccepted,
                ApplicationStatus::OfferDeclined,
            ],
        ) || events.iter().any(|a| a.kind == ActivityKind::OfferReceived);
        let rejected = reached(history, &[ApplicationStatus::Rejected])
            || events.iter().any(|a| a.kind == ActivityKind::RejectionReceived);

        if let Some(at) = first_ack {
            summary.acknowledged += 1;
            ack_days.push(days_between(submitted_at, at));
        }
        match first_human {
            Some(at) => {
                summary.human_responses += 1;
                human_days.push(days_between(submitted_at, at));
            }
            None => {
                if first_ack.is_some() {
                    summary.automated_only += 1;
                }

                let waited = cutoff_date
                    .since(submitted)
                    .map_or(0, |span| i64::from(span.get_days()));
                if status.is_closed() {
                    summary.closed_without_meaningful_response += 1;
                } else if waited >= threshold_days {
                    summary.over_threshold_without_human_response += 1;
                } else {
                    summary.awaiting_within_threshold += 1;
                }
                for tier in tiers {
                    if waited >= i64::from(tier) {
                        *summary.no_human_response_after.entry(tier).or_default() += 1;
                    }
                }
            }
        }
        if let Some(at) = first_interview {
            summary.interviews_invited += 1;
            interview_days.push(days_between(submitted_at, at));
        }
        if completed_interview {
            summary.interviews_completed += 1;
        }
        if offered {
            summary.offers += 1;
        }
        if rejected {
            summary.rejections += 1;
        }

        *statuses.entry(enum_key(&status)).or_default() += 1;
        *weeks.entry(week_start(submitted)).or_default() += 1;

        let channel = opportunities
            .get(&application.opportunity_id)
            .map_or(DiscoveryChannel::Other, |o| o.discovery_channel);
        let row = sources.entry(enum_key(&channel)).or_insert_with(|| SourceRow {
            channel,
            ..SourceRow::default()
        });
        row.applications += 1;
        row.human_responses += u64::from(first_human.is_some());
        row.interviews += u64::from(first_interview.is_some());
        row.offers += u64::from(offered);
    }

    for tier in tiers {
        summary.no_human_response_after.entry(tier).or_default();
    }

    let submitted = summary.applications_submitted;
    summary.human_response_rate = Rate::of(summary.human_responses, submitted);
    summary.acknowledgment_rate = Rate::of(summary.acknowledged, submitted);
    summary.interview_rate = Rate::of(summary.interviews_invited, submitted);
    summary.offer_rate = Rate::of(summary.offers, submitted);
    summary.time_to_first_acknowledgment = Durations::of(ack_days);
    summary.time_to_first_human_response = Durations::of(human_days);
    summary.time_to_first_interview = Durations::of(interview_days);
    summary.status_distribution = statuses
        .into_iter()
        .map(|(key, count)| CountRow {
            label: key.clone(),
            key,
            count,
        })
        .collect();
    summary.sources = sources.into_values().collect();
    summary.applications_by_week = weeks
        .into_iter()
        .map(|(week, count)| CountRow {
            key: week.to_string(),
            label: week.to_string(),
            count,
        })
        .collect();

    let identified: Vec<&Opportunity> = data
        .opportunities
        .iter()
        .filter(|o| period.contains(o.discovered_on))
        .collect();
    summary.opportunities_identified = identified.len() as u64;
    summary.opportunities_not_pursued = identified
        .iter()
        .filter(|o| o.pursuit_status == PursuitStatus::NotPursuing)
        .count() as u64;

    referral_metrics(data, period, &interviews, &mut summary);
    barrier_metrics(data, period, &mut summary);

    summary
}

fn referral_metrics(
    data: &Dataset,
    period: &Period,
    interviews: &HashMap<Uuid, Vec<&Interview>>,
    summary: &mut Summary,
) {
    let referrals: Vec<&Referral> = data
        .referrals
        .iter()
        .filter(|r| period.contains(r.referred_on))
        .collect();

    // An opportunity counts as applied to when the user submitted an application for it by the cutoff,
    // whether or not that application falls inside the reporting period...
    let applied: HashSet<Uuid> = data
        .applications
        .iter()
        .filter(|a| {
            a.submitted_on
                .is_some_and(|date| dates::start_of_day(date, &period.timezone).is_ok_and(|at| at <= period.cutoff))
        })
        .filter(|a| !ApplicationStatus::NOT_YET_SUBMITTED.contains(&status_at(a, &data.status_changes, period.cutoff)))
        .map(|a| a.opportunity_id)
        .collect();
    let interviewed: HashSet<Uuid> = data
        .applications
        .iter()
        .filter(|a| {
            interviews
                .get(&a.id)
                .is_some_and(|list| list.iter().any(|i| i.status != InterviewStatus::Canceled))
        })
        .map(|a| a.opportunity_id)
        .collect();

    let referred: HashSet<Uuid> = referrals.iter().map(|r| r.opportunity_id).collect();
    summary.referrals = referrals.len() as u64;
    summary.referred_opportunities = referred.len() as u64;
    summary.referral_application_rate = Rate::of(
        referred.iter().filter(|id| applied.contains(id)).count() as u64,
        referred.len() as u64,
    );

    let names: HashMap<Uuid, String> = data
        .providers
        .iter()
        .map(|p| (p.id, p.organization_name.clone()))
        .collect();
    let mut rows: BTreeMap<Option<Uuid>, (u64, HashSet<Uuid>, HashSet<Uuid>)> = BTreeMap::new();

    for referral in &referrals {
        let row = rows.entry(referral.assistance_provider_id).or_default();
        row.0 += 1;
        row.1.insert(referral.opportunity_id);
        if referral.suitability == crate::models::Suitability::Unsuitable {
            row.2.insert(referral.opportunity_id);
        }
    }

    summary.providers = rows
        .into_iter()
        .map(|(provider_id, (count, opportunities, unsuitable))| {
            let applications = opportunities.iter().filter(|id| applied.contains(id)).count() as u64;
            let interviews = opportunities.iter().filter(|id| interviewed.contains(id)).count() as u64;

            ProviderRow {
                provider_id,
                provider: provider_id
                    .and_then(|id| names.get(&id).cloned())
                    .unwrap_or_else(|| "No organization recorded".to_owned()),
                referrals: count,
                referred_opportunities: opportunities.len() as u64,
                applications,
                interviews,
                unsuitable: unsuitable.len() as u64,
                application_rate: Rate::of(applications, opportunities.len() as u64),
                interview_rate: Rate::of(interviews, applications),
            }
        })
        .collect();
}

fn barrier_metrics(data: &Dataset, period: &Period, summary: &mut Summary) {
    let names: HashMap<Uuid, &str> = data
        .barrier_categories
        .iter()
        .map(|c| (c.id, c.name.as_str()))
        .collect();
    // Each barrier's subject is its opportunity, or its application when it has no opportunity...
    type Subject = (Option<Uuid>, Option<Uuid>);
    let mut affected: BTreeMap<Uuid, HashSet<Subject>> = BTreeMap::new();

    for barrier in data
        .barriers
        .iter()
        .filter(|b| b.created_at <= period.cutoff && period.contains(b.identified_on))
    {
        // Count distinct opportunities; a barrier recorded only against an application counts once on its own...
        let subject = match barrier.opportunity_id {
            Some(opportunity_id) => (Some(opportunity_id), None),
            None => (None, barrier.job_application_id),
        };
        affected.entry(barrier.barrier_category_id).or_default().insert(subject);
        if barrier.prevented_application {
            summary.barriers_preventing_application += 1;
        }
    }

    let mut rows: Vec<CountRow> = affected
        .into_iter()
        .map(|(id, subjects)| CountRow {
            key: id.to_string(),
            label: names.get(&id).copied().unwrap_or("Unknown").to_owned(),
            count: subjects.len() as u64,
        })
        .collect();
    rows.sort_by(|a, b| b.count.cmp(&a.count).then(a.label.cmp(&b.label)));
    summary.barriers = rows;
}

/// The application's status as of the cutoff, read from its history.
///
/// When every recorded change happened after the cutoff, the status before the earliest of them
/// applies, so a later rejection never shows up in an earlier report...
pub fn status_at(
    application: &JobApplication,
    changes: &[ApplicationStatusChange],
    cutoff: Timestamp,
) -> ApplicationStatus {
    let history = changes.iter().filter(|c| c.job_application_id == application.id);

    if let Some(change) = history
        .clone()
        .filter(|c| c.effective_at <= cutoff)
        .max_by_key(|c| (c.effective_at, c.created_at, c.id))
    {
        return change.to_status;
    }

    history
        .min_by_key(|c| (c.effective_at, c.created_at, c.id))
        .map_or(application.status, |change| {
            change.from_status.unwrap_or(change.to_status)
        })
}

/// When the user knew about an interview: when it was recorded, or when it happened if that's earlier...
fn interview_known_at(interview: &Interview) -> Timestamp {
    interview.created_at.min(interview.scheduled_at)
}

fn reached(history: &[&ApplicationStatusChange], statuses: &[ApplicationStatus]) -> bool {
    history.iter().any(|change| statuses.contains(&change.to_status))
}

fn first(events: &[&ApplicationActivity], predicate: impl Fn(&ApplicationActivity) -> bool) -> Option<Timestamp> {
    events.iter().filter(|a| predicate(a)).map(|a| a.occurred_at).min()
}

fn group<T>(items: &[T], key: impl Fn(&T) -> Uuid, keep: impl Fn(&T) -> bool) -> HashMap<Uuid, Vec<&T>> {
    let mut groups: HashMap<Uuid, Vec<&T>> = HashMap::new();

    for item in items.iter().filter(|item| keep(item)) {
        groups.entry(key(item)).or_default().push(item);
    }

    groups
}

/// Days from the start of the submission day; a response before then counts as zero...
fn days_between(from: Timestamp, to: Timestamp) -> f64 {
    let seconds = to.as_second() - from.as_second();

    (seconds.max(0) as f64) / 86_400.0
}

fn week_start(date: Date) -> Date {
    let offset = i64::from(date.weekday().to_monday_zero_offset());

    date.checked_sub(laravel::time::Span::new().days(offset))
        .unwrap_or(date)
}

fn round(value: f64) -> f64 {
    (value * 10.0).round() / 10.0
}

pub fn enum_key(value: &impl Serialize) -> String {
    serde_json::to_value(value)
        .ok()
        .and_then(|value| value.as_str().map(str::to_owned))
        .unwrap_or_default()
}

/// Application counts per campaign, for the campaign list.
pub async fn campaign_application_counts(user: &User) -> laravel::Result<HashMap<Uuid, u64>> {
    let campaign_ids = JobApplication::query()
        .filter(JobApplication::user_id.eq(user.id))
        .filter(JobApplication::campaign_id.is_not_null())
        .pluck(JobApplication::campaign_id)
        .await?;

    let mut counts = HashMap::new();
    for id in campaign_ids.into_iter().flatten() {
        *counts.entry(id).or_default() += 1;
    }

    Ok(counts)
}

/// Factual indicators of how an employer has responded to one application so far.
#[derive(Clone, Debug, Serialize)]
pub struct Responsiveness {
    pub days_since_submission: Option<i64>,
    pub days_to_first_acknowledgment: Option<f64>,
    pub days_to_first_human_response: Option<f64>,
    pub days_since_last_employer_communication: Option<i64>,
    pub days_since_last_follow_up: Option<i64>,
    pub threshold_days: i64,
    /// One of `not_submitted`, `human_response`, `automated_only`, `awaiting`, `over_threshold`, `closed`...
    pub classification: &'static str,
    pub statement: String,
}

pub async fn responsiveness(
    user: &User,
    application: &JobApplication,
    activities: &[ApplicationActivity],
) -> laravel::Result<Responsiveness> {
    let preferences = UserPreference::for_user(user).await?;

    Ok(assess(
        application,
        activities,
        laravel::now().timestamp(),
        &preferences.timezone,
        i64::from(preferences.response_threshold_days),
    ))
}

/// Assesses an application as of `now`, which reports set to their cutoff.
pub fn assess(
    application: &JobApplication,
    activities: &[ApplicationActivity],
    now: Timestamp,
    timezone: &str,
    threshold_days: i64,
) -> Responsiveness {
    let today = dates::local_date(now, timezone);
    let days_since = |at: Timestamp| {
        dates::local_date(at, timezone)
            .until(today)
            .map_or(0, |s| i64::from(s.get_days()))
    };

    let submitted = application.is_submitted().then_some(application.submitted_on).flatten();
    let submitted_at = submitted.and_then(|date| dates::start_of_day(date, timezone).ok());
    let events: Vec<&ApplicationActivity> = activities.iter().filter(|a| a.occurred_at <= now).collect();

    let first_ack = first(&events, |a| {
        matches!(a.response_type, ResponseType::Automated | ResponseType::Human)
    });
    let first_human = first(&events, |a| a.response_type == ResponseType::Human);
    let last_employer = events
        .iter()
        .filter(|a| a.response_type != ResponseType::NotAResponse)
        .map(|a| a.occurred_at)
        .max();
    let last_follow_up = events
        .iter()
        .filter(|a| a.kind.is_applicant_follow_up())
        .map(|a| a.occurred_at)
        .max();
    let days_since_submission = submitted.map(|date| date.until(today).map_or(0, |s| i64::from(s.get_days())));

    let classification = match (submitted, first_human, first_ack) {
        (None, _, _) => "not_submitted",
        (_, Some(_), _) => "human_response",
        _ if application.status.is_closed() => "closed",
        (_, None, Some(_)) => "automated_only",
        _ if days_since_submission.unwrap_or(0) >= threshold_days => "over_threshold",
        _ => "awaiting",
    };

    let statement = match classification {
        "not_submitted" => "This application hasn't been submitted yet.".to_owned(),
        "human_response" => "A human employer response has been recorded.".to_owned(),
        "closed" => "This application closed without a recorded human employer response.".to_owned(),
        "automated_only" => format!(
            "Only an automated acknowledgment has been recorded in the {} days since submission.",
            days_since_submission.unwrap_or(0)
        ),
        "over_threshold" => format!(
            "No employer response recorded within {} days of application submission.",
            days_since_submission.unwrap_or(0)
        ),
        _ => format!(
            "Awaiting a response: {} of {threshold_days} days have passed since submission.",
            days_since_submission.unwrap_or(0)
        ),
    };

    Responsiveness {
        days_since_submission,
        days_to_first_acknowledgment: submitted_at
            .zip(first_ack)
            .map(|(from, to)| round(days_between(from, to))),
        days_to_first_human_response: submitted_at
            .zip(first_human)
            .map(|(from, to)| round(days_between(from, to))),
        days_since_last_employer_communication: last_employer.map(days_since),
        days_since_last_follow_up: last_follow_up.map(days_since),
        threshold_days,
        classification,
        statement,
    }
}

/// Narrows a dataset to opportunities matching every given filter, and to their records.
#[derive(Clone, Debug, Default, Serialize, serde::Deserialize)]
pub struct Filters {
    pub employer_id: Option<Uuid>,
    pub channel: Option<DiscoveryChannel>,
    pub employment_type: Option<crate::models::EmploymentType>,
    pub workplace_arrangement: Option<crate::models::WorkplaceArrangement>,
    pub provider_id: Option<Uuid>,
    pub status: Option<ApplicationStatus>,
}

pub fn restrict(data: &mut Dataset, filters: &Filters) {
    let referred_by_provider: Option<HashSet<Uuid>> = filters.provider_id.map(|provider| {
        data.referrals
            .iter()
            .filter(|r| r.assistance_provider_id == Some(provider))
            .map(|r| r.opportunity_id)
            .collect()
    });

    data.opportunities.retain(|o| {
        filters.employer_id.is_none_or(|id| o.employer_id == id)
            && filters.channel.is_none_or(|channel| o.discovery_channel == channel)
            && filters.employment_type.is_none_or(|kind| o.employment_type == kind)
            && filters
                .workplace_arrangement
                .is_none_or(|arrangement| o.workplace_arrangement == arrangement)
            && referred_by_provider.as_ref().is_none_or(|ids| ids.contains(&o.id))
    });

    let opportunities: HashSet<Uuid> = data.opportunities.iter().map(|o| o.id).collect();
    data.applications.retain(|a| {
        opportunities.contains(&a.opportunity_id) && filters.status.is_none_or(|status| a.status == status)
    });

    let applications: HashSet<Uuid> = data.applications.iter().map(|a| a.id).collect();
    data.activities.retain(|a| applications.contains(&a.job_application_id));
    data.status_changes
        .retain(|c| applications.contains(&c.job_application_id));
    data.interviews.retain(|i| applications.contains(&i.job_application_id));
    data.referrals.retain(|r| opportunities.contains(&r.opportunity_id));
    data.barriers.retain(|b| {
        b.opportunity_id.is_none_or(|id| opportunities.contains(&id))
            && b.job_application_id.is_none_or(|id| applications.contains(&id))
    });
}
