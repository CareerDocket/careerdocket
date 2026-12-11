//! Employment search reports built from the user's records for a chosen period.

use std::collections::{HashMap, HashSet};

use laravel::prelude::*;
use laravel::time::Timestamp;
use laravel::time::civil::Date;
use serde::Serialize;

use crate::analytics::{self, Dataset, Period, Summary, enum_key};
use crate::models::{
    ApplicationStatus, Campaign, Employer, JobApplication, Opportunity, PursuitStatus, User, UserPreference,
};
use crate::support::dates;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, serde::Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum ReportKind {
    #[default]
    MonthlySummary,
    ApplicationHistory,
    SearchActivity,
    EmployerResponsiveness,
    Barriers,
    AssistanceEffectiveness,
    InterviewOutcomes,
    CampaignSummary,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, serde::Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum Section {
    Summary,
    Responsiveness,
    Applications,
    Activity,
    Interviews,
    Barriers,
    Referrals,
    NotPursued,
    Sources,
    Definitions,
}

impl ReportKind {
    pub fn title(self) -> &'static str {
        match self {
            Self::MonthlySummary => "Monthly Job Search Summary",
            Self::ApplicationHistory => "Job Application History",
            Self::SearchActivity => "Employment Search Activity Report",
            Self::EmployerResponsiveness => "Employer Responsiveness Report",
            Self::Barriers => "Employment Barrier Report",
            Self::AssistanceEffectiveness => "Employment Assistance Effectiveness Report",
            Self::InterviewOutcomes => "Interview and Employment Outcomes Report",
            Self::CampaignSummary => "Campaign Summary Report",
        }
    }

    pub fn default_sections(self) -> Vec<Section> {
        use Section::*;

        match self {
            Self::MonthlySummary => vec![
                Summary,
                Responsiveness,
                Applications,
                Interviews,
                Barriers,
                Referrals,
                NotPursued,
                Definitions,
            ],
            Self::ApplicationHistory => vec![Applications, Definitions],
            Self::SearchActivity => vec![Summary, Applications, Activity, NotPursued, Definitions],
            Self::EmployerResponsiveness => vec![Summary, Responsiveness, Applications, Definitions],
            Self::Barriers => vec![Barriers, NotPursued, Definitions],
            Self::AssistanceEffectiveness => vec![Referrals, Sources, Definitions],
            Self::InterviewOutcomes => vec![Summary, Interviews, Definitions],
            Self::CampaignSummary => vec![Summary, Responsiveness, Sources, Applications, Barriers, Definitions],
        }
    }
}

#[derive(Clone, Debug, Default)]
pub struct Options {
    pub kind: ReportKind,
    pub from: Date,
    pub to: Date,
    pub campaign_id: Option<u64>,
    pub sections: Vec<Section>,
    pub include_notes: bool,
    pub redact_contacts: bool,
    pub exclude_employers: Vec<u64>,
    pub exclude_providers: Vec<u64>,
    pub prepared_for: Option<String>,
    pub prepared_by: Option<String>,
}

#[derive(Clone, Debug, Serialize)]
pub struct ApplicationLine {
    pub id: u64,
    pub employer: String,
    pub title: String,
    pub submitted_on: Option<Date>,
    pub status: String,
    pub method: String,
    pub channel: String,
    pub days_to_first_acknowledgment: Option<f64>,
    pub days_to_first_human_response: Option<f64>,
    pub responsiveness: String,
    pub notes: Option<String>,
}

#[derive(Clone, Debug, Serialize)]
pub struct ActivityLine {
    pub occurred_at: Timestamp,
    pub employer: String,
    pub title: String,
    pub kind: String,
    pub response_type: String,
    pub description: Option<String>,
}

#[derive(Clone, Debug, Serialize)]
pub struct InterviewLine {
    pub scheduled_at: Timestamp,
    pub timezone: String,
    pub employer: String,
    pub title: String,
    pub kind: String,
    pub stage: Option<String>,
    pub status: String,
    pub outcome: Option<String>,
}

#[derive(Clone, Debug, Serialize)]
pub struct BarrierLine {
    pub identified_on: Date,
    pub category: String,
    pub subject: String,
    pub description: String,
    pub basis: String,
    pub source: Option<String>,
    pub prevented_application: bool,
    pub prevented_interview: bool,
    pub prevented_employment: bool,
    pub resolved_on: Option<Date>,
}

