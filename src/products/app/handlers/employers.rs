pub mod contacts;

use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::str::Uuid;
use laravel::validation::invalid;
use serde::Serialize;

use crate::models::{Employer, EmployerContact, EmployerPolicy, JobApplication, Opportunity, User};

#[laravel::input(fills = Employer)]
#[validate(authenticated)]
pub struct EmployerForm {
    #[validate(required, max_length(255))]
    name: String,
    #[validate(url, max_length(2048))]
    website: Option<String>,
    #[validate(url, max_length(2048))]
    careers_url: Option<String>,
    #[validate(max_length(255))]
    industry: Option<String>,
    #[validate(max_length(255))]
    headquarters: Option<String>,
    #[validate(max_length(64))]
    company_size: Option<String>,
    #[validate(max_length(10000))]
    notes: Option<String>,
}

#[laravel::query]
#[derive(Serialize)]
pub struct EmployerFilters {
    #[validate(max_length(100))]
    search: Option<String>,
    #[default = 1]
    #[validate(min_value(1))]
    page: u32,
}

pub async fn index(
    Authenticated(user): Authenticated<User>,
    Query(filters): Query<EmployerFilters>,
) -> laravel::Result<Page> {
    let employers = Employer::query()
        .filter(Employer::user_id.eq(user.id))
        .filter(
            filters
                .search
                .as_ref()
                .map(|term| Employer::name.contains(term) | Employer::industry.contains(term)),
        )
        .with_count(Employer::contacts)
        .order_by(Employer::name)
        .order_by(Employer::id)
        .paginate(25)
        .await?
        .appends(&filters);

    Ok(inertia::render("app/employers/Index", props! { employers, filters }))
}

pub async fn create() -> Page {
    inertia::render("app/employers/Form", props! { employer => None::<Employer> })
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    Valid(form): Valid<EmployerForm>,
) -> laravel::Result<Redirect> {
    let normalized_name = Employer::normalize_name(&form.name);
    ensure_unique(&user, &normalized_name, None).await?;

    let employer = create!(Employer {
        user: &user,
        normalized_name,
        ..form
    })
    .await?;

    inertia::flash("toast", "Employer added.")?;

    Ok(redirect!(show, &employer))
}

pub async fn show(Authenticated(user): Authenticated<User>, employer: Employer) -> laravel::Result<Page> {
    user.authorize(EmployerPolicy::manage, &employer).await?;

    let contacts = EmployerContact::query()
        .filter(EmployerContact::employer_id.eq(employer.id) & EmployerContact::user_id.eq(user.id))
        .order_by(EmployerContact::name)
        .get()
        .await?;
    let opportunities = Opportunity::query()
        .filter(Opportunity::employer_id.eq(employer.id) & Opportunity::user_id.eq(user.id))
        .order_by(Opportunity::discovered_on.desc())
        .order_by(Opportunity::id.desc())
        .get()
        .await?;
    let applications = JobApplication::query()
        .filter(JobApplication::employer_id.eq(employer.id) & JobApplication::user_id.eq(user.id))
        .with(JobApplication::opportunity)
        .order_by(JobApplication::submitted_on.desc())
        .order_by(JobApplication::id.desc())
        .get()
        .await?;

    Ok(inertia::render(
        "app/employers/Show",
        props! { employer, contacts, opportunities, applications },
    ))
}

pub async fn edit(Authenticated(user): Authenticated<User>, employer: Employer) -> laravel::Result<Page> {
    user.authorize(EmployerPolicy::manage, &employer).await?;

    Ok(inertia::render(
        "app/employers/Form",
        props! { employer => Some(employer) },
    ))
}

pub async fn update(
    Authenticated(user): Authenticated<User>,
    mut employer: Employer,
    Valid(form): Valid<EmployerForm>,
) -> laravel::Result<Redirect> {
    user.authorize(EmployerPolicy::manage, &employer).await?;

    let normalized_name = Employer::normalize_name(&form.name);
    ensure_unique(&user, &normalized_name, Some(employer.id)).await?;

    update!(employer {
        normalized_name,
        ..form
    })
    .await?;

    inertia::flash("toast", "Employer saved.")?;

    Ok(redirect!(show, &employer))
}

/// Deleting an employer deletes its opportunities and applications, which the page warns about...
pub async fn destroy(Authenticated(user): Authenticated<User>, employer: Employer) -> laravel::Result<Redirect> {
    user.authorize(EmployerPolicy::manage, &employer).await?;

    employer.delete().await?;

    inertia::flash("toast", "Employer deleted.")?;

    Ok(redirect!(index))
}

/// Duplicate detection only ever looks within the user's own employers...
async fn ensure_unique(user: &User, normalized_name: &str, except: Option<Uuid>) -> laravel::Result<()> {
    let duplicate = Employer::query()
        .filter(Employer::user_id.eq(user.id) & Employer::normalized_name.eq(normalized_name))
        .filter(except.map(|id| Employer::id.ne(id)))
        .first()
        .await?;

    if let Some(duplicate) = duplicate {
        invalid!(name => format!("You already have an employer named \"{}\".", duplicate.name));
    }

    Ok(())
}
