use laravel::model::{BelongsTo, Faker, IntoCreate, create, factory, model};
use laravel::prelude::*;
use laravel::str::Uuid;
use laravel::time::Timestamp;
use laravel::time::civil::Date;
use serde::{Deserialize, Serialize};

use crate::models::User;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum CampaignStatus {
    Planned,
    #[default]
    Active,
    Paused,
    Completed,
    Archived,
}

#[model]
pub struct Campaign {
    pub id: Uuid,
    pub user_id: Uuid,
    pub name: String,
    pub description: Option<String>,
    pub starts_on: Date,
    pub ends_on: Option<Date>,
    #[default]
    pub status: CampaignStatus,
    pub goals: Option<String>,
    pub target_application_count: Option<i32>,
    pub target_interview_count: Option<i32>,
    pub notes: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub user: BelongsTo<User>,
}

owner_policy!(CampaignPolicy, Campaign);

#[factory(Campaign)]
pub struct CampaignFactory;

impl CampaignFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Campaign> {
        create!(Campaign {
            user: User::factory(),
            name: format!("{} search", fake.word()),
            starts_on: laravel::time::today(),
        })
    }
}
