use laravel::model::{BelongsTo, model};
use laravel::prelude::*;
use laravel::str::Uuid;
use laravel::time::Timestamp;
use laravel::time::civil::Date;
use serde::{Deserialize, Serialize};

use crate::models::{AssistanceProvider, Opportunity};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum ReferralSource {
    #[default]
    Agency,
    Employer,
    Recruiter,
    Personal,
    Other,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum Suitability {
    Suitable,
    Unsuitable,
    RequiresClarification,
    DuplicateOpportunity,
    NoLongerAvailable,
    #[default]
    NotEvaluated,
}

/// Someone pointing the user at an opportunity.
///
/// Whether the user applied, and what came of it, is read from the opportunity's applications
/// rather than stored here, so several referrals to one opportunity never count as several
/// applications...
#[model]
pub struct Referral {
    pub id: Uuid,
    pub user_id: Uuid,
    pub opportunity_id: Uuid,
    pub assistance_provider_id: Option<Uuid>,
    #[default]
    pub source: ReferralSource,
    pub referring_representative: Option<String>,
    pub referred_on: Date,
    #[default]
    pub suitability: Suitability,
    pub not_applied_reason: Option<String>,
    pub notes: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub opportunity: BelongsTo<Opportunity>,
    #[belongs_to]
    pub assistance_provider: BelongsTo<Option<AssistanceProvider>>,
}

owner_policy!(ReferralPolicy, Referral);
