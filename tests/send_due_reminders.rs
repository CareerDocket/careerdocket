use app::jobs::{SendDueReminders, send_due_reminders};
use app::mail::ReminderDue;
use app::models::{Reminder, User, UserPreference};
use laravel::mail;
use laravel::model::{create, update};
use laravel::testing::prelude::*;

#[laravel::test]
async fn due_reminders_are_notified_once(app: Application) -> laravel::Result<()> {
    let mail = mail::fake();
    let user = User::factory().create().await?;
    let mut preferences = UserPreference::for_user(&user).await?;
    update!(preferences { email_reminders: true }).await?;
    let reminder = create!(Reminder {
        user_id: user.id,
        title: "Follow up with Acme",
        due_at: laravel::now()
    })
    .await?;
    create!(Reminder {
        user_id: user.id,
        title: "Later",
        due_at: laravel::now().checked_add(2.days())?
    })
    .await?;

    app.job(SendDueReminders).await.assert_succeeded();
    assert_eq!(send_due_reminders().await?, 0, "a second run claims nothing");

    let reminder = Reminder::find_or_fail(reminder.id).await?;
    assert!(reminder.notified_at.is_some());
    assert_eq!(mail.queued::<ReminderDue>().len(), 1);

    Ok(())
}

#[laravel::test]
async fn reminders_are_not_emailed_without_consent(app: Application) -> laravel::Result<()> {
    let mail = mail::fake();
    let user = User::factory().create().await?;
    create!(Reminder {
        user_id: user.id,
        title: "Follow up",
        due_at: laravel::now()
    })
    .await?;

    app.job(SendDueReminders).await.assert_succeeded();

    mail.assert_nothing_sent();
    assert!(mail.queued::<ReminderDue>().is_empty());

    Ok(())
}

#[laravel::test]
async fn future_reminders_wait_until_they_are_due(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let reminder = create!(Reminder {
        user_id: user.id,
        title: "Later",
        due_at: laravel::now().checked_add(1.day())?
    })
    .await?;

    assert_eq!(send_due_reminders().await?, 0);

    app.travel(25.hours());
    assert_eq!(send_due_reminders().await?, 1);
    assert!(Reminder::find_or_fail(reminder.id).await?.notified_at.is_some());

    Ok(())
}
