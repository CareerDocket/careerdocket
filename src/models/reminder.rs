use laravel::model::{BelongsTo, model};
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

use crate::models::{Interview, JobApplication};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum ReminderKind {
    ApplicationDeadline,
    Interview,
    FollowUp,
    ExpectedResponse,
    Assessment,
    Task,
    #[default]
    Custom,
}

#[model]
pub struct Reminder {
    pub id: u64,
    pub user_id: u64,
    pub job_application_id: Option<u64>,
    pub interview_id: Option<u64>,
    #[default]
    pub kind: ReminderKind,
    pub title: String,
    pub notes: Option<String>,
    pub due_at: Timestamp,
    pub completed_at: Option<Timestamp>,
    pub notified_at: Option<Timestamp>,
    /// Identifies a reminder CareerDocket created itself, so it's never created twice...
    #[serde(skip)]
    pub automation_key: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to(foreign_key = "job_application_id")]
    pub application: BelongsTo<Option<JobApplication>>,
    #[belongs_to]
    pub interview: BelongsTo<Option<Interview>>,
}

owner_policy!(ReminderPolicy, Reminder);
