pub mod activities;

use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::time::civil::Date;

use crate::analytics::{self, Period};
use crate::models::{
    AssistanceActivity, AssistanceProvider, AssistanceProviderPolicy, Opportunity, ProviderKind, Referral, User,
};

#[laravel::input(fills = AssistanceProvider)]
#[validate(authenticated)]
pub struct ProviderForm {
    #[validate(required, max_length(255))]
    organization_name: String,
    #[validate(max_length(255))]
    program_name: Option<String>,
    kind: ProviderKind,
    #[validate(max_length(255))]
    representative_name: Option<String>,
    #[validate(email, max_length(255))]
    email: Option<String>,
    #[validate(max_length(64))]
    phone: Option<String>,
    started_on: Option<Date>,
    #[validate(after_or_equal(started_on))]
    ended_on: Option<Date>,
    #[validate(max_length(10000))]
    notes: Option<String>,
}

pub async fn index(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    let providers = AssistanceProvider::query()
        .filter(AssistanceProvider::user_id.eq(user.id))
        .with_count(AssistanceProvider::activities)
        .order_by(AssistanceProvider::organization_name)
        .order_by(AssistanceProvider::id)
        .get()
        .await?;

    let from = Date::new(2000, 1, 1)?;
    let summary = analytics::summary(&user, &Period::new(from, laravel::time::today(), "UTC"), None).await?;

    Ok(inertia::render(
        "app/assistance/Index",
        props! { providers, effectiveness => summary.providers },
    ))
}

pub async fn create() -> Page {
    inertia::render("app/assistance/Form", props! { provider => None::<AssistanceProvider> })
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    Valid(form): Valid<ProviderForm>,
) -> laravel::Result<Redirect> {
    let provider = create!(AssistanceProvider { user: &user, ..form }).await?;

    inertia::flash("toast", "Provider added.")?;

    Ok(redirect!(show, &provider))
}

pub async fn show(Authenticated(user): Authenticated<User>, provider: AssistanceProvider) -> laravel::Result<Page> {
    user.authorize(AssistanceProviderPolicy::manage, &provider).await?;

    let activities = AssistanceActivity::query()
        .filter(AssistanceActivity::assistance_provider_id.eq(provider.id))
        .order_by(AssistanceActivity::occurred_on.desc())
        .order_by(AssistanceActivity::id.desc())
        .get()
        .await?;
    let referrals = Referral::query()
        .filter(Referral::assistance_provider_id.eq(provider.id) & Referral::user_id.eq(user.id))
        .with(Referral::opportunity.with((Opportunity::employer, Opportunity::applications)))
        .order_by(Referral::referred_on.desc())
        .get()
        .await?;

    Ok(inertia::render(
        "app/assistance/Show",
        props! { provider, activities, referrals },
    ))
}

pub async fn edit(Authenticated(user): Authenticated<User>, provider: AssistanceProvider) -> laravel::Result<Page> {
    user.authorize(AssistanceProviderPolicy::manage, &provider).await?;

    Ok(inertia::render(
        "app/assistance/Form",
        props! { provider => Some(provider) },
    ))
}

pub async fn update(
    Authenticated(user): Authenticated<User>,
    mut provider: AssistanceProvider,
    Valid(form): Valid<ProviderForm>,
) -> laravel::Result<Redirect> {
    user.authorize(AssistanceProviderPolicy::manage, &provider).await?;

    update!(provider { ..form }).await?;

    inertia::flash("toast", "Provider saved.")?;

    Ok(redirect!(show, &provider))
}

/// Referrals keep their opportunity but lose the provider link...
pub async fn destroy(
    Authenticated(user): Authenticated<User>,
    provider: AssistanceProvider,
) -> laravel::Result<Redirect> {
    user.authorize(AssistanceProviderPolicy::manage, &provider).await?;

    provider.delete().await?;

    inertia::flash("toast", "Provider deleted.")?;

    Ok(redirect!(index))
}
