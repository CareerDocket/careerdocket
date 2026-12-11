//! Options for the select inputs on the user's forms, always limited to their own records.

use serde::Serialize;

use crate::models::{AssistanceProvider, BarrierCategory, Campaign, Employer, JobApplication, Opportunity, User};
use laravel::str::Uuid;

#[derive(Clone, Debug, Serialize)]
pub struct Choice {
    pub id: Uuid,
    pub label: String,
}

pub async fn employers(user: &User) -> laravel::Result<Vec<Choice>> {
    let employers = Employer::query()
        .filter(Employer::user_id.eq(user.id))
        .order_by(Employer::name)
        .limit(1000)
        .get()
        .await?;

    Ok(employers
        .into_iter()
        .map(|e| Choice {
            id: e.id,
            label: e.name,
        })
        .collect())
}

pub async fn campaigns(user: &User) -> laravel::Result<Vec<Choice>> {
    let campaigns = Campaign::query()
        .filter(Campaign::user_id.eq(user.id))
        .order_by(Campaign::starts_on.desc())
        .order_by(Campaign::id.desc())
        .limit(200)
        .get()
        .await?;

    Ok(campaigns
        .into_iter()
        .map(|c| Choice {
            id: c.id,
            label: c.name,
        })
        .collect())
}

pub async fn opportunities(user: &User) -> laravel::Result<Vec<Choice>> {
    let opportunities = Opportunity::query()
        .filter(Opportunity::user_id.eq(user.id))
        .with(Opportunity::employer)
        .order_by(Opportunity::discovered_on.desc())
        .order_by(Opportunity::id.desc())
        .limit(1000)
        .get()
        .await?;

    Ok(opportunities
        .into_iter()
        .map(|o| Choice {
            id: o.id,
            label: format!("{} — {}", o.title, o.employer.name),
        })
        .collect())
}

pub async fn applications(user: &User) -> laravel::Result<Vec<Choice>> {
    let applications = JobApplication::query()
        .filter(JobApplication::user_id.eq(user.id))
        .with((JobApplication::opportunity, JobApplication::employer))
        .order_by(JobApplication::created_at.desc())
        .order_by(JobApplication::id.desc())
        .limit(1000)
        .get()
        .await?;

    Ok(applications
        .into_iter()
        .map(|a| Choice {
            id: a.id,
            label: format!("{} — {}", a.opportunity.title, a.employer.name),
        })
        .collect())
}

pub async fn providers(user: &User) -> laravel::Result<Vec<Choice>> {
    let providers = AssistanceProvider::query()
        .filter(AssistanceProvider::user_id.eq(user.id))
        .order_by(AssistanceProvider::organization_name)
        .limit(500)
        .get()
        .await?;

    Ok(providers
        .into_iter()
        .map(|p| {
            let label = match p.program_name {
                Some(program) => format!("{} ({program})", p.organization_name),
                None => p.organization_name,
            };
            Choice { id: p.id, label }
        })
        .collect())
}

pub async fn barrier_categories(user: &User) -> laravel::Result<Vec<Choice>> {
    let categories = BarrierCategory::query()
        .filter(BarrierCategory::available_to(user))
        .order_by(BarrierCategory::created_at)
        .order_by(BarrierCategory::name)
        .get()
        .await?;

    Ok(categories
        .into_iter()
        .map(|c| Choice {
            id: c.id,
            label: c.name,
        })
        .collect())
}
