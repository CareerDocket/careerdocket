mod support;

use app::models::{
    ActivityKind, ApplicationActivity, ApplicationStatus, ApplicationStatusChange, Employer, JobApplication,
    Opportunity, PursuitStatus, Reminder, ResponseType, User,
};
use laravel::testing::prelude::*;

async fn opportunity_for(user: &User) -> laravel::Result<Opportunity> {
    let employer = Employer::factory().for_(Employer::user, user).create().await?;

    Opportunity::factory()
        .for_(Opportunity::user, user)
        .for_(Opportunity::employer, &employer)
        .create()
        .await
}

#[laravel::test]
async fn users_can_record_an_application_quickly(app: Application) -> laravel::Result<()> {
    let user = User::factory().accepted_terms().create().await?;
    let opportunity = opportunity_for(&user).await?;
    let today = laravel::time::today().to_string();
    let opportunity_id = opportunity.id.to_string();

    app.post("/applications")
        .acting_as(&user)
        .form([
            ("opportunity_id", opportunity_id.as_str()),
            ("status", "applied"),
            ("submitted_on", today.as_str()),
            ("method", "company_website"),
            ("reminders_enabled", "1"),
        ])
        .await
        .assert_redirect();

    let application = JobApplication::first_where(JobApplication::opportunity_id.eq(opportunity.id))
        .await?
        .expect("the application was recorded");
    assert_eq!(application.user_id, user.id);
    assert_eq!(application.employer_id, opportunity.employer_id);

    let history = ApplicationStatusChange::query()
        .filter(ApplicationStatusChange::job_application_id.eq(application.id))
        .count()
        .await?;
    assert_eq!(history, 1);

    let submitted = ApplicationActivity::query()
        .filter(ApplicationActivity::job_application_id.eq(application.id))
        .filter(ApplicationActivity::kind.eq(ActivityKind::ApplicationSubmitted))
        .exists()
        .await?;
    assert!(submitted);

    let follow_up = Reminder::query()
        .filter(Reminder::job_application_id.eq(application.id) & Reminder::completed_at.is_null())
        .exists()
        .await?;
    assert!(follow_up, "a follow-up reminder was scheduled");

    let opportunity = Opportunity::find_or_fail(opportunity.id).await?;
    assert_eq!(opportunity.pursuit_status, PursuitStatus::Pursuing);

    Ok(())
}

#[laravel::test]
async fn a_submitted_application_needs_a_submission_date(app: Application) -> laravel::Result<()> {
    let user = User::factory().accepted_terms().create().await?;
    let opportunity = opportunity_for(&user).await?;
    let opportunity_id = opportunity.id.to_string();

    app.post("/applications")
        .acting_as(&user)
        .from("/applications/create")
        .form([
            ("opportunity_id", opportunity_id.as_str()),
            ("status", "applied"),
            ("method", "email"),
        ])
        .await
        .assert_redirect_back_with_errors(&["submitted_on"]);

    Ok(())
}

#[laravel::test]
async fn status_changes_update_the_application_and_its_history_together(app: Application) -> laravel::Result<()> {
    let user = User::factory().accepted_terms().create().await?;
    let (_, _, application) = support::application(&user, laravel::time::today()).await?;

    app.post(format!("/applications/{}/status", application.id))
        .acting_as(&user)
        .form([("status", "rejected"), ("explanation", "Email from the hiring team.")])
        .await
        .assert_redirect();

    let application = JobApplication::find_or_fail(application.id).await?;
    assert_eq!(application.status, ApplicationStatus::Rejected);
    assert!(application.closed_on.is_some());

    let change = ApplicationStatusChange::first_where(ApplicationStatusChange::job_application_id.eq(application.id))
        .await?
        .expect("history was recorded");
    assert_eq!(change.from_status, Some(ApplicationStatus::Applied));
    assert_eq!(change.to_status, ApplicationStatus::Rejected);
    assert_eq!(change.recorded_by_id, Some(user.id));

    Ok(())
}

