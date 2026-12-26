#![allow(dead_code)]

use app::models::{AcceptanceContext, Employer, JobApplication, Opportunity, TermsAcceptance, User};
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

/// Full URLs on each product's test host; relative URLs go to the App (`APP_URL` in src/testing.rs)...
pub fn website(path: &str) -> String {
    format!("http://careerdocket.test{path}")
}

pub fn accounts(path: &str) -> String {
    format!("http://accounts.careerdocket.test{path}")
}

pub fn app(path: &str) -> String {
    format!("http://app.careerdocket.test{path}")
}

pub fn admin(path: &str) -> String {
    format!("http://admin.careerdocket.test{path}")
}

/// The session a completed hand-off to Administration leaves behind.
pub fn admin_session() -> serde_json::Value {
    serde_json::json!({ "auth.authorized_at": laravel::now().timestamp().as_second() })
}

/// Records that `user` accepted the current Terms, as registration does. Factory users haven't, like accounts that
/// existed before the Terms did, so tests that enter the App through Accounts need this.
pub async fn accept_terms(user: &User) -> laravel::Result<()> {
    TermsAcceptance::record(user, AcceptanceContext::Registration).await?;

    Ok(())
}

/// Percent-encodes a URL for a query string, such as `/authorize?return=`.
pub fn urlencode(value: &str) -> String {
    value
        .bytes()
        .map(|b| {
            if b.is_ascii_alphanumeric() || b"-._~".contains(&b) {
                (b as char).to_string()
            } else {
                format!("%{b:02X}")
            }
        })
        .collect()
}

/// The `Location` a redirect points to.
pub fn location(response: &laravel::testing::TestResponse) -> String {
    response.header("location").expect("a redirect").to_owned()
}
