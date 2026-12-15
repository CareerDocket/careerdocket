mod support;

use app::exports::neutralize_formula;
use app::models::{Employer, User};
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn users_can_generate_a_monthly_report(app: Application) -> laravel::Result<()> {
    let user = User::factory().accepted_terms().create().await?;
    support::application(&user, support::date("2026-11-05")).await?;

    app.get("/reports/view?kind=monthly_summary&from=2026-11-01&to=2026-11-30")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_inertia()
        .component("app/reports/Show")
        .equals("report.title", "Monthly Job Search Summary")
        .equals("report.summary.applications_submitted", 1)
        .has_count("report.applications", 1)
        .equals("report.period.from", "2026-11-01");

    Ok(())
}

#[laravel::test]
async fn reports_can_exclude_employers(app: Application) -> laravel::Result<()> {
    let user = User::factory().accepted_terms().create().await?;
    let (employer, _, _) = support::application(&user, support::date("2026-11-05")).await?;
    support::application(&user, support::date("2026-11-06")).await?;

    app.get(format!(
        "/reports/view?from=2026-11-01&to=2026-11-30&exclude_employers[]={}",
        employer.id
    ))
    .acting_as(&user)
    .await
    .assert_inertia()
    .equals("report.summary.applications_submitted", 1)
    .equals("report.excluded_employers", 1);

    Ok(())
}

#[laravel::test]
async fn reports_leave_out_notes_unless_asked(app: Application) -> laravel::Result<()> {
    let user = User::factory().accepted_terms().create().await?;
    let (_, _, mut application) = support::application(&user, support::date("2026-11-05")).await?;
    laravel::model::update!(application { notes: "Private note" }).await?;

    app.get("/reports/view?kind=application_history&from=2026-11-01&to=2026-11-30")
        .acting_as(&user)
        .await
        .assert_inertia()
        .equals("report.applications.0.notes", serde_json::Value::Null);

    app.get("/reports/view?kind=application_history&from=2026-11-01&to=2026-11-30&include_notes=1")
        .acting_as(&user)
        .await
        .assert_inertia()
        .equals("report.applications.0.notes", "Private note");

    Ok(())
}

#[laravel::test]
async fn guests_cannot_view_reports_or_exports(app: Application) {
    for url in ["/reports/view", "/applications/export"] {
        let location = app.get(url).await.header("location").unwrap_or_default().to_owned();
        assert!(
            location.starts_with(&support::accounts("/authorize?return=")),
            "{url} -> {location}"
        );
    }
    app.get(support::accounts("/settings/export"))
        .await
        .assert_redirect_to(support::accounts("/login"));
}

#[laravel::test]
async fn csv_exports_neutralize_spreadsheet_formulas(app: Application) -> laravel::Result<()> {
    let user = User::factory().accepted_terms().create().await?;
    let employer = create!(Employer {
        user: &user,
        name: "=HYPERLINK(\"http://evil.example\")",
        normalized_name: "hyperlink",
    })
    .await?;
    let opportunity = app::models::Opportunity::factory()
        .for_(app::models::Opportunity::user, &user)
        .for_(app::models::Opportunity::employer, &employer)
        .create()
        .await?;
    create!(app::models::JobApplication {
        user: &user,
        opportunity: &opportunity,
        employer: &employer,
        submitted_on: support::date("2026-11-05"),
    })
    .await?;

    let response = app.get("/applications/export?format=csv").acting_as(&user).await;
    response.assert_ok();
    let body = response.text();

    assert!(body.contains("'=HYPERLINK"));
    assert!(!body.contains(",=HYPERLINK"));

    Ok(())
}

#[laravel::test]
async fn xlsx_exports_download(app: Application) -> laravel::Result<()> {
    let user = User::factory().accepted_terms().create().await?;
    support::application(&user, support::date("2026-11-05")).await?;

    let response = app.get("/applications/export?format=xlsx").acting_as(&user).await;
    response
        .assert_ok()
        .assert_download(&format!("careerdocket-applications-{}.xlsx", laravel::time::today()));
    assert!(response.text().starts_with("PK"), "an XLSX file is a ZIP archive");

    Ok(())
}

#[test]
fn formula_prefixes_are_neutralized() {
    assert_eq!(neutralize_formula("=1+1"), "'=1+1");
    assert_eq!(neutralize_formula("+SUM(A1)"), "'+SUM(A1)");
    assert_eq!(neutralize_formula("-2"), "'-2");
    assert_eq!(neutralize_formula("@cmd"), "'@cmd");
    assert_eq!(neutralize_formula("Acme"), "Acme");
}

#[laravel::test]
async fn the_dashboard_shows_real_records_only(app: Application) -> laravel::Result<()> {
    let user = User::factory().accepted_terms().create().await?;

    app.get("/dashboard")
        .acting_as(&user)
        .await
        .assert_inertia()
        .component("app/Dashboard")
        .equals("hasRecords", false);

    support::application(&user, laravel::time::today()).await?;

    app.get("/dashboard")
        .acting_as(&user)
        .await
        .assert_inertia()
        .equals("hasRecords", true)
        .equals("snapshot.total_submitted", 1)
        .equals("summary.applications_submitted", 1);

    Ok(())
}