#[laravel::test]
async fn closed_applications_can_be_reopened(app: Application) -> laravel::Result<()> {
    let user = User::factory().accepted_terms().create().await?;
    let (_, _, application) = support::application(&user, laravel::time::today()).await?;
    let url = format!("/applications/{}/status", application.id);

    app.post(&url)
        .acting_as(&user)
        .form([("status", "withdrawn")])
        .await
        .assert_redirect();
    app.post(&url)
        .acting_as(&user)
        .form([("status", "under_review")])
        .await
        .assert_redirect();

    let application = JobApplication::find_or_fail(application.id).await?;
    assert_eq!(application.status, ApplicationStatus::UnderReview);
    assert_eq!(application.closed_on, None);

    Ok(())
}

#[laravel::test]
async fn status_changes_cannot_be_dated_in_the_future(app: Application) -> laravel::Result<()> {
    let user = User::factory().accepted_terms().create().await?;
    let (_, _, application) = support::application(&user, laravel::time::today()).await?;

    app.post(format!("/applications/{}/status", application.id))
        .acting_as(&user)
        .from("/applications")
        .form([("status", "rejected"), ("effective_at", "2999-01-01T09:00")])
        .await
        .assert_redirect_back_with_errors(&["effective_at"]);

    Ok(())
}

#[laravel::test]
async fn activities_get_a_default_communication_type(app: Application) -> laravel::Result<()> {
    let user = User::factory().accepted_terms().create().await?;
    let (_, _, application) = support::application(&user, support::date("2026-11-02")).await?;

    app.post(format!("/applications/{}/activities", application.id))
        .acting_as(&user)
        .form([
            ("kind", "automated_acknowledgment"),
            ("occurred_at", "2026-11-02T10:15"),
        ])
        .await
        .assert_redirect();

    let activity =
        ApplicationActivity::first_where(ApplicationActivity::kind.eq(ActivityKind::AutomatedAcknowledgment))
            .await?
            .expect("the activity was recorded");
    assert_eq!(activity.response_type, ResponseType::Automated);

    Ok(())
}

#[laravel::test]
async fn uncertain_communication_can_stay_unclassified(app: Application) -> laravel::Result<()> {
    let user = User::factory().accepted_terms().create().await?;
    let (_, _, application) = support::application(&user, support::date("2026-11-02")).await?;

    app.post(format!("/applications/{}/activities", application.id))
        .acting_as(&user)
        .form([
            ("kind", "human_response"),
            ("response_type", "unclassified"),
            ("occurred_at", "2026-11-03T08:00"),
        ])
        .await
        .assert_redirect();

    let activity = ApplicationActivity::first_where(ApplicationActivity::job_application_id.eq(application.id))
        .await?
        .expect("the activity was recorded");
    assert_eq!(activity.response_type, ResponseType::Unclassified);

    Ok(())
}

#[laravel::test]
async fn a_human_response_completes_the_follow_up_reminder(app: Application) -> laravel::Result<()> {
    let user = User::factory().accepted_terms().create().await?;
    let opportunity = opportunity_for(&user).await?;
    let opportunity_id = opportunity.id.to_string();

    app.post("/applications")
        .acting_as(&user)
        .form([
            ("opportunity_id", opportunity_id.as_str()),
            ("status", "applied"),
            ("submitted_on", "2026-11-02"),
            ("method", "email"),
            ("reminders_enabled", "1"),
        ])
        .await
        .assert_redirect();
    let application = JobApplication::first_where(JobApplication::opportunity_id.eq(opportunity.id))
        .await?
        .unwrap();

    app.post(format!("/applications/{}/activities", application.id))
        .acting_as(&user)
        .form([("kind", "human_response"), ("occurred_at", "2026-11-05T14:00")])
        .await
        .assert_redirect();

    let open = Reminder::query()
        .filter(Reminder::job_application_id.eq(application.id) & Reminder::completed_at.is_null())
        .exists()
        .await?;
    assert!(!open, "the follow-up reminder was completed");

    Ok(())
}

