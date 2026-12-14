use laravel::prelude::*;

use crate::config::domains::Product;
use crate::products::{self, website::routes::PAGES};

/// Public marketing pages only. Accounts, App and Admin URLs never appear here.
pub async fn show() -> Response {
    let urls = std::iter::once("/")
        .chain(PAGES.iter().map(|page| page.path))
        .map(|path| format!("  <url><loc>{}</loc></url>", products::url(Product::Website, path)))
        .collect::<Vec<_>>()
        .join("\n");

    format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n\
         <urlset xmlns=\"http://www.sitemaps.org/schemas/sitemap/0.9\">\n{urls}\n</urlset>\n"
    )
    .into_response()
    .with_header("content-type", "application/xml; charset=utf-8")
}
