use laravel::inertia;
use laravel::model::create;
use laravel::prelude::*;
use laravel::validation::invalid;

use crate::models::{BarrierCategory, BarrierCategoryPolicy, EmploymentBarrier, User};

#[laravel::input]
#[validate(authenticated)]
pub struct CategoryForm {
    #[validate(required, max_length(120))]
    name: String,
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    Valid(form): Valid<CategoryForm>,
) -> laravel::Result<Redirect> {
    let taken = BarrierCategory::query()
        .filter(BarrierCategory::available_to(&user) & BarrierCategory::name.eq(form.name.trim()))
        .exists()
        .await?;

    if taken {
        invalid!(name => "That category already exists.");
    }

    create!(BarrierCategory {
        user_id: user.id,
        name: form.name.trim()
    })
    .await?;

    inertia::flash("toast", "Category added.")?;

    Ok(Redirect::back())
}

pub async fn destroy(Authenticated(user): Authenticated<User>, category: BarrierCategory) -> laravel::Result<Redirect> {
    user.authorize(BarrierCategoryPolicy::manage, &category).await?;

    let in_use = EmploymentBarrier::query()
        .filter(EmploymentBarrier::barrier_category_id.eq(category.id))
        .exists()
        .await?;

    if in_use {
        invalid!(category => "This category is used by recorded barriers. Reassign them first.");
    }

    category.delete().await?;

    inertia::flash("toast", "Category removed.")?;

    Ok(Redirect::back())
}
