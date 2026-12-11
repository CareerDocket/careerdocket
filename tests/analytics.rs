mod support;

use app::analytics::{self, Period};
use app::models::{
    ActivityKind, ApplicationActivity, ApplicationStatus, ApplicationStatusChange, AssistanceProvider, Interview,
    InterviewStatus, JobApplication, Referral, ResponseType, User,
};
use laravel::model::create;
use laravel::testing::prelude::*;
use laravel::time::Timestamp;

use support::date;

fn at(text: &str) -> Timestamp {
    text.parse().expect("a valid timestamp")
}

fn november() -> Period {
    Period::new(date("2026-11-01"), date("2026-11-30"), "UTC")
}

async fn respond(
    application: &JobApplication,
    kind: ActivityKind,
    response: ResponseType,
    when: &str,
) -> laravel::Result<()> {
    create!(ApplicationActivity {
        user_id: application.user_id,
        application,
        kind,
        response_type: response,
        occurred_at: at(when),
    })
    .await?;

    Ok(())
}

#[laravel::test]
async fn zero_applications_give_no_rates(_app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    let summary = analytics::summary(&user, &november(), None).await?;

    assert_eq!(summary.applications_submitted, 0);
    assert_eq!(summary.human_response_rate.percent, None);
    assert_eq!(summary.time_to_first_human_response.median_days, None);

    Ok(())
}

#[laravel::test]
async fn several_responses_count_one_responding_application(_app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let (_, _, first) = support::application(&user, date("2026-11-02")).await?;
    let (_, _, _second) = support::application(&user, date("2026-11-03")).await?;

    respond(
        &first,
        ActivityKind::HumanResponse,
        ResponseType::Human,
        "2026-11-04T10:00:00Z",
    )
    .await?;
    respond(
        &first,
        ActivityKind::EmailReceived,
        ResponseType::Human,
        "2026-11-06T10:00:00Z",
    )
    .await?;
    respond(
        &first,
        ActivityKind::InterviewInvitation,
        ResponseType::Human,
        "2026-11-07T10:00:00Z",
    )
    .await?;

    let summary = analytics::summary(&user, &november(), None).await?;

    assert_eq!(summary.applications_submitted, 2);
    assert_eq!(summary.human_responses, 1);
    assert_eq!(summary.human_response_rate.numerator, 1);
    assert_eq!(summary.human_response_rate.denominator, 2);
    assert_eq!(summary.human_response_rate.percent, Some(50.0));
    assert_eq!(summary.time_to_first_human_response.median_days, Some(2.4));

    Ok(())
}

#[laravel::test]
async fn automated_acknowledgments_are_not_human_responses(_app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let (_, _, application) = support::application(&user, date("2026-11-02")).await?;
    respond(
        &application,
        ActivityKind::AutomatedAcknowledgment,
        ResponseType::Automated,
        "2026-11-02T00:05:00Z",
    )
    .await?;

    let summary = analytics::summary(&user, &november(), None).await?;

    assert_eq!(summary.acknowledged, 1);
    assert_eq!(summary.automated_only, 1);
    assert_eq!(summary.human_responses, 0);
    assert_eq!(summary.acknowledgment_rate.percent, Some(100.0));

    Ok(())
}

#[laravel::test]
async fn unclassified_communication_is_not_counted_as_a_response(_app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let (_, _, application) = support::application(&user, date("2026-11-02")).await?;
    respond(
        &application,
        ActivityKind::EmailReceived,
        ResponseType::Unclassified,
        "2026-11-03T09:00:00Z",
    )
    .await?;

    let summary = analytics::summary(&user, &november(), None).await?;

    assert_eq!(summary.acknowledged, 0);
    assert_eq!(summary.human_responses, 0);

    Ok(())
}

#[laravel::test]
async fn unsent_applications_are_excluded(_app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let (_, _, mut application) = support::application(&user, date("2026-11-02")).await?;
    laravel::model::update!(application {
        status: ApplicationStatus::PreparingApplication
    })
    .await?;

    let summary = analytics::summary(&user, &november(), None).await?;

    assert_eq!(summary.applications_submitted, 0);

    Ok(())
}

#[laravel::test]
async fn reports_ignore_events_after_the_cutoff(_app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let (_, _, application) = support::application(&user, date("2026-11-20")).await?;
    respond(
        &application,
        ActivityKind::HumanResponse,
        ResponseType::Human,
        "2026-12-02T09:00:00Z",
    )
    .await?;
    create!(ApplicationStatusChange {
        user_id: user.id,
        application: &application,
        from_status: Some(ApplicationStatus::Applied),
        to_status: ApplicationStatus::Rejected,
        effective_at: at("2026-12-03T09:00:00Z"),
    })
    .await?;

    let summary = analytics::summary(&user, &november(), None).await?;

    assert_eq!(
        summary.human_responses, 0,
        "the December response isn't in a November report"
    );
    assert_eq!(summary.rejections, 0);
    assert_eq!(summary.status_distribution[0].key, "applied");

    Ok(())
}

