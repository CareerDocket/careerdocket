use laravel::http::Download;
use laravel::prelude::*;

use crate::models::{Interview, InterviewPolicy, JobApplication, User};

/// Downloads an interview as an iCalendar file, so no calendar account is needed...
pub async fn show(Authenticated(user): Authenticated<User>, interview: Interview) -> laravel::Result<Response> {
    user.authorize(InterviewPolicy::manage, &interview).await?;

    let application = JobApplication::query()
        .with((JobApplication::opportunity, JobApplication::employer))
        .find_or_fail(interview.job_application_id)
        .await?;

    let starts = interview.scheduled_at;
    let minutes = i64::from(interview.duration_minutes.unwrap_or(60));
    let ends = starts.checked_add(laravel::time::SignedDuration::from_mins(minutes))?;
    let stamp = |t: laravel::time::Timestamp| t.strftime("%Y%m%dT%H%M%SZ").to_string();
    let location = interview
        .meeting_url
        .clone()
        .or(interview.location.clone())
        .unwrap_or_default();
    let summary = format!(
        "Interview: {} at {}",
        application.opportunity.title, application.employer.name
    );

    let body = [
        "BEGIN:VCALENDAR".to_owned(),
        "VERSION:2.0".to_owned(),
        "PRODID:-//CareerDocket//Interview//EN".to_owned(),
        "BEGIN:VEVENT".to_owned(),
        format!("UID:interview-{}@careerdocket", interview.id),
        format!("DTSTAMP:{}", stamp(laravel::now().timestamp())),
        format!("DTSTART:{}", stamp(starts)),
        format!("DTEND:{}", stamp(ends)),
        format!("SUMMARY:{}", escape(&summary)),
        format!("LOCATION:{}", escape(&location)),
        "END:VEVENT".to_owned(),
        "END:VCALENDAR".to_owned(),
    ]
    .join("\r\n");

    Ok(Download::new(format!("interview-{}.ics", interview.id), body)
        .with_headers([
            ("content-type", "text/calendar; charset=utf-8"),
            ("cache-control", "private, no-store"),
        ])
        .into_response())
}

fn escape(text: &str) -> String {
    text.replace('\\', r"\\")
        .replace(';', r"\;")
        .replace(',', r"\,")
        .replace(['\r', '\n'], " ")
}
