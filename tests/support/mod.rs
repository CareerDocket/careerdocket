#![allow(dead_code)]

use app::models::{Employer, JobApplication, Opportunity, User};
use laravel::model::create;
use laravel::time::civil::Date;

/// An employer, opportunity and submitted application, all owned by `user`.
pub async fn application(user: &User, submitted_on: Date) -> laravel::Result<(Employer, Opportunity, JobApplication)> {
    let employer = Employer::factory().for_(Employer::user, user).create().await?;
    let opportunity = Opportunity::factory()
        .for_(Opportunity::user, user)
        .for_(Opportunity::employer, &employer)
        .create()
        .await?;
    let application = create!(JobApplication {
        user,
        opportunity: &opportunity,
        employer: &employer,
        submitted_on,
    })
    .await?;

    Ok((employer, opportunity, application))
}

pub fn date(text: &str) -> Date {
    text.parse().expect("a valid date")
}

pub const REQUIREMENTS: [&str; 10] = [
    "education_requirement",
    "experience_requirement",
    "certification_requirement",
    "driving_duties_requirement",
    "drivers_license_requirement",
    "personal_vehicle_requirement",
    "commute_transportation_requirement",
    "travel_requirement",
    "security_clearance_requirement",
    "work_authorization_requirement",
];
