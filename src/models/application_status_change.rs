use laravel::model::{BelongsTo, model};
use laravel::time::Timestamp;

use crate::models::{ApplicationStatus, JobApplication};

/// One entry in an application's status history.
///
/// `effective_at` is when the change happened, which may be earlier than when it was recorded...
#[model]
pub struct ApplicationStatusChange {
    pub id: u64,
    pub user_id: u64,
    pub job_application_id: u64,
    pub from_status: Option<ApplicationStatus>,
    pub to_status: ApplicationStatus,
    pub effective_at: Timestamp,
    pub explanation: Option<String>,
    #[serde(skip)]
    pub recorded_by_id: Option<u64>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to(foreign_key = "job_application_id")]
    pub application: BelongsTo<JobApplication>,
}
