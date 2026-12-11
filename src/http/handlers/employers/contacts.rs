use laravel::inertia;
use laravel::model::{create, update};
use laravel::prelude::*;

use crate::models::{Employer, EmployerContact, EmployerContactPolicy, EmployerPolicy, User};

#[laravel::input(fills = EmployerContact)]
#[validate(authenticated)]
pub struct ContactForm {
    #[validate(required, max_length(255))]
    name: String,
    #[validate(max_length(255))]
    job_title: Option<String>,
    #[validate(email, max_length(255))]
    email: Option<String>,
    #[validate(max_length(64))]
    phone: Option<String>,
    #[validate(url, max_length(2048))]
    linkedin_url: Option<String>,
    #[validate(max_length(5000))]
    notes: Option<String>,
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    employer: Employer,
    Valid(form): Valid<ContactForm>,
) -> laravel::Result<Redirect> {
    user.authorize(EmployerPolicy::manage, &employer).await?;

    create!(EmployerContact {
        user_id: user.id,
        employer: &employer,
        ..form
    })
    .await?;

    inertia::flash("toast", "Contact added.")?;

    Ok(Redirect::back())
}

pub async fn update(
    Authenticated(user): Authenticated<User>,
    mut contact: EmployerContact,
    Valid(form): Valid<ContactForm>,
) -> laravel::Result<Redirect> {
    user.authorize(EmployerContactPolicy::manage, &contact).await?;

    update!(contact { ..form }).await?;

    inertia::flash("toast", "Contact saved.")?;

    Ok(Redirect::back())
}

pub async fn destroy(Authenticated(user): Authenticated<User>, contact: EmployerContact) -> laravel::Result<Redirect> {
    user.authorize(EmployerContactPolicy::manage, &contact).await?;

    contact.delete().await?;

    inertia::flash("toast", "Contact removed.")?;

    Ok(Redirect::back())
}
