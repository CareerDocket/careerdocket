use laravel::db;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use serde::Serialize;
use spatie_activitylog::Activity;

use crate::audit;
use crate::models::{AdminPolicy, JobApplication, Opportunity, User};

#[derive(Serialize)]
struct Health {
    database: bool,
    queued_jobs: Option<i64>,
    failed_jobs: Option<i64>,
}

#[derive(Serialize)]
struct AuditEvent {
    id: i64,
    event: Option<String>,
    description: String,
    causer_id: Option<String>,
    subject_id: Option<String>,
    created_at: Option<String>,
}

/// Aggregate statistics only: administrators never see users' employment records here...
pub async fn show(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    user.authorize(AdminPolicy::access, ()).await?;

    let stats = serde_json::json!({
        "users": User::query().count().await?,
        "verifiedUsers": User::query().filter(User::email_verified_at.is_not_null()).count().await?,
        "suspendedUsers": User::query().filter(User::suspended_at.is_not_null()).count().await?,
        "opportunities": Opportunity::query().count().await?,
        "applications": JobApplication::query().count().await?,
    });
    let health = Health {
        database: db::query!("SELECT 1").scalar::<i32>().await.is_ok(),
        queued_jobs: db::query!("SELECT COUNT(*) FROM jobs")
            .scalar::<i64>()
            .await
            .ok()
            .flatten(),
        failed_jobs: db::query!("SELECT COUNT(*) FROM failed_jobs")
            .scalar::<i64>()
            .await
            .ok()
            .flatten(),
    };
    let events: Vec<AuditEvent> = Activity::query()
        .filter(Activity::log_name.eq(audit::LOG))
        .order_by(Activity::id.desc())
        .limit(50)
        .get()
        .await?
        .into_iter()
        .map(|activity| AuditEvent {
            id: activity.id,
            event: activity.event.clone(),
            description: activity.description.clone(),
            causer_id: activity.causer_id.as_ref().map(ToString::to_string),
            subject_id: activity.subject_id.as_ref().map(ToString::to_string),
            created_at: Some(activity.created_at.to_string()),
        })
        .collect();

    Ok(inertia::render("admin/Overview", props! { stats, health, events }))
}
