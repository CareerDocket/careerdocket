use app::models::{AcceptanceContext, TermsAcceptance, User};
use app::seeders;
use laravel::testing::prelude::*;

#[laravel::test]
async fn the_demo_seeder_creates_a_separate_fictional_account(app: Application) -> laravel::Result<()> {
    app.seed(seeders::database).await;

    let demo = User::first_where(User::email.eq(seeders::DEMO_EMAIL))
        .await?
        .expect("the demo account exists");
    assert!(demo.name.contains("fictional"));
    // Nobody has agreed to anything on the demo account's behalf; a tester accepts the Terms like anyone else.
    assert!(!TermsAcceptance::is_current(&demo).await?);
    TermsAcceptance::record(&demo, AcceptanceContext::Review).await?;

    app.get("/dashboard")
        .acting_as(&demo)
        .await
        .assert_inertia()
        .equals("hasRecords", true)
        .equals("snapshot.total_submitted", 5);

    Ok(())
}
