use laravel::model::{BelongsTo, model};
use laravel::prelude::*;
use laravel::str::Uuid;
use laravel::time::Timestamp;
use laravel::time::civil::Date;
use serde::{Deserialize, Serialize};

use crate::models::{EmployerContact, JobApplication};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum ActivityKind {
    ApplicationSubmitted,
    AutomatedAcknowledgment,
    HumanResponse,
    EmailSent,
    EmailReceived,
    TelephoneCall,
    InterviewInvitation,
    InterviewCompleted,
    FollowUpSent,
    AssessmentRequested,
    AssessmentCompleted,
    DocumentSubmitted,
    StatusChanged,
    BarrierIdentified,
    OfferReceived,
    RejectionReceived,
    PersonalNote,
}

impl ActivityKind {
    /// The classification a new activity of this kind starts with; the user may change it...
    pub fn default_response_type(self) -> ResponseType {
        match self {
            Self::AutomatedAcknowledgment => ResponseType::Automated,
            Self::HumanResponse | Self::InterviewInvitation | Self::OfferReceived | Self::AssessmentRequested => {
                ResponseType::Human
            }
            Self::EmailReceived | Self::TelephoneCall | Self::RejectionReceived => ResponseType::Unclassified,
            _ => ResponseType::NotAResponse,
        }
    }

    pub fn is_applicant_follow_up(self) -> bool {
        matches!(self, Self::FollowUpSent | Self::EmailSent)
    }
}

/// Whether an activity is employer communication, and whether a person or a system sent it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum ResponseType {
    Automated,
    Human,
    Unclassified,
    #[default]
    NotAResponse,
}

#[model]
pub struct ApplicationActivity {
    pub id: Uuid,
    pub user_id: Uuid,
    pub job_application_id: Uuid,
    pub employer_contact_id: Option<Uuid>,
    pub kind: ActivityKind,
    #[default]
    pub response_type: ResponseType,
    pub occurred_at: Timestamp,
    pub description: Option<String>,
    pub follow_up_action: Option<String>,
    pub follow_up_on: Option<Date>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to(foreign_key = "job_application_id")]
    pub application: BelongsTo<JobApplication>,
    #[belongs_to]
    pub employer_contact: BelongsTo<Option<EmployerContact>>,
}

owner_policy!(ApplicationActivityPolicy, ApplicationActivity);
