//! Every user-owned record must be invisible to other accounts, including through IDs in forms.
mod support;

use app::models::{
    ActivityKind, ApplicationActivity, AssistanceProvider, BarrierCategory, Campaign, EmployerContact,
    EmploymentBarrier, Interview, JobApplication, Referral, Reminder, TermsAcceptance, User,
};
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn other_users_records_are_not_found(app: Application) -> laravel::Result<()> {
    let owner = User::factory().accepted_terms().create().await?;
    let intruder = User::factory().accepted_terms().create().await?;
    let (employer, opportunity, application) = support::application(&owner, laravel::time::today()).await?;
    let campaign = Campaign::factory().for_(Campaign::user, &owner).create().await?;
    let provider = AssistanceProvider::factory()
        .for_(AssistanceProvider::user, &owner)
        .create()
        .await?;
    let contact = create!(EmployerContact {
        user_id: owner.id,
        employer: &employer,
        name: "Sam Lee"
    })
    .await?;
    let activity = create!(ApplicationActivity {
        user_id: owner.id,
        application: &application,
        kind: ActivityKind::HumanResponse,
        occurred_at: laravel::now(),
    })
    .await?;
    let interview = create!(Interview {
        user_id: owner.id,
        application: &application,
        scheduled_at: laravel::now()
    })
    .await?;
    let referral = create!(Referral {
        user_id: owner.id,
        opportunity: &opportunity,
        referred_on: laravel::time::today()
    })
    .await?;
    let category = BarrierCategory::first_where(BarrierCategory::user_id.is_null())
        .await?
        .expect("default categories");
    let barrier = create!(EmploymentBarrier {
        user_id: owner.id,
        barrier_category: &category,
        opportunity_id: opportunity.id,
        description: "Requires a personal vehicle",
        identified_on: laravel::time::today(),
    })
    .await?;
    let reminder = create!(Reminder {
        user_id: owner.id,
        title: "Follow up",
        due_at: laravel::now()
    })
    .await?;

    let pages = [
        format!("/campaigns/{}", campaign.id),
        format!("/campaigns/{}/edit", campaign.id),
        format!("/employers/{}", employer.id),
        format!("/employers/{}/edit", employer.id),
        format!("/opportunities/{}", opportunity.id),
        format!("/opportunities/{}/edit", opportunity.id),
        format!("/applications/{}", application.id),
        format!("/applications/{}/edit", application.id),
        format!("/interviews/{}/edit", interview.id),
        format!("/interviews/{}/calendar", interview.id),
        format!("/assistance-providers/{}", provider.id),
        format!("/referrals/{}/edit", referral.id),
        format!("/barriers/{}/edit", barrier.id),
    ];
    for page in &pages {
        let response = app.get(page).acting_as(&intruder).await;
        assert_eq!(response.status(), 404, "GET {page} should be hidden from other users");
    }

    let deletions = [
        format!("/campaigns/{}", campaign.id),
        format!("/employers/{}", employer.id),
        format!("/contacts/{}", contact.id),
        format!("/opportunities/{}", opportunity.id),
        format!("/applications/{}", application.id),
        format!("/activities/{}", activity.id),
        format!("/interviews/{}", interview.id),
        format!("/assistance-providers/{}", provider.id),
        format!("/referrals/{}", referral.id),
        format!("/barriers/{}", barrier.id),
        format!("/reminders/{}", reminder.id),
    ];
    for url in &deletions {
        let response = app.delete(url).acting_as(&intruder).await;
        assert_eq!(response.status(), 404, "DELETE {url} should be refused");
    }

    let response = app
        .post(format!("/applications/{}/status", application.id))
        .acting_as(&intruder)
        .form([("status", "rejected")])
        .await;
    assert_eq!(response.status(), 404);

    let response = app
        .post(format!("/reminders/{}/completion", reminder.id))
        .acting_as(&intruder)
        .await;
    assert_eq!(response.status(), 404);

    app.assert_model_exists(&application).await;
    app.assert_model_exists(&employer).await;
    app.assert_model_exists(&activity).await;

    Ok(())
}

#[laravel::test]
async fn forms_reject_other_users_ids(app: Application) -> laravel::Result<()> {
    let owner = User::factory().accepted_terms().create().await?;
    let intruder = User::factory().accepted_terms().create().await?;
    let (employer, opportunity, application) = support::application(&owner, laravel::time::today()).await?;
    let employer_id = employer.id.to_string();
    let opportunity_id = opportunity.id.to_string();
    let application_id = application.id.to_string();

    app.post("/opportunities")
        .acting_as(&intruder)
        .from("/opportunities/create")
        .form(
            [
                ("employer_id", employer_id.as_str()),
                ("title", "Analyst"),
                ("discovery_channel", "independent"),
                ("discovered_on", "2026-11-01"),
                ("employment_type", "full_time"),
                ("workplace_arrangement", "remote"),
                ("pursuit_status", "considering"),
            ]
            .into_iter()
            .chain(support::REQUIREMENTS.iter().map(|field| (*field, "unknown")))
            .collect::<Vec<_>>(),
        )
        .await
        .assert_redirect_back_with_errors(&["employer_id"]);

    app.post("/applications")
        .acting_as(&intruder)
        .from("/applications/create")
        .form([
            ("opportunity_id", opportunity_id.as_str()),
            ("status", "applied"),
            ("submitted_on", "2026-11-01"),
            ("method", "email"),
        ])
        .await
        .assert_redirect_back_with_errors(&["opportunity_id"]);

    app.post("/reminders")
        .acting_as(&intruder)
        .from("/reminders")
        .form([
            ("kind", "custom"),
            ("title", "Snoop"),
            ("due_at", "2026-12-01T09:00"),
            ("job_application_id", application_id.as_str()),
        ])
        .await
        .assert_redirect_back_with_errors(&["job_application_id"]);

    app.post("/referrals")
        .acting_as(&intruder)
        .from("/referrals/create")
        .form([
            ("opportunity_id", opportunity_id.as_str()),
            ("referred_on", "2026-11-01"),
            ("source", "agency"),
            ("suitability", "suitable"),
        ])
        .await
        .assert_redirect_back_with_errors(&["opportunity_id"]);

    assert_eq!(
        JobApplication::query()
            .filter(JobApplication::user_id.eq(intruder.id))
            .count()
            .await?,
        0
    );

    Ok(())
}

