use laravel::db;
use laravel::model::{create, update};
use laravel::time::Timestamp;

use crate::actions::reminders;
use crate::models::{
    ActivityKind, ApplicationStatus, ApplicationStatusChange, JobApplication, Opportunity, PursuitStatus, User,
};
use crate::support::dates;

/// Records a new application, its first history entry, and its follow-up reminder together.
pub async fn submit(
    user: &User,
    opportunity: &mut Opportunity,
    application: impl IntoFuture<Output = laravel::Result<JobApplication>>,
) -> laravel::Result<JobApplication> {
    let application = db::transaction(async |_| {
        let application = application.await?;

        create!(ApplicationStatusChange {
            user_id: user.id,
            application: &application,
            from_status: None::<ApplicationStatus>,
            to_status: application.status,
            effective_at: effective_time(&application),
            explanation: "Application recorded.",
            recorded_by_id: user.id,
        })
        .await?;

        if application.is_submitted() {
            create!(crate::models::ApplicationActivity {
                user_id: user.id,
                application: &application,
                kind: ActivityKind::ApplicationSubmitted,
                occurred_at: effective_time(&application),
            })
            .await?;
        }

        if opportunity.pursuit_status != PursuitStatus::Pursuing {
            update!(opportunity {
                pursuit_status: PursuitStatus::Pursuing,
                not_pursuing_reason: None
            })
            .await?;
        }

        Ok(application)
    })
    .await?;

    reminders::sync_application(&application).await?;

    Ok(application)
}

/// Moves an application to a new status and writes the matching history entry atomically.
///
/// Any status may follow any other, so users can reopen closed applications or correct mistakes...
pub async fn change_status(
    actor: &User,
    application: &mut JobApplication,
    to: ApplicationStatus,
    effective_at: Timestamp,
    explanation: Option<String>,
) -> laravel::Result<()> {
    let from = application.status;

    db::transaction(async |_| {
        let closed_on = if to.is_closed() {
            application.closed_on.or(Some(laravel::time::today()))
        } else {
            None
        };

        update!(application {
            status: to,
            closed_on: closed_on
        })
        .await?;

        create!(ApplicationStatusChange {
            user_id: application.user_id,
            job_application_id: application.id,
            from_status: Some(from),
            to_status: to,
            effective_at,
            explanation,
            recorded_by_id: actor.id,
        })
        .await?;

        Ok(())
    })
    .await?;

    reminders::sync_application(application).await
}

/// Applications record a submission date, not a time, so history entries use midday UTC...
fn effective_time(application: &JobApplication) -> Timestamp {
    application
        .submitted_on
        .and_then(|date| dates::at(date.at(12, 0, 0, 0), "UTC").ok())
        .unwrap_or_else(|| laravel::now().timestamp())
}
