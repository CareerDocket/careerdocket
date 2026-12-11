use laravel::inertia;
use laravel::model::update;
use laravel::prelude::*;

use crate::models::{Reminder, ReminderPolicy, User};

pub async fn store(Authenticated(user): Authenticated<User>, mut reminder: Reminder) -> laravel::Result<Redirect> {
    user.authorize(ReminderPolicy::manage, &reminder).await?;

    update!(reminder {
        completed_at: laravel::now()
    })
    .await?;

    inertia::flash("toast", "Reminder completed.")?;

    Ok(Redirect::back())
}

pub async fn destroy(Authenticated(user): Authenticated<User>, mut reminder: Reminder) -> laravel::Result<Redirect> {
    user.authorize(ReminderPolicy::manage, &reminder).await?;

    update!(reminder { completed_at: None }).await?;

    inertia::flash("toast", "Reminder reopened.")?;

    Ok(Redirect::back())
}
