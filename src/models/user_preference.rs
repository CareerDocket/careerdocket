use laravel::db::Json;
use laravel::model::{BelongsTo, model};
use laravel::prelude::*;
use laravel::str::Uuid;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

use crate::models::User;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum Appearance {
    #[default]
    System,
    Light,
    Dark,
}

#[model]
pub struct UserPreference {
    pub id: Uuid,
    pub user_id: Uuid,
    #[default]
    pub timezone: String,
    #[default]
    pub locale: String,
    #[default]
    pub currency: String,
    #[default]
    pub date_format: String,
    #[default]
    pub appearance: Appearance,
    #[default]
    pub preferred_employment_types: Json<Vec<String>>,
    #[default]
    pub preferred_workplace_arrangements: Json<Vec<String>>,
    #[default]
    pub target_job_titles: Json<Vec<String>>,
    #[default]
    pub follow_up_after_days: i32,
    #[default]
    pub response_threshold_days: i32,
    #[default]
    pub email_reminders: bool,
    #[default]
    pub in_app_reminders: bool,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub user: BelongsTo<User>,
}

impl UserPreference {
    /// Returns the user's preferences, creating the defaults on first use.
    pub async fn for_user(user: &User) -> laravel::Result<Self> {
        Self::first_or_create(
            Self::user_id.eq(user.id),
            laravel::model::create!(UserPreference { .. }),
        )
        .await
    }
}
