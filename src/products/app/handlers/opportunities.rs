use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::numeric::Decimal;
use laravel::prelude::*;
use laravel::str::Uuid;
use laravel::time::civil::Date;
use laravel::validation::{Rule, Rules, ValidatesRequest};
use serde::Serialize;

use crate::http::ownership;
use crate::models::{
    Campaign, DiscoveryChannel, Employer, EmploymentBarrier, EmploymentType, JobApplication, Opportunity,
    OpportunityPolicy, PursuitStatus, Referral, Requirement, SalaryInterval, User, WorkplaceArrangement,
};
use crate::support::choices;

#[laravel::input(fills = Opportunity)]
pub struct OpportunityForm {
    #[validate(required)]
    employer_id: Uuid,
    campaign_id: Option<Uuid>,
    #[validate(required, max_length(255))]
    title: String,
    #[validate(max_length(50000))]
    description: Option<String>,
    #[validate(url, max_length(2048))]
    posting_url: Option<String>,
    #[validate(max_length(255))]
    posting_reference: Option<String>,
    #[validate(max_length(255))]
    posting_source: Option<String>,
    discovery_channel: DiscoveryChannel,
    discovered_on: Date,
    posted_on: Option<Date>,
    deadline_on: Option<Date>,
    employment_type: EmploymentType,
    #[validate(max_length(255))]
    seniority: Option<String>,
    workplace_arrangement: WorkplaceArrangement,
    #[validate(max_length(255))]
    location: Option<String>,
    #[validate(min_value(0), max_value(9999999999))]
    salary_min: Option<Decimal>,
    #[validate(min_value(0), max_value(9999999999))]
    salary_max: Option<Decimal>,
    #[transform(uppercase)]
    #[validate(regex(r"\A[A-Z]{3}\z"))]
    salary_currency: Option<String>,
    salary_interval: Option<SalaryInterval>,
    education_requirement: Requirement,
    experience_requirement: Requirement,
    certification_requirement: Requirement,
    #[validate(max_length(10000))]
    requirement_details: Option<String>,
    driving_duties_requirement: Requirement,
    drivers_license_requirement: Requirement,
    personal_vehicle_requirement: Requirement,
    commute_transportation_requirement: Requirement,
    travel_requirement: Requirement,
    security_clearance_requirement: Requirement,
    work_authorization_requirement: Requirement,
    pursuit_status: PursuitStatus,
    #[validate(required_if(pursuit_status, "not_pursuing"), max_length(5000))]
    not_pursuing_reason: Option<String>,
    #[validate(max_length(10000))]
    notes: Option<String>,
}

impl ValidatesRequest for OpportunityForm {
    async fn authorize(request: &Request) -> laravel::Result<bool> {
        request.authenticated().await
    }

    async fn rules(&self, request: &Request, rules: Rules) -> laravel::Result<Rules> {
        let user_id = ownership::user_id(request).await?;

        Ok(rules
            .field(
                "employer_id",
                [Rule::exists(Employer::id).filter(Employer::user_id.eq(user_id))],
            )
            .field(
                "campaign_id",
                [Rule::exists(Campaign::id).filter(Campaign::user_id.eq(user_id))],
            ))
    }
}

#[laravel::query]
#[derive(Serialize)]
pub struct OpportunityFilters {
    #[validate(max_length(100))]
    search: Option<String>,
    pursuit_status: Option<PursuitStatus>,
    discovery_channel: Option<DiscoveryChannel>,
    campaign_id: Option<Uuid>,
    employer_id: Option<Uuid>,
    #[default = 1]
    #[validate(min_value(1))]
    page: u32,
}

#[laravel::query]
pub struct NewOpportunity {
    employer_id: Option<Uuid>,
    campaign_id: Option<Uuid>,
}

