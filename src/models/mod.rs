/// Defines the policy for a record owned by a single user.
///
/// Other users get a `404`, so they can't learn whether the record exists...
macro_rules! owner_policy {
    ($policy:ident, $model:ty) => {
        pub struct $policy;

        #[laravel::auth::policy]
        impl $policy {
            pub fn manage(user: &crate::models::User, record: &$model) -> laravel::auth::Access {
                if record.user_id == user.id {
                    laravel::auth::Access::allow()
                } else {
                    laravel::auth::Access::deny_as_not_found()
                }
            }
        }
    };
}

mod application_activity;
mod application_status_change;
mod assistance;
mod barrier;
mod campaign;
mod employer;
mod interview;
mod job_application;
mod opportunity;
mod referral;
mod reminder;
mod requirement;
mod role;
mod terms_acceptance;
mod user;
mod user_preference;

pub use application_activity::{ActivityKind, ApplicationActivity, ApplicationActivityPolicy, ResponseType};
pub use application_status_change::ApplicationStatusChange;
pub use assistance::{
    AssistanceActivity, AssistanceActivityKind, AssistanceActivityPolicy, AssistanceProvider,
    AssistanceProviderFactory, AssistanceProviderPolicy, ProviderKind,
};
pub use barrier::{
    BarrierCategory, BarrierCategoryPolicy, EmploymentBarrier, EmploymentBarrierPolicy, RequirementBasis,
};
pub use campaign::{Campaign, CampaignFactory, CampaignPolicy, CampaignStatus};
pub use employer::{Employer, EmployerContact, EmployerContactPolicy, EmployerFactory, EmployerPolicy};
pub use interview::{Interview, InterviewKind, InterviewPolicy, InterviewStatus, ThankYouStatus};
pub use job_application::{ApplicationMethod, ApplicationStatus, JobApplication, JobApplicationPolicy};
pub use opportunity::{
    DiscoveryChannel, EmploymentType, Opportunity, OpportunityFactory, OpportunityPolicy, PursuitStatus,
    SalaryInterval, WorkplaceArrangement,
};
pub use referral::{Referral, ReferralPolicy, ReferralSource, Suitability};
pub use reminder::{Reminder, ReminderKind, ReminderPolicy};
pub use requirement::Requirement;
pub use role::{Permission, Role};
pub use terms_acceptance::{AcceptanceContext, TermsAcceptance};
pub use user::{AdminPolicy, User, UserFactory};
pub use user_preference::{Appearance, UserPreference};
