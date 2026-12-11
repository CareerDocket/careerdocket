mod admins;

use laravel::schedule::{self, Schedule};

use crate::jobs::SendDueReminders;

#[schedule::tasks]
fn schedule(schedule: &mut Schedule) {
    schedule
        .job(SendDueReminders)
        .every_five_minutes()
        .without_overlapping();
}