pub async fn index(
    Authenticated(user): Authenticated<User>,
    Query(filters): Query<OpportunityFilters>,
) -> laravel::Result<Page> {
    let opportunities = Opportunity::query()
        .filter(Opportunity::user_id.eq(user.id))
        .filter(filters.search.as_ref().map(|term| {
            Opportunity::title.contains(term)
                | Opportunity::description.contains(term)
                | Opportunity::notes.contains(term)
                | Opportunity::location.contains(term)
        }))
        .filter(
            filters
                .pursuit_status
                .map(|status| Opportunity::pursuit_status.eq(status)),
        )
        .filter(
            filters
                .discovery_channel
                .map(|channel| Opportunity::discovery_channel.eq(channel)),
        )
        .filter(filters.campaign_id.map(|id| Opportunity::campaign_id.eq(id)))
        .filter(filters.employer_id.map(|id| Opportunity::employer_id.eq(id)))
        .with(Opportunity::employer)
        .with_count((Opportunity::applications, Opportunity::referrals))
        .order_by(Opportunity::discovered_on.desc())
        .order_by(Opportunity::id.desc())
        .paginate(25)
        .await?
        .appends(&filters);

    Ok(inertia::render(
        "app/opportunities/Index",
        props! {
            opportunities,
            filters,
            employers => choices::employers(&user).await?,
            campaigns => choices::campaigns(&user).await?,
        },
    ))
}

pub async fn create(
    Authenticated(user): Authenticated<User>,
    Query(defaults): Query<NewOpportunity>,
) -> laravel::Result<Page> {
    Ok(inertia::render(
        "app/opportunities/Form",
        props! {
            opportunity => None::<Opportunity>,
            defaults => serde_json::json!({ "employer_id": defaults.employer_id, "campaign_id": defaults.campaign_id }),
            today => laravel::time::today(),
            employers => choices::employers(&user).await?,
            campaigns => choices::campaigns(&user).await?,
        },
    ))
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    Valid(form): Valid<OpportunityForm>,
) -> laravel::Result<Redirect> {
    let opportunity = create!(Opportunity { user: &user, ..form }).await?;

    inertia::flash("toast", "Opportunity saved.")?;

    Ok(redirect!(show, &opportunity))
}

pub async fn show(Authenticated(user): Authenticated<User>, opportunity: Opportunity) -> laravel::Result<Page> {
    user.authorize(OpportunityPolicy::manage, &opportunity).await?;

    let opportunity = Opportunity::query()
        .with((Opportunity::employer, Opportunity::campaign))
        .find_or_fail(opportunity.id)
        .await?;
    let applications = JobApplication::query()
        .filter(JobApplication::opportunity_id.eq(opportunity.id) & JobApplication::user_id.eq(user.id))
        .order_by(JobApplication::created_at.desc())
        .order_by(JobApplication::id.desc())
        .get()
        .await?;
    let referrals = Referral::query()
        .filter(Referral::opportunity_id.eq(opportunity.id) & Referral::user_id.eq(user.id))
        .with(Referral::assistance_provider)
        .order_by(Referral::referred_on.desc())
        .get()
        .await?;
    let barriers = EmploymentBarrier::query()
        .filter(EmploymentBarrier::opportunity_id.eq(opportunity.id) & EmploymentBarrier::user_id.eq(user.id))
        .with(EmploymentBarrier::barrier_category)
        .order_by(EmploymentBarrier::identified_on.desc())
        .get()
        .await?;

    Ok(inertia::render(
        "app/opportunities/Show",
        props! { opportunity, applications, referrals, barriers },
    ))
}

pub async fn edit(Authenticated(user): Authenticated<User>, opportunity: Opportunity) -> laravel::Result<Page> {
    user.authorize(OpportunityPolicy::manage, &opportunity).await?;

    Ok(inertia::render(
        "app/opportunities/Form",
        props! {
            opportunity => Some(opportunity),
            defaults => serde_json::json!({}),
            today => laravel::time::today(),
            employers => choices::employers(&user).await?,
            campaigns => choices::campaigns(&user).await?,
        },
    ))
}

pub async fn update(
    Authenticated(user): Authenticated<User>,
    mut opportunity: Opportunity,
    Valid(form): Valid<OpportunityForm>,
) -> laravel::Result<Redirect> {
    user.authorize(OpportunityPolicy::manage, &opportunity).await?;

    update!(opportunity { ..form }).await?;

    inertia::flash("toast", "Opportunity saved.")?;

    Ok(redirect!(show, &opportunity))
}

pub async fn destroy(Authenticated(user): Authenticated<User>, opportunity: Opportunity) -> laravel::Result<Redirect> {
    user.authorize(OpportunityPolicy::manage, &opportunity).await?;

    opportunity.delete().await?;

    inertia::flash("toast", "Opportunity deleted.")?;

    Ok(redirect!(index))
}
