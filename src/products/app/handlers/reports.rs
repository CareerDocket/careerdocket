use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::str::Uuid;
use laravel::time::civil::Date;
use serde::Serialize;

use crate::models::User;
use crate::reports::{self, Options, ReportKind, Section};
use crate::support::choices;

#[laravel::query]
#[derive(Serialize)]
pub struct ReportQuery {
    #[default]
    kind: ReportKind,
    from: Option<Date>,
    to: Option<Date>,
    campaign_id: Option<Uuid>,
    #[default]
    #[validate(max_items(10))]
    sections: Vec<Section>,
    #[serde(default)]
    include_notes: bool,
    #[serde(default)]
    redact_contacts: bool,
    #[default]
    #[validate(max_items(500))]
    exclude_employers: Vec<Uuid>,
    #[default]
    #[validate(max_items(200))]
    exclude_providers: Vec<Uuid>,
    #[validate(max_length(255))]
    prepared_for: Option<String>,
    #[validate(max_length(255))]
    prepared_by: Option<String>,
}

pub async fn index(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    let today = laravel::time::today();

    Ok(inertia::render(
        "app/reports/Index",
        props! {
            today,
            monthStart => today.first_of_month(),
            name => &user.name,
            campaigns => choices::campaigns(&user).await?,
            employers => choices::employers(&user).await?,
            providers => choices::providers(&user).await?,
        },
    ))
}

/// Renders a printable report; the browser's print dialog saves it as a PDF...
pub async fn show(Authenticated(user): Authenticated<User>, Query(query): Query<ReportQuery>) -> laravel::Result<Page> {
    let today = laravel::time::today();
    let to = query.to.unwrap_or(today).min(today);
    let from = query.from.unwrap_or_else(|| to.first_of_month()).min(to);

    let report = reports::build(
        &user,
        Options {
            kind: query.kind,
            from,
            to,
            campaign_id: query.campaign_id,
            sections: query.sections.clone(),
            include_notes: query.include_notes,
            redact_contacts: query.redact_contacts,
            exclude_employers: query.exclude_employers.clone(),
            exclude_providers: query.exclude_providers.clone(),
            prepared_for: query.prepared_for.clone(),
            prepared_by: query.prepared_by.clone(),
        },
    )
    .await?;

    Ok(inertia::render("app/reports/Show", props! { report, query }))
}
