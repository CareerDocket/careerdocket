use laravel::http::Download;
use laravel::prelude::*;

use crate::exports::{self, APPLICATION_COLUMNS, Format};
use crate::models::User;

#[laravel::query]
pub struct ExportOptions {
    #[default = Format::Csv]
    format: Format,
}

pub async fn show(
    Authenticated(user): Authenticated<User>,
    Query(options): Query<ExportOptions>,
) -> laravel::Result<Response> {
    let rows = exports::application_rows(&user).await?;
    let bytes = exports::write(options.format, &APPLICATION_COLUMNS, rows).await?;
    let name = format!(
        "careerdocket-applications-{}.{}",
        laravel::time::today(),
        options.format.extension()
    );

    Ok(Download::new(name, bytes)
        .with_header("cache-control", "private, no-store")
        .into_response())
}