#[derive(Clone, Debug, Serialize)]
pub struct ReferralLine {
    pub referred_on: Date,
    pub provider: String,
    pub representative: Option<String>,
    pub opportunity: String,
    pub suitability: String,
    pub applied: bool,
    pub not_applied_reason: Option<String>,
}

#[derive(Clone, Debug, Serialize)]
pub struct NotPursuedLine {
    pub discovered_on: Date,
    pub employer: String,
    pub title: String,
    pub reason: Option<String>,
}

#[derive(Clone, Debug, Serialize)]
pub struct Report {
    pub kind: ReportKind,
    pub title: &'static str,
    pub generated_at: Timestamp,
    pub period: Period,
    pub campaign: Option<String>,
    pub prepared_for: Option<String>,
    pub prepared_by: Option<String>,
    pub sections: Vec<Section>,
    pub include_notes: bool,
    pub redact_contacts: bool,
    pub excluded_employers: usize,
    pub excluded_providers: usize,
    pub summary: Summary,
    pub applications: Vec<ApplicationLine>,
    pub activity: Vec<ActivityLine>,
    pub interviews: Vec<InterviewLine>,
    pub barriers: Vec<BarrierLine>,
    pub referrals: Vec<ReferralLine>,
    pub not_pursued: Vec<NotPursuedLine>,
}

pub async fn build(user: &User, options: Options) -> laravel::Result<Report> {
    let preferences = UserPreference::for_user(user).await?;
    let period = Period::new(options.from, options.to, &preferences.timezone);
    let campaign = match options.campaign_id {
        Some(id) => Campaign::first_where(Campaign::id.eq(id) & Campaign::user_id.eq(user.id)).await?,
        None => None,
    };

    let mut data = analytics::load(user, campaign.as_ref().map(|c| c.id)).await?;
    exclude(&mut data, &options);

    let employers: HashMap<u64, String> = Employer::query()
        .filter(Employer::user_id.eq(user.id))
        .get()
        .await?
        .into_iter()
        .map(|e| (e.id, e.name))
        .collect();
    let summary = analytics::compute(&data, &period, i64::from(preferences.response_threshold_days));
    let sections = if options.sections.is_empty() {
        options.kind.default_sections()
    } else {
        options.sections.clone()
    };

    Ok(Report {
        kind: options.kind,
        title: options.kind.title(),
        generated_at: laravel::now().timestamp(),
        campaign: campaign.map(|c| c.name),
        prepared_for: options.prepared_for.clone(),
        prepared_by: options.prepared_by.clone(),
        include_notes: options.include_notes,
        redact_contacts: options.redact_contacts,
        excluded_employers: options.exclude_employers.len(),
        excluded_providers: options.exclude_providers.len(),
        applications: application_lines(
            &data,
            &period,
            &employers,
            &options,
            i64::from(preferences.response_threshold_days),
        ),
        activity: activity_lines(&data, &period, &employers, &options),
        interviews: interview_lines(&data, &period, &employers),
        barriers: barrier_lines(&data, &period, &employers),
        referrals: referral_lines(&data, &period, &options),
        not_pursued: not_pursued_lines(&data, &period, &employers),
        summary,
        sections,
        period,
    })
}

/// Drops excluded employers and referral sources before anything is counted...
fn exclude(data: &mut Dataset, options: &Options) {
    let employers: HashSet<u64> = options.exclude_employers.iter().copied().collect();
    let providers: HashSet<u64> = options.exclude_providers.iter().copied().collect();

    data.opportunities.retain(|o| !employers.contains(&o.employer_id));
    data.applications.retain(|a| !employers.contains(&a.employer_id));

    let opportunities: HashSet<u64> = data.opportunities.iter().map(|o| o.id).collect();
    let applications: HashSet<u64> = data.applications.iter().map(|a| a.id).collect();

    data.activities.retain(|a| applications.contains(&a.job_application_id));
    data.status_changes
        .retain(|c| applications.contains(&c.job_application_id));
    data.interviews.retain(|i| applications.contains(&i.job_application_id));
    data.referrals.retain(|r| {
        opportunities.contains(&r.opportunity_id) && !r.assistance_provider_id.is_some_and(|id| providers.contains(&id))
    });
    data.barriers.retain(|b| {
        b.opportunity_id.is_none_or(|id| opportunities.contains(&id))
            && b.job_application_id.is_none_or(|id| applications.contains(&id))
    });
}

