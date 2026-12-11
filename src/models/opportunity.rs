use laravel::model::{BelongsTo, Faker, HasMany, IntoCreate, create, factory, model};
use laravel::numeric::Decimal;
use laravel::prelude::*;
use laravel::str::Uuid;
use laravel::time::Timestamp;
use laravel::time::civil::Date;
use serde::{Deserialize, Serialize};

use crate::models::{Campaign, Employer, JobApplication, Referral, Requirement, User};

/// How the user first learned about an opportunity.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum DiscoveryChannel {
    #[default]
    Independent,
    AgencyReferral,
    EmployerReferral,
    RecruiterInitiated,
    PersonalReferral,
    Other,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum EmploymentType {
    #[default]
    FullTime,
    PartTime,
    Contract,
    Temporary,
    Internship,
    Apprenticeship,
    Seasonal,
    Other,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum WorkplaceArrangement {
    OnSite,
    Hybrid,
    Remote,
    #[default]
    Unspecified,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum SalaryInterval {
    Hour,
    Day,
    Week,
    Month,
    Year,
}

/// Whether the user intends to apply.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum PursuitStatus {
    #[default]
    Considering,
    Pursuing,
    NotPursuing,
}

#[model]
pub struct Opportunity {
    pub id: Uuid,
    pub user_id: Uuid,
    pub employer_id: Uuid,
    pub campaign_id: Option<Uuid>,
    pub title: String,
    pub description: Option<String>,
    pub posting_url: Option<String>,
    pub posting_reference: Option<String>,
    pub posting_source: Option<String>,
    #[default]
    pub discovery_channel: DiscoveryChannel,
    pub discovered_on: Date,
    pub posted_on: Option<Date>,
    pub deadline_on: Option<Date>,
    #[default]
    pub employment_type: EmploymentType,
    pub seniority: Option<String>,
    #[default]
    pub workplace_arrangement: WorkplaceArrangement,
    pub location: Option<String>,
    pub salary_min: Option<Decimal>,
    pub salary_max: Option<Decimal>,
    pub salary_currency: Option<String>,
    pub salary_interval: Option<SalaryInterval>,
    #[default]
    pub education_requirement: Requirement,
    #[default]
    pub experience_requirement: Requirement,
    #[default]
    pub certification_requirement: Requirement,
    pub requirement_details: Option<String>,
    /// The job itself involves driving, such as deliveries or site visits...
    #[default]
    pub driving_duties_requirement: Requirement,
    #[default]
    pub drivers_license_requirement: Requirement,
    #[default]
    pub personal_vehicle_requirement: Requirement,
    /// Reliable transportation to a fixed workplace, which public transit or rides may satisfy...
    #[default]
    pub commute_transportation_requirement: Requirement,
    #[default]
    pub travel_requirement: Requirement,
    #[default]
    pub security_clearance_requirement: Requirement,
    #[default]
    pub work_authorization_requirement: Requirement,
    #[default]
    pub pursuit_status: PursuitStatus,
    pub not_pursuing_reason: Option<String>,
    pub notes: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub user: BelongsTo<User>,
    #[belongs_to]
    pub employer: BelongsTo<Employer>,
    #[belongs_to]
    pub campaign: BelongsTo<Option<Campaign>>,
    #[has_many]
    pub applications: HasMany<JobApplication>,
    #[has_many]
    pub referrals: HasMany<Referral>,
}

owner_policy!(OpportunityPolicy, Opportunity);

#[factory(Opportunity)]
pub struct OpportunityFactory;

impl OpportunityFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Opportunity> {
        create!(Opportunity {
            user: User::factory(),
            employer: Employer::factory(),
            title: fake
                .pick(&["Software Engineer", "IT Support Specialist", "Data Analyst"])
                .to_string(),
            discovered_on: laravel::time::today(),
        })
    }
}
