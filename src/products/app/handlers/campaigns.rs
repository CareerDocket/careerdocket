use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::time::civil::Date;

use crate::analytics::{self, Period};
use crate::models::{Campaign, CampaignPolicy, CampaignStatus, User};

#[laravel::input(fills = Campaign)]
#[validate(authenticated)]
pub struct CampaignForm {
    #[validate(required, max_length(255))]
    name: String,
    #[validate(max_length(5000))]
    description: Option<String>,
    starts_on: Date,
    #[validate(after_or_equal(starts_on))]
    ends_on: Option<Date>,
    status: CampaignStatus,
    #[validate(max_length(5000))]
    goals: Option<String>,
    #[validate(min_value(0), max_value(10000))]
    target_application_count: Option<i32>,
    #[validate(min_value(0), max_value(10000))]
    target_interview_count: Option<i32>,
    #[validate(max_length(10000))]
    notes: Option<String>,
}

pub async fn index(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    let campaigns = Campaign::query()
        .filter(Campaign::user_id.eq(user.id))
        .order_by(Campaign::starts_on.desc())
        .order_by(Campaign::id.desc())
        .get()
        .await?;

    let counts = analytics::campaign_application_counts(&user).await?;

    Ok(inertia::render("app/campaigns/Index", props! { campaigns, counts }))
}

pub async fn create() -> Page {
    inertia::render(
        "app/campaigns/Form",
        props! { campaign => None::<Campaign>, today => laravel::time::today() },
    )
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    Valid(form): Valid<CampaignForm>,
) -> laravel::Result<Redirect> {
    let campaign = create!(Campaign { user: &user, ..form }).await?;

    inertia::flash("toast", "Campaign created.")?;

    Ok(redirect!(show, &campaign))
}

pub async fn show(Authenticated(user): Authenticated<User>, campaign: Campaign) -> laravel::Result<Page> {
    user.authorize(CampaignPolicy::manage, &campaign).await?;

    let period = Period::for_campaign(&campaign);
    let summary = analytics::summary(&user, &period, Some(campaign.id)).await?;

    Ok(inertia::render("app/campaigns/Show", props! { campaign, summary }))
}

pub async fn edit(Authenticated(user): Authenticated<User>, campaign: Campaign) -> laravel::Result<Page> {
    user.authorize(CampaignPolicy::manage, &campaign).await?;

    Ok(inertia::render(
        "app/campaigns/Form",
        props! { campaign => Some(campaign), today => laravel::time::today() },
    ))
}

pub async fn update(
    Authenticated(user): Authenticated<User>,
    mut campaign: Campaign,
    Valid(form): Valid<CampaignForm>,
) -> laravel::Result<Redirect> {
    user.authorize(CampaignPolicy::manage, &campaign).await?;

    update!(campaign { ..form }).await?;

    inertia::flash("toast", "Campaign saved.")?;

    Ok(redirect!(show, &campaign))
}

/// Applications and opportunities stay, unassigned, when their campaign is deleted...
pub async fn destroy(Authenticated(user): Authenticated<User>, campaign: Campaign) -> laravel::Result<Redirect> {
    user.authorize(CampaignPolicy::manage, &campaign).await?;

    campaign.delete().await?;

    inertia::flash("toast", "Campaign deleted.")?;

    Ok(redirect!(index))
}
