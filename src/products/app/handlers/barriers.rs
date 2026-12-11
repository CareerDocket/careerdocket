use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::str::Uuid;
use laravel::time::civil::Date;
use laravel::validation::{Rule, Rules, ValidatesRequest, invalid};

use crate::http::ownership;
use crate::models::{
    BarrierCategory, EmploymentBarrier, EmploymentBarrierPolicy, JobApplication, Opportunity, RequirementBasis, User,
};
use crate::support::choices;

#[laravel::input(fills = EmploymentBarrier)]
pub struct BarrierForm {
    #[validate(required)]
    barrier_category_id: Uuid,
    opportunity_id: Option<Uuid>,
    job_application_id: Option<Uuid>,
    #[validate(required, max_length(5000))]
    description: String,
    #[validate(today_or_before)]
    identified_on: Date,
    #[validate(max_length(255))]
    information_source: Option<String>,
    requirement_basis: RequirementBasis,
    #[serde(default)]
    prevented_application: bool,
    #[serde(default)]
    prevented_interview: bool,
    #[serde(default)]
    prevented_employment: bool,
    #[validate(after_or_equal(identified_on))]
    resolved_on: Option<Date>,
    #[validate(max_length(10000))]
    notes: Option<String>,
}

impl ValidatesRequest for BarrierForm {
    async fn authorize(request: &Request) -> laravel::Result<bool> {
        request.authenticated().await
    }

    async fn rules(&self, request: &Request, rules: Rules) -> laravel::Result<Rules> {
        let user_id = ownership::user_id(request).await?;

        Ok(rules
            .field(
                "barrier_category_id",
                [Rule::exists(BarrierCategory::id)
                    .filter(BarrierCategory::user_id.is_null() | BarrierCategory::user_id.eq(user_id))],
            )
            .field(
                "opportunity_id",
                [Rule::exists(Opportunity::id).filter(Opportunity::user_id.eq(user_id))],
            )
            .field(
                "job_application_id",
                [Rule::exists(JobApplication::id).filter(JobApplication::user_id.eq(user_id))],
            ))
    }
}

#[laravel::query]
pub struct NewBarrier {
    opportunity_id: Option<Uuid>,
    application_id: Option<Uuid>,
}

pub async fn index(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    let barriers = EmploymentBarrier::query()
        .filter(EmploymentBarrier::user_id.eq(user.id))
        .with((
            EmploymentBarrier::barrier_category,
            EmploymentBarrier::opportunity.with(Opportunity::employer),
            EmploymentBarrier::application.with((JobApplication::opportunity, JobApplication::employer)),
        ))
        .order_by(EmploymentBarrier::identified_on.desc())
        .order_by(EmploymentBarrier::id.desc())
        .paginate(25)
        .await?;
    let categories = BarrierCategory::query()
        .filter(BarrierCategory::user_id.eq(user.id))
        .order_by(BarrierCategory::name)
        .get()
        .await?;

    Ok(inertia::render("app/barriers/Index", props! { barriers, categories }))
}

pub async fn create(
    Authenticated(user): Authenticated<User>,
    Query(defaults): Query<NewBarrier>,
) -> laravel::Result<Page> {
    Ok(inertia::render(
        "app/barriers/Form",
        props! {
            barrier => None::<EmploymentBarrier>,
            defaults => serde_json::json!({ "opportunity_id": defaults.opportunity_id, "job_application_id": defaults.application_id }),
            today => laravel::time::today(),
            categories => choices::barrier_categories(&user).await?,
            opportunities => choices::opportunities(&user).await?,
            applications => choices::applications(&user).await?,
        },
    ))
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    Valid(form): Valid<BarrierForm>,
) -> laravel::Result<Redirect> {
    ensure_subject(&form)?;

    create!(EmploymentBarrier {
        user_id: user.id,
        ..form
    })
    .await?;

    inertia::flash("toast", "Barrier recorded.")?;

    Ok(redirect!(index))
}

pub async fn edit(Authenticated(user): Authenticated<User>, barrier: EmploymentBarrier) -> laravel::Result<Page> {
    user.authorize(EmploymentBarrierPolicy::manage, &barrier).await?;

    Ok(inertia::render(
        "app/barriers/Form",
        props! {
            barrier => Some(barrier),
            defaults => serde_json::json!({}),
            today => laravel::time::today(),
            categories => choices::barrier_categories(&user).await?,
            opportunities => choices::opportunities(&user).await?,
            applications => choices::applications(&user).await?,
        },
    ))
}

pub async fn update(
    Authenticated(user): Authenticated<User>,
    mut barrier: EmploymentBarrier,
    Valid(form): Valid<BarrierForm>,
) -> laravel::Result<Redirect> {
    user.authorize(EmploymentBarrierPolicy::manage, &barrier).await?;
    ensure_subject(&form)?;

    update!(barrier { ..form }).await?;

    inertia::flash("toast", "Barrier saved.")?;

    Ok(redirect!(index))
}

pub async fn destroy(
    Authenticated(user): Authenticated<User>,
    barrier: EmploymentBarrier,
) -> laravel::Result<Redirect> {
    user.authorize(EmploymentBarrierPolicy::manage, &barrier).await?;

    barrier.delete().await?;

    inertia::flash("toast", "Barrier removed.")?;

    Ok(Redirect::back())
}

fn ensure_subject(form: &BarrierForm) -> laravel::Result<()> {
    if form.opportunity_id.is_none() && form.job_application_id.is_none() {
        invalid!(opportunity_id => "Choose the opportunity or application this barrier affects.");
    }

    Ok(())
}