#[laravel::test]
async fn silence_is_split_by_the_response_threshold(_app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    support::application(&user, date("2026-11-01")).await?;
    support::application(&user, date("2026-11-25")).await?;
    let (_, _, mut closed) = support::application(&user, date("2026-11-03")).await?;
    laravel::model::update!(closed {
        status: ApplicationStatus::PositionClosed
    })
    .await?;

    let summary = analytics::summary(&user, &november(), None).await?;

    assert_eq!(summary.threshold_days, 14);
    assert_eq!(summary.over_threshold_without_human_response, 1);
    assert_eq!(summary.awaiting_within_threshold, 1);
    assert_eq!(summary.closed_without_meaningful_response, 1);
    assert_eq!(summary.rejections, 0, "silence is never counted as rejection");
    assert_eq!(summary.no_human_response_after.get(&14), Some(&2));
    assert_eq!(summary.no_human_response_after.get(&30), Some(&0));

    Ok(())
}

#[laravel::test]
async fn the_response_threshold_is_configurable(_app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    support::application(&user, date("2026-11-20")).await?;
    let mut preferences = app::models::UserPreference::for_user(&user).await?;
    laravel::model::update!(preferences {
        response_threshold_days: 7
    })
    .await?;

    let summary = analytics::summary(&user, &november(), None).await?;

    assert_eq!(summary.over_threshold_without_human_response, 1);

    Ok(())
}

#[laravel::test]
async fn multiple_interviews_count_one_interviewed_application(_app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let (_, _, application) = support::application(&user, date("2026-11-02")).await?;
    for day in ["2026-11-10T15:00:00Z", "2026-11-17T15:00:00Z"] {
        create!(Interview {
            user_id: user.id,
            application: &application,
            scheduled_at: at(day),
            status: InterviewStatus::Completed,
        })
        .await?;
    }

    let summary = analytics::summary(&user, &november(), None).await?;

    assert_eq!(summary.interviews_invited, 1);
    assert_eq!(summary.interviews_completed, 1);
    assert_eq!(summary.interview_rate.percent, Some(100.0));

    Ok(())
}

#[laravel::test]
async fn multiple_referrals_do_not_inflate_applications(_app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let provider = AssistanceProvider::factory()
        .for_(AssistanceProvider::user, &user)
        .create()
        .await?;
    let (_, opportunity, _) = support::application(&user, date("2026-11-05")).await?;
    for day in ["2026-11-02", "2026-11-03"] {
        create!(Referral {
            user_id: user.id,
            opportunity: &opportunity,
            assistance_provider_id: provider.id,
            referred_on: date(day),
        })
        .await?;
    }

    let summary = analytics::summary(&user, &november(), None).await?;

    assert_eq!(summary.applications_submitted, 1);
    assert_eq!(summary.referrals, 2);
    assert_eq!(summary.referred_opportunities, 1);
    assert_eq!(summary.referral_application_rate.percent, Some(100.0));
    assert_eq!(summary.providers[0].referred_opportunities, 1);
    assert_eq!(summary.providers[0].applications, 1);

    Ok(())
}

#[laravel::test]
async fn backdated_records_appear_in_historical_reports(_app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    support::application(&user, date("2026-11-10")).await?;

    let summary = analytics::summary(&user, &november(), None).await?;

    assert_eq!(
        summary.applications_submitted, 1,
        "an application entered today for a November date counts in November"
    );

    Ok(())
}

#[laravel::test]
async fn analytics_never_include_other_users_records(_app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let other = User::factory().create().await?;
    let (_, _, theirs) = support::application(&other, date("2026-11-02")).await?;
    respond(
        &theirs,
        ActivityKind::HumanResponse,
        ResponseType::Human,
        "2026-11-03T09:00:00Z",
    )
    .await?;

    let summary = analytics::summary(&user, &november(), None).await?;

    assert_eq!(summary.applications_submitted, 0);
    assert_eq!(summary.human_responses, 0);

    Ok(())
}

#[laravel::test]
async fn the_cutoff_follows_the_users_timezone(_app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let (_, _, application) = support::application(&user, date("2026-11-28")).await?;
    // 11:30 PM on November 30 in Chicago is already December 1 in UTC...
    respond(
        &application,
        ActivityKind::HumanResponse,
        ResponseType::Human,
        "2026-12-01T05:30:00Z",
    )
    .await?;

    let chicago = Period::new(date("2026-11-01"), date("2026-11-30"), "America/Chicago");
    let utc = november();
    let data = analytics::load(&user, None).await?;

    assert_eq!(analytics::compute(&data, &chicago, 14).human_responses, 1);
    assert_eq!(analytics::compute(&data, &utc, 14).human_responses, 0);

    Ok(())
}
