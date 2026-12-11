use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::str::Uuid;
use laravel::time::civil::Date;
use laravel::validation::{Rule, Rules, ValidatesRequest};

use crate::http::ownership;
use crate::models::{
    AssistanceProvider, JobApplication, Opportunity, Referral, ReferralPolicy, ReferralSource, Suitability, User,
};
use crate::support::choices;

#[laravel::input(fills = Referral)]
pub struct ReferralForm {
    #[validate(required)]
    opportunity_id: Uuid,
    assistance_provider_id: Option<Uuid>,
    source: ReferralSource,
    #[validate(max_length(255))]
    referring_representative: Option<String>,
    #[validate(today_or_before)]
    referred_on: Date,
    suitability: Suitability,
    #[validate(max_length(5000))]
    not_applied_reason: Option<String>,
    #[validate(max_length(10000))]
    notes: Option<String>,
}

impl ValidatesRequest for ReferralForm {
    async fn authorize(request: &Request) -> laravel::Result<bool> {
        request.authenticated().await
    }

    async fn rules(&self, request: &Request, rules: Rules) -> laravel::Result<Rules> {
        let user_id = ownership::user_id(request).await?;

        Ok(rules
            .field(
                "opportunity_id",
                [Rule::exists(Opportunity::id).filter(Opportunity::user_id.eq(user_id))],
            )
            .field(
                "assistance_provider_id",
                [Rule::exists(AssistanceProvider::id).filter(AssistanceProvider::user_id.eq(user_id))],
            ))
    }
}

#[laravel::query]
pub struct NewReferral {
    opportunity_id: Option<Uuid>,
    provider_id: Option<Uuid>,
}

pub async fn index(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    let referrals = Referral::query()
        .filter(Referral::user_id.eq(user.id))
        .with((
            Referral::opportunity.with((Opportunity::employer, Opportunity::applications)),
            Referral::assistance_provider,
        ))
        .order_by(Referral::referred_on.desc())
        .order_by(Referral::id.desc())
        .paginate(25)
        .await?;

    Ok(inertia::render("app/referrals/Index", props! { referrals }))
}

pub async fn create(
    Authenticated(user): Authenticated<User>,
    Query(defaults): Query<NewReferral>,
) -> laravel::Result<Page> {
    Ok(inertia::render(
        "app/referrals/Form",
        props! {
            referral => None::<Referral>,
            defaults => serde_json::json!({ "opportunity_id": defaults.opportunity_id, "assistance_provider_id": defaults.provider_id }),
            today => laravel::time::today(),
            opportunities => choices::opportunities(&user).await?,
            providers => choices::providers(&user).await?,
        },
    ))
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    Valid(form): Valid<ReferralForm>,
) -> laravel::Result<Redirect> {
    create!(Referral {
        user_id: user.id,
        ..form
    })
    .await?;

    inertia::flash("toast", "Referral recorded.")?;

    Ok(redirect!(index))
}

pub async fn edit(Authenticated(user): Authenticated<User>, referral: Referral) -> laravel::Result<Page> {
    user.authorize(ReferralPolicy::manage, &referral).await?;

    let applications = JobApplication::query()
        .filter(JobApplication::opportunity_id.eq(referral.opportunity_id) & JobApplication::user_id.eq(user.id))
        .get()
        .await?;

    Ok(inertia::render(
        "app/referrals/Form",
        props! {
            referral => Some(referral),
            applications,
            defaults => serde_json::json!({}),
            today => laravel::time::today(),
            opportunities => choices::opportunities(&user).await?,
            providers => choices::providers(&user).await?,
        },
    ))
}

pub async fn update(
    Authenticated(user): Authenticated<User>,
    mut referral: Referral,
    Valid(form): Valid<ReferralForm>,
) -> laravel::Result<Redirect> {
    user.authorize(ReferralPolicy::manage, &referral).await?;

    update!(referral { ..form }).await?;

    inertia::flash("toast", "Referral saved.")?;

    Ok(redirect!(index))
}

pub async fn destroy(Authenticated(user): Authenticated<User>, referral: Referral) -> laravel::Result<Redirect> {
    user.authorize(ReferralPolicy::manage, &referral).await?;

    referral.delete().await?;

    inertia::flash("toast", "Referral removed.")?;

    Ok(Redirect::back())
}