fn application_lines(
    data: &Dataset,
    period: &Period,
    employers: &HashMap<u64, String>,
    options: &Options,
    threshold_days: i64,
) -> Vec<ApplicationLine> {
    let opportunities: HashMap<u64, &Opportunity> = data.opportunities.iter().map(|o| (o.id, o)).collect();
    let mut lines: Vec<ApplicationLine> = data
        .applications
        .iter()
        .filter(|a| a.created_at <= period.cutoff && a.submitted_on.is_some_and(|d| period.contains(d)))
        .filter(|a| !ApplicationStatus::NOT_YET_SUBMITTED.contains(&status_at(data, a, period.cutoff)))
        .map(|application| {
            let activities: Vec<_> = data
                .activities
                .iter()
                .filter(|a| a.job_application_id == application.id && a.occurred_at <= period.cutoff)
                .cloned()
                .collect();
            let mut as_of = application.clone();
            as_of.status = status_at(data, application, period.cutoff);
            let assessment = analytics::assess(&as_of, &activities, period.cutoff, &period.timezone, threshold_days);
            let opportunity = opportunities.get(&application.opportunity_id);

            ApplicationLine {
                id: application.id,
                employer: employers.get(&application.employer_id).cloned().unwrap_or_default(),
                title: opportunity.map(|o| o.title.clone()).unwrap_or_default(),
                submitted_on: application.submitted_on,
                status: enum_key(&as_of.status),
                method: enum_key(&application.method),
                channel: opportunity.map(|o| enum_key(&o.discovery_channel)).unwrap_or_default(),
                days_to_first_acknowledgment: assessment.days_to_first_acknowledgment,
                days_to_first_human_response: assessment.days_to_first_human_response,
                responsiveness: assessment.statement,
                notes: options.include_notes.then(|| application.notes.clone()).flatten(),
            }
        })
        .collect();

    lines.sort_by(|a, b| a.submitted_on.cmp(&b.submitted_on).then(a.id.cmp(&b.id)));
    lines
}

fn activity_lines(
    data: &Dataset,
    period: &Period,
    employers: &HashMap<u64, String>,
    options: &Options,
) -> Vec<ActivityLine> {
    let applications: HashMap<u64, &JobApplication> = data.applications.iter().map(|a| (a.id, a)).collect();
    let titles: HashMap<u64, &str> = data.opportunities.iter().map(|o| (o.id, o.title.as_str())).collect();
    let mut lines: Vec<ActivityLine> = data
        .activities
        .iter()
        .filter(|a| {
            a.occurred_at <= period.cutoff && period.contains(dates::local_date(a.occurred_at, &period.timezone))
        })
        .filter_map(|activity| {
            let application = applications.get(&activity.job_application_id)?;

            Some(ActivityLine {
                occurred_at: activity.occurred_at,
                employer: employers.get(&application.employer_id).cloned().unwrap_or_default(),
                title: titles
                    .get(&application.opportunity_id)
                    .copied()
                    .unwrap_or_default()
                    .to_owned(),
                kind: enum_key(&activity.kind),
                response_type: enum_key(&activity.response_type),
                description: options.include_notes.then(|| activity.description.clone()).flatten(),
            })
        })
        .collect();

    lines.sort_by_key(|line| line.occurred_at);
    lines
}

fn interview_lines(data: &Dataset, period: &Period, employers: &HashMap<u64, String>) -> Vec<InterviewLine> {
    let applications: HashMap<u64, &JobApplication> = data.applications.iter().map(|a| (a.id, a)).collect();
    let titles: HashMap<u64, &str> = data.opportunities.iter().map(|o| (o.id, o.title.as_str())).collect();
    let mut lines: Vec<InterviewLine> = data
        .interviews
        .iter()
        .filter(|i| {
            i.created_at <= period.cutoff && period.contains(dates::local_date(i.scheduled_at, &period.timezone))
        })
        .filter_map(|interview| {
            let application = applications.get(&interview.job_application_id)?;

            Some(InterviewLine {
                scheduled_at: interview.scheduled_at,
                timezone: interview.timezone.clone(),
                employer: employers.get(&application.employer_id).cloned().unwrap_or_default(),
                title: titles
                    .get(&application.opportunity_id)
                    .copied()
                    .unwrap_or_default()
                    .to_owned(),
                kind: enum_key(&interview.kind),
                stage: interview.stage.clone(),
                status: enum_key(&interview.status),
                outcome: interview.outcome.clone(),
            })
        })
        .collect();

    lines.sort_by_key(|line| line.scheduled_at);
    lines
}

