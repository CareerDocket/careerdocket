use laravel::inertia;
use laravel::model::create;
use laravel::prelude::*;
use laravel::time::civil::Date;

use crate::models::{
    AssistanceActivity, AssistanceActivityKind, AssistanceActivityPolicy, AssistanceProvider, AssistanceProviderPolicy,
    User,
};

#[laravel::input(fills = AssistanceActivity)]
#[validate(authenticated)]
pub struct ActivityForm {
    kind: AssistanceActivityKind,
    #[validate(today_or_before)]
    occurred_on: Date,
    #[validate(max_length(10000))]
    description: Option<String>,
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    provider: AssistanceProvider,
    Valid(form): Valid<ActivityForm>,
) -> laravel::Result<Redirect> {
    user.authorize(AssistanceProviderPolicy::manage, &provider).await?;

    create!(AssistanceActivity {
        user_id: user.id,
        assistance_provider: &provider,
        ..form
    })
    .await?;

    inertia::flash("toast", "Assistance recorded.")?;

    Ok(Redirect::back())
}

pub async fn destroy(
    Authenticated(user): Authenticated<User>,
    activity: AssistanceActivity,
) -> laravel::Result<Redirect> {
    user.authorize(AssistanceActivityPolicy::manage, &activity).await?;

    activity.delete().await?;

    inertia::flash("toast", "Assistance entry removed.")?;

    Ok(Redirect::back())
}
