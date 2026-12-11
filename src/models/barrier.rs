use laravel::db::Condition;
use laravel::model::{BelongsTo, model};
use laravel::prelude::*;
use laravel::str::Uuid;
use laravel::time::Timestamp;
use laravel::time::civil::Date;
use serde::{Deserialize, Serialize};

use crate::models::{JobApplication, Opportunity, User};

/// A kind of barrier. Rows without a user are the defaults everyone shares...
#[model]
pub struct BarrierCategory {
    pub id: Uuid,
    pub user_id: Option<Uuid>,
    #[serde(skip)]
    pub key: Option<String>,
    pub name: String,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

impl BarrierCategory {
    pub fn available_to(user: &User) -> Condition {
        Self::user_id.is_null() | Self::user_id.eq(user.id)
    }

    pub fn is_default(&self) -> bool {
        self.user_id.is_none()
    }
}

pub struct BarrierCategoryPolicy;

#[laravel::auth::policy]
impl BarrierCategoryPolicy {
    pub fn manage(user: &User, category: &BarrierCategory) -> laravel::auth::Access {
        if category.user_id == Some(user.id) {
            laravel::auth::Access::allow()
        } else {
            laravel::auth::Access::deny_as_not_found()
        }
    }
}

/// Whether the posting stated a requirement or the user inferred it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum RequirementBasis {
    #[default]
    Explicit,
    Inferred,
}

#[model]
pub struct EmploymentBarrier {
    pub id: Uuid,
    pub user_id: Uuid,
    pub barrier_category_id: Uuid,
    pub opportunity_id: Option<Uuid>,
    pub job_application_id: Option<Uuid>,
    pub description: String,
    pub identified_on: Date,
    pub information_source: Option<String>,
    #[default]
    pub requirement_basis: RequirementBasis,
    #[default]
    pub prevented_application: bool,
    #[default]
    pub prevented_interview: bool,
    #[default]
    pub prevented_employment: bool,
    pub resolved_on: Option<Date>,
    pub notes: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub barrier_category: BelongsTo<BarrierCategory>,
    #[belongs_to]
    pub opportunity: BelongsTo<Option<Opportunity>>,
    #[belongs_to(foreign_key = "job_application_id")]
    pub application: BelongsTo<Option<JobApplication>>,
}

owner_policy!(EmploymentBarrierPolicy, EmploymentBarrier);
