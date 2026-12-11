use laravel::mail;
use laravel::model::update;
use laravel::queue::{Queueable, job};

use crate::mail::ReminderDue;
use crate::models::{Reminder, User, UserPreference};

/// Marks due reminders as notified, emailing users who opted in.
///
/// Each reminder is claimed with a conditional update before anything is sent, so overlapping
/// runs never notify twice...
#[derive(Queueable)]
pub struct SendDueReminders;

#[job]
impl SendDueReminders {
    pub async fn handle(self) -> laravel::Result<()> {
        send_due_reminders().await.map(|_| ())
    }
}

/// Returns how many reminders this run claimed.
pub async fn send_due_reminders() -> laravel::Result<u64> {
    let now = laravel::now().timestamp();
    let due = Reminder::query()
        .filter(Reminder::due_at.le(now) & Reminder::completed_at.is_null() & Reminder::notified_at.is_null())
        .order_by(Reminder::due_at)
        .limit(500)
        .get()
        .await?;

    let mut claimed = 0;

    for reminder in due {
        let won = update!(Reminder::query().filter(Reminder::id.eq(reminder.id) & Reminder::notified_at.is_null()) {
            notified_at: now,
        })
        .await?;

        if won == 0 {
            continue;
        }
        claimed += 1;

        let Some(user) = User::find(reminder.user_id).await? else {
            continue;
        };
        let wants_email = UserPreference::first_where(UserPreference::user_id.eq(user.id))
            .await?
            .is_some_and(|p| p.email_reminders);

        if wants_email && user.email_verified_at.is_some() && !user.is_suspended() {
            mail::to(&user)
                .queue(ReminderDue {
                    name: user.name.clone(),
                    title: reminder.title.clone(),
                })
                .await?;
        }
    }

    Ok(claimed)
}
