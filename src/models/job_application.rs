use laravel::model::{BelongsTo, HasMany, model};
use laravel::prelude::*;
use laravel::str::Uuid;
use laravel::time::Timestamp;
use laravel::time::civil::Date;
use serde::{Deserialize, Serialize};

use crate::models::{ApplicationActivity, ApplicationStatusChange, Campaign, Employer, Interview, Opportunity, User};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum ApplicationStatus {
    Interested,
    PreparingApplication,
    #[default]
    Applied,
    ApplicationAcknowledged,
    UnderReview,
    RecruiterContacted,
    ScreeningScheduled,
    ScreeningCompleted,
    InterviewScheduled,
    InterviewCompleted,
    AdditionalInterview,
    AssessmentRequested,
    AssessmentCompleted,
    OfferReceived,
    OfferAccepted,
    OfferDeclined,
    Rejected,
    Withdrawn,
    PositionClosed,
    Archived,
}

impl ApplicationStatus {
    pub const CLOSED: [Self; 6] = [
        Self::OfferAccepted,
        Self::OfferDeclined,
        Self::Rejected,
        Self::Withdrawn,
        Self::PositionClosed,
        Self::Archived,
    ];

    pub const NOT_YET_SUBMITTED: [Self; 2] = [Self::Interested, Self::PreparingApplication];

    pub fn is_closed(self) -> bool {
        Self::CLOSED.contains(&self)
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum ApplicationMethod {
    #[default]
    CompanyWebsite,
    JobBoard,
    Email,
    InPerson,
    Recruiter,
    AgencySubmission,
    EmployeeReferral,
    Other,
}

#[model]
pub struct JobApplication {
    pub id: Uuid,
    pub user_id: Uuid,
    pub opportunity_id: Uuid,
    pub employer_id: Uuid,
    pub campaign_id: Option<Uuid>,
    #[default]
    pub status: ApplicationStatus,
    pub submitted_on: Option<Date>,
    #[default]
    pub method: ApplicationMethod,
    pub referral_source: Option<String>,
    pub resume_version: Option<String>,
    pub cover_letter_version: Option<String>,
    pub notes: Option<String>,
    pub expected_response_on: Option<Date>,
    pub follow_up_on: Option<Date>,
    pub closed_on: Option<Date>,
    pub closing_reason: Option<String>,
    pub offer_details: Option<String>,
    #[default]
    pub reminders_enabled: bool,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub user: BelongsTo<User>,
    #[belongs_to]
    pub opportunity: BelongsTo<Opportunity>,
    #[belongs_to]
    pub employer: BelongsTo<Employer>,
    #[belongs_to]
    pub campaign: BelongsTo<Option<Campaign>>,
    #[has_many]
    pub status_changes: HasMany<ApplicationStatusChange>,
    #[has_many(foreign_key = "job_application_id")]
    pub activities: HasMany<ApplicationActivity>,
    #[has_many(foreign_key = "job_application_id")]
    pub interviews: HasMany<Interview>,
}

impl JobApplication {
    pub fn is_submitted(&self) -> bool {
        self.submitted_on.is_some() && !ApplicationStatus::NOT_YET_SUBMITTED.contains(&self.status)
    }
}

owner_policy!(JobApplicationPolicy, JobApplication);
