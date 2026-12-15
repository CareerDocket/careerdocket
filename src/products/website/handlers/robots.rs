use laravel::prelude::*;

use crate::config::domains::Product;
use crate::products;

/// Crawling stays allowed everywhere: non-production deployments ask not to be indexed with `X-Robots-Tag` and a
/// robots meta tag, which crawlers only see on pages they may fetch.
pub async fn show() -> Response {
    format!(
        "User-agent: *\nAllow: /\n\nSitemap: {}\n",
        products::url(Product::Website, "/sitemap.xml")
    )
    .into_response()
    .with_header("content-type", "text/plain; charset=utf-8")
}
