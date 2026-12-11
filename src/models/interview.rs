use laravel::model::{BelongsTo, model};
use laravel::prelude::*;
use laravel::str::Uuid;
use laravel::time::Timestamp;
use laravel::time::civil::Date;
use serde::{Deserialize, Serialize};

use crate::models::JobApplication;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum InterviewKind {
    Telephone,
    #[default]
    Video,
    InPerson,
    TechnicalAssessment,
    Panel,
    Other,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum InterviewStatus {
    #[default]
    Scheduled,
    Completed,
    Rescheduled,
    Canceled,
    EmployerDidNotAttend,
    ApplicantWithdrew,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum ThankYouStatus {
    #[default]
    NotSent,
    Sent,
    NotApplicable,
}

#[model]
pub struct Interview {
    pub id: Uuid,
    pub user_id: Uuid,
    pub job_application_id: Uuid,
    pub scheduled_at: Timestamp,
    #[default]
    pub timezone: String,
    pub duration_minutes: Option<i32>,
    #[default]
    pub kind: InterviewKind,
    pub stage: Option<String>,
    #[default]
    pub status: InterviewStatus,
    pub interviewers: Option<String>,
    pub location: Option<String>,
    pub meeting_url: Option<String>,
    pub preparation_notes: Option<String>,
    pub questions_asked: Option<String>,
    pub follow_up_notes: Option<String>,
    pub outcome: Option<String>,
    pub expected_response_on: Option<Date>,
    #[default]
    pub thank_you_status: ThankYouStatus,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to(foreign_key = "job_application_id")]
    pub application: BelongsTo<JobApplication>,
}

owner_policy!(InterviewPolicy, Interview);
