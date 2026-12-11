//! Keeps CareerDocket's own reminders in step with the records they're about.
//!
//! Each automatic reminder has an `automation_key`, unique per user, so syncing twice never
//! creates a duplicate...

use laravel::model::{create, update};
use laravel::str::Uuid;
use laravel::time::{Timestamp, ToSpan};

use crate::models::{
    ApplicationActivity, Interview, InterviewStatus, JobApplication, Reminder, ReminderKind, ResponseType,
    UserPreference,
};
use crate::support::dates;

pub async fn sync_application(application: &JobApplication) -> laravel::Result<()> {
    let key = format!("application:{}:follow-up", application.id);
    let due_at = follow_up_due_at(application).await?;

    match due_at {
        Some(due_at) => {
            let title = "Consider following up on your application".to_owned();
            upsert(
                application.user_id,
                &key,
                ReminderKind::FollowUp,
                title,
                due_at,
                Some(application.id),
                None,
            )
            .await
        }
        None => complete(application.user_id, &key).await,
    }
}

pub async fn sync_interview(interview: &Interview) -> laravel::Result<()> {
    let key = format!("interview:{}:upcoming", interview.id);

    if interview.status != InterviewStatus::Scheduled && interview.status != InterviewStatus::Rescheduled {
        return complete(interview.user_id, &key).await;
    }

    let due_at = interview.scheduled_at.checked_sub(24.hours())?;
    let title = "Upcoming interview".to_owned();

    upsert(
        interview.user_id,
        &key,
        ReminderKind::Interview,
        title,
        due_at,
        Some(interview.job_application_id),
        Some(interview.id),
    )
    .await
}

/// When a follow-up is due, or `None` when the application no longer needs one.
async fn follow_up_due_at(application: &JobApplication) -> laravel::Result<Option<Timestamp>> {
    if !application.reminders_enabled || application.status.is_closed() || !application.is_submitted() {
        return Ok(None);
    }

    let human_response = ApplicationActivity::query()
        .filter(ApplicationActivity::job_application_id.eq(application.id))
        .filter(ApplicationActivity::response_type.eq(ResponseType::Human))
        .exists()
        .await?;

    if human_response {
        return Ok(None);
    }

    let preferences = UserPreference::first_where(UserPreference::user_id.eq(application.user_id)).await?;
    let (days, timezone) = preferences
        .map(|p| (p.follow_up_after_days, p.timezone))
        .unwrap_or((7, "UTC".to_owned()));

    let date = match application.follow_up_on {
        Some(date) => date,
        None => match application.submitted_on {
            Some(submitted) => submitted.checked_add(i64::from(days).days())?,
            None => return Ok(None),
        },
    };

    Ok(Some(dates::at(date.at(9, 0, 0, 0), &timezone)?))
}

async fn upsert(
    user_id: Uuid,
    key: &str,
    kind: ReminderKind,
    title: String,
    due_at: Timestamp,
    application_id: Option<Uuid>,
    interview_id: Option<Uuid>,
) -> laravel::Result<()> {
    let existing = Reminder::first_where(Reminder::user_id.eq(user_id) & Reminder::automation_key.eq(key)).await?;

    match existing {
        Some(mut reminder) => {
            if reminder.due_at != due_at {
                update!(reminder {
                    due_at,
                    completed_at: None,
                    notified_at: None
                })
                .await?;
            }
        }
        None => {
            create!(Reminder {
                user_id,
                kind,
                title,
                due_at,
                automation_key: key,
                job_application_id: application_id,
                interview_id: interview_id,
            })
            .await?;
        }
    }

    Ok(())
}

async fn complete(user_id: Uuid, key: &str) -> laravel::Result<()> {
    update!(Reminder::query().filter(
        Reminder::user_id.eq(user_id) & Reminder::automation_key.eq(key) & Reminder::completed_at.is_null()
    ) {
        completed_at: laravel::now(),
    })
    .await?;

    Ok(())
}