fn barrier_lines(data: &Dataset, period: &Period, employers: &HashMap<u64, String>) -> Vec<BarrierLine> {
    let categories: HashMap<u64, &str> = data
        .barrier_categories
        .iter()
        .map(|c| (c.id, c.name.as_str()))
        .collect();
    let opportunities: HashMap<u64, &Opportunity> = data.opportunities.iter().map(|o| (o.id, o)).collect();
    let applications: HashMap<u64, &JobApplication> = data.applications.iter().map(|a| (a.id, a)).collect();

    data.barriers
        .iter()
        .filter(|b| b.created_at <= period.cutoff && period.contains(b.identified_on))
        .map(|barrier| {
            let opportunity = barrier
                .opportunity_id
                .or_else(|| {
                    barrier
                        .job_application_id
                        .and_then(|id| applications.get(&id).map(|a| a.opportunity_id))
                })
                .and_then(|id| opportunities.get(&id));

            BarrierLine {
                identified_on: barrier.identified_on,
                category: categories
                    .get(&barrier.barrier_category_id)
                    .copied()
                    .unwrap_or("Other")
                    .to_owned(),
                subject: opportunity
                    .map(|o| {
                        format!(
                            "{} — {}",
                            o.title,
                            employers.get(&o.employer_id).cloned().unwrap_or_default()
                        )
                    })
                    .unwrap_or_default(),
                description: barrier.description.clone(),
                basis: enum_key(&barrier.requirement_basis),
                source: barrier.information_source.clone(),
                prevented_application: barrier.prevented_application,
                prevented_interview: barrier.prevented_interview,
                prevented_employment: barrier.prevented_employment,
                resolved_on: barrier.resolved_on,
            }
        })
        .collect()
}

fn referral_lines(data: &Dataset, period: &Period, options: &Options) -> Vec<ReferralLine> {
    let providers: HashMap<u64, &str> = data
        .providers
        .iter()
        .map(|p| (p.id, p.organization_name.as_str()))
        .collect();
    let opportunities: HashMap<u64, &Opportunity> = data.opportunities.iter().map(|o| (o.id, o)).collect();
    let applied: HashSet<u64> = data
        .applications
        .iter()
        .filter(|a| a.created_at <= period.cutoff && a.submitted_on.is_some())
        .map(|a| a.opportunity_id)
        .collect();

    data.referrals
        .iter()
        .filter(|r| r.created_at <= period.cutoff && period.contains(r.referred_on))
        .map(|referral| ReferralLine {
            referred_on: referral.referred_on,
            provider: referral
                .assistance_provider_id
                .and_then(|id| providers.get(&id).copied())
                .unwrap_or("No organization recorded")
                .to_owned(),
            representative: (!options.redact_contacts)
                .then(|| referral.referring_representative.clone())
                .flatten(),
            opportunity: opportunities
                .get(&referral.opportunity_id)
                .map(|o| o.title.clone())
                .unwrap_or_default(),
            suitability: enum_key(&referral.suitability),
            applied: applied.contains(&referral.opportunity_id),
            not_applied_reason: referral.not_applied_reason.clone(),
        })
        .collect()
}

fn not_pursued_lines(data: &Dataset, period: &Period, employers: &HashMap<u64, String>) -> Vec<NotPursuedLine> {
    data.opportunities
        .iter()
        .filter(|o| o.created_at <= period.cutoff && period.contains(o.discovered_on))
        .filter(|o| o.pursuit_status == PursuitStatus::NotPursuing)
        .map(|o| NotPursuedLine {
            discovered_on: o.discovered_on,
            employer: employers.get(&o.employer_id).cloned().unwrap_or_default(),
            title: o.title.clone(),
            reason: o.not_pursuing_reason.clone(),
        })
        .collect()
}

fn status_at(data: &Dataset, application: &JobApplication, cutoff: Timestamp) -> ApplicationStatus {
    data.status_changes
        .iter()
        .filter(|c| c.job_application_id == application.id && c.effective_at <= cutoff)
        .max_by_key(|c| (c.effective_at, c.id))
        .map_or(application.status, |c| c.to_status)
}