#[laravel::test]
async fn lists_and_exports_contain_only_the_users_records(app: Application) -> laravel::Result<()> {
    let owner = User::factory().accepted_terms().create().await?;
    let other = User::factory().accepted_terms().create().await?;
    let (employer, _, _) = support::application(&owner, laravel::time::today()).await?;
    let (other_employer, _, _) = support::application(&other, laravel::time::today()).await?;

    app.get("/applications")
        .acting_as(&owner)
        .await
        .assert_inertia()
        .component("app/applications/Index")
        .has_count("applications.data", 1);

    let csv = app.get("/applications/export?format=csv").acting_as(&owner).await;
    csv.assert_ok();
    let body = csv.text();
    assert!(body.contains(&employer.name));
    assert!(!body.contains(&other_employer.name));

    let json = app.get(support::accounts("/settings/export")).acting_as(&owner).await;
    json.assert_ok();
    let body = json.text();
    assert!(body.contains(&employer.name));
    assert!(!body.contains(&other_employer.name));
    assert!(!body.contains("password"));

    Ok(())
}

#[laravel::test]
async fn deleting_an_account_deletes_its_records(app: Application) -> laravel::Result<()> {
    let user = User::factory().accepted_terms().create().await?;
    let (employer, opportunity, application) = support::application(&user, laravel::time::today()).await?;

    app.delete(support::accounts("/settings/account"))
        .acting_as(&user)
        .form([
            ("password", "password"),
            ("confirmation", "DELETE"),
            ("account", user.id.to_string().as_str()),
        ])
        .await
        .assert_redirect_to(support::website("/"));

    app.assert_model_missing(&user).await;
    app.assert_model_missing(&employer).await;
    app.assert_model_missing(&opportunity).await;
    app.assert_model_missing(&application).await;

    Ok(())
}

#[laravel::test]
async fn deleting_an_account_requires_the_password(app: Application) -> laravel::Result<()> {
    let user = User::factory().accepted_terms().create().await?;

    app.delete(support::accounts("/settings/account"))
        .acting_as(&user)
        .from(&support::accounts("/settings/account"))
        .form([
            ("password", "wrong"),
            ("confirmation", "DELETE"),
            ("account", user.id.to_string().as_str()),
        ])
        .await
        .assert_redirect_back_with_errors(&["password"]);

    app.assert_model_exists(&user).await;

    Ok(())
}

#[laravel::test]
async fn the_deletion_page_names_the_signed_in_account(app: Application) -> laravel::Result<()> {
    let user = User::factory().accepted_terms().create().await?;

    app.get(support::accounts("/settings/account"))
        .acting_as(&user)
        .await
        .assert_inertia()
        .equals("account.id", user.id.to_string().as_str())
        .equals("account.email", user.email.as_str());

    Ok(())
}

#[laravel::test]
async fn a_stale_deletion_form_cannot_delete_another_account(app: Application) -> laravel::Result<()> {
    let opened_for = User::factory().accepted_terms().create().await?;
    let signed_in = User::factory().accepted_terms().create().await?;

    // Both accounts use the factory's password, so only the account field stops the deletion.
    for account in [opened_for.id.to_string(), String::new()] {
        app.delete(support::accounts("/settings/account"))
            .acting_as(&signed_in)
            .from(&support::accounts("/settings/account"))
            .form([
                ("password", "password"),
                ("confirmation", "DELETE"),
                ("account", account.as_str()),
            ])
            .await
            .assert_redirect_back_with_errors(&["account"]);
    }

    app.assert_model_exists(&signed_in).await;
    app.assert_model_exists(&opened_for).await;

    Ok(())
}

#[laravel::test]
async fn terms_acceptances_belong_to_one_account(app: Application) -> laravel::Result<()> {
    let owner = User::factory().accepted_terms().create().await?;
    let other = User::factory().create().await?;

    app.get(support::accounts("/settings/account"))
        .acting_as(&other)
        .await
        .assert_inertia()
        .equals("termsAcceptance", serde_json::Value::Null);
    let export = app.get(support::accounts("/settings/export")).acting_as(&other).await;
    let body: serde_json::Value = serde_json::from_str(&export.text())?;
    assert_eq!(body["terms_acceptances"], serde_json::json!([]));
    assert!(!TermsAcceptance::is_current(&other).await?);

    app.post(support::accounts("/terms-acceptances"))
        .acting_as(&other)
        .form([
            ("terms", "1"),
            ("terms_version", app::legal::TERMS.version),
            ("privacy_policy_version", app::legal::PRIVACY.version),
            ("user_id", &owner.id.to_string()),
            ("account", &other.id.to_string()),
        ])
        .await
        .assert_redirect_to(support::accounts("/authorize"));

    let count = |user: &User| {
        TermsAcceptance::query()
            .filter(TermsAcceptance::user_id.eq(user.id))
            .count()
    };
    assert_eq!(count(&owner).await?, 1);
    assert_eq!(count(&other).await?, 1);

    Ok(())
}
