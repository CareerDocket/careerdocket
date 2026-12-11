use laravel::model::{BelongsTo, Faker, HasMany, IntoCreate, create, factory, model};
use laravel::prelude::*;
use laravel::str::Uuid;
use laravel::time::Timestamp;
use laravel::time::civil::Date;
use serde::{Deserialize, Serialize};

use crate::models::User;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum ProviderKind {
    VocationalRehabilitation,
    PlacementAgency,
    WorkforceProgram,
    CareerCounselor,
    UniversityCareerCenter,
    Recruiter,
    JobCoach,
    #[default]
    Other,
}

/// An organization that helps the user look for work. Recording one grants it no access...
#[model]
pub struct AssistanceProvider {
    pub id: Uuid,
    pub user_id: Uuid,
    pub organization_name: String,
    pub program_name: Option<String>,
    #[default]
    pub kind: ProviderKind,
    pub representative_name: Option<String>,
    pub email: Option<String>,
    pub phone: Option<String>,
    pub started_on: Option<Date>,
    pub ended_on: Option<Date>,
    pub notes: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub user: BelongsTo<User>,
    #[has_many]
    pub activities: HasMany<AssistanceActivity>,
}

owner_policy!(AssistanceProviderPolicy, AssistanceProvider);

#[factory(AssistanceProvider)]
pub struct AssistanceProviderFactory;

impl AssistanceProviderFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<AssistanceProvider> {
        create!(AssistanceProvider {
            user: User::factory(),
            organization_name: format!("{} Employment Services", fake.company()),
            kind: ProviderKind::PlacementAgency,
        })
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum AssistanceActivityKind {
    PostingIdentification,
    EmployerReferral,
    ResumeReview,
    InterviewPreparation,
    JobPlacement,
    JobCoaching,
    Training,
    AccommodationAssistance,
    TransportationAssistance,
    SelfEmploymentAssistance,
    Meeting,
    #[default]
    Other,
}

#[model]
pub struct AssistanceActivity {
    pub id: Uuid,
    pub user_id: Uuid,
    pub assistance_provider_id: Uuid,
    #[default]
    pub kind: AssistanceActivityKind,
    pub occurred_on: Date,
    pub description: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub assistance_provider: BelongsTo<AssistanceProvider>,
}

owner_policy!(AssistanceActivityPolicy, AssistanceActivity);
