use laravel::http::Download;
use laravel::prelude::*;
use serde_json::json;

use crate::models::{
    ApplicationActivity, ApplicationStatusChange, AssistanceActivity, AssistanceProvider, BarrierCategory, Campaign,
    Employer, EmployerContact, EmploymentBarrier, Interview, JobApplication, Opportunity, Referral, Reminder,
    TermsAcceptance, User, UserPreference,
};

/// Every record the user owns, as JSON, so they can take their data elsewhere...
pub async fn show(Authenticated(user): Authenticated<User>) -> laravel::Result<Response> {
    let id = user.id;
    let export = json!({
        "format": "careerdocket-export",
        "version": 1,
        "exported_at": laravel::now().timestamp(),
        "account": { "name": &user.name, "email": &user.email, "created_at": user.created_at },
        "preferences": UserPreference::first_where(UserPreference::user_id.eq(id)).await?,
        "campaigns": Campaign::query().filter(Campaign::user_id.eq(id)).order_by(Campaign::id).get().await?,
        "employers": Employer::query().filter(Employer::user_id.eq(id)).order_by(Employer::id).get().await?,
        "employer_contacts": EmployerContact::query().filter(EmployerContact::user_id.eq(id)).order_by(EmployerContact::id).get().await?,
        "opportunities": Opportunity::query().filter(Opportunity::user_id.eq(id)).order_by(Opportunity::id).get().await?,
        "applications": JobApplication::query().filter(JobApplication::user_id.eq(id)).order_by(JobApplication::id).get().await?,
        "application_status_changes": ApplicationStatusChange::query().filter(ApplicationStatusChange::user_id.eq(id)).order_by(ApplicationStatusChange::id).get().await?,
        "application_activities": ApplicationActivity::query().filter(ApplicationActivity::user_id.eq(id)).order_by(ApplicationActivity::id).get().await?,
        "interviews": Interview::query().filter(Interview::user_id.eq(id)).order_by(Interview::id).get().await?,
        "assistance_providers": AssistanceProvider::query().filter(AssistanceProvider::user_id.eq(id)).order_by(AssistanceProvider::id).get().await?,
        "assistance_activities": AssistanceActivity::query().filter(AssistanceActivity::user_id.eq(id)).order_by(AssistanceActivity::id).get().await?,
        "referrals": Referral::query().filter(Referral::user_id.eq(id)).order_by(Referral::id).get().await?,
        "barrier_categories": BarrierCategory::query().filter(BarrierCategory::user_id.eq(id)).order_by(BarrierCategory::id).get().await?,
        "employment_barriers": EmploymentBarrier::query().filter(EmploymentBarrier::user_id.eq(id)).order_by(EmploymentBarrier::id).get().await?,
        "reminders": Reminder::query().filter(Reminder::user_id.eq(id)).order_by(Reminder::id).get().await?,
        "terms_acceptances": TermsAcceptance::query().filter(TermsAcceptance::user_id.eq(id)).order_by(TermsAcceptance::id).get().await?,
    });

    let name = format!("careerdocket-data-{}.json", laravel::time::today());

    Ok(Download::new(name, serde_json::to_vec_pretty(&export)?)
        .with_header("cache-control", "private, no-store")
        .into_response())
}