#[laravel::test]
async fn activities_cannot_be_recorded_in_the_future(app: Application) -> laravel::Result<()> {
    let user = User::factory().accepted_terms().create().await?;
    let (_, _, application) = support::application(&user, laravel::time::today()).await?;

    app.post(format!("/applications/{}/activities", application.id))
        .acting_as(&user)
        .from("/applications")
        .form([("kind", "email_received"), ("occurred_at", "2999-01-01T09:00")])
        .await
        .assert_redirect_back_with_errors(&["occurred_at"]);

    Ok(())
}

#[laravel::test]
async fn the_application_page_shows_its_timeline(app: Application) -> laravel::Result<()> {
    let user = User::factory().accepted_terms().create().await?;
    let (_, _, application) = support::application(&user, laravel::time::today()).await?;

    app.get(format!("/applications/{}", application.id))
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_inertia()
        .component("app/applications/Show")
        .has("history")
        .has("activities")
        .equals("responsiveness.classification", "awaiting");

    Ok(())
}

#[laravel::test]
async fn opportunities_not_pursued_need_a_reason(app: Application) -> laravel::Result<()> {
    let user = User::factory().accepted_terms().create().await?;
    let employer = Employer::factory().for_(Employer::user, &user).create().await?;
    let employer_id = employer.id.to_string();

    app.post("/opportunities")
        .acting_as(&user)
        .from("/opportunities/create")
        .form(opportunity_form(&employer_id, "not_pursuing", ""))
        .await
        .assert_redirect_back_with_errors(&["not_pursuing_reason"]);

    app.post("/opportunities")
        .acting_as(&user)
        .form(opportunity_form(
            &employer_id,
            "not_pursuing",
            "Requires a personal vehicle for site visits.",
        ))
        .await
        .assert_redirect();

    let opportunity = Opportunity::first_where(Opportunity::user_id.eq(user.id))
        .await?
        .expect("saved");
    assert_eq!(opportunity.pursuit_status, PursuitStatus::NotPursuing);

    Ok(())
}

fn opportunity_form<'a>(employer_id: &'a str, pursuit: &'a str, reason: &'a str) -> Vec<(&'a str, &'a str)> {
    let mut fields = vec![
        ("employer_id", employer_id),
        ("title", "Field Technician"),
        ("discovery_channel", "agency_referral"),
        ("discovered_on", "2026-11-01"),
        ("employment_type", "full_time"),
        ("workplace_arrangement", "on_site"),
        ("pursuit_status", pursuit),
        ("not_pursuing_reason", reason),
        ("personal_vehicle_requirement", "required"),
    ];
    for field in [
        "education_requirement",
        "experience_requirement",
        "certification_requirement",
        "driving_duties_requirement",
        "drivers_license_requirement",
        "commute_transportation_requirement",
        "travel_requirement",
        "security_clearance_requirement",
        "work_authorization_requirement",
    ] {
        fields.push((field, "unknown"));
    }
    fields
}

#[laravel::test]
async fn duplicate_employers_are_detected_within_an_account(app: Application) -> laravel::Result<()> {
    let user = User::factory().accepted_terms().create().await?;
    let other = User::factory().accepted_terms().create().await?;

    app.post("/employers")
        .acting_as(&other)
        .form([("name", "Acme, Inc.")])
        .await
        .assert_redirect();
    app.post("/employers")
        .acting_as(&user)
        .form([("name", "Acme, Inc.")])
        .await
        .assert_redirect();
    app.post("/employers")
        .acting_as(&user)
        .from("/employers/create")
        .form([("name", "ACME inc")])
        .await
        .assert_redirect_back_with_errors(&["name"]);

    assert_eq!(
        Employer::query().filter(Employer::user_id.eq(user.id)).count().await?,
        1
    );

    Ok(())
}
