//! CareerDocket's products: each one owns its routes, handlers and pages and answers on its own
//! host from `DomainSettings`. They share one application, database, models and identity.

pub mod accounts;
pub mod admin;
pub mod app;
pub mod handoff;
pub mod terms_review;
pub mod website;

use laravel::prelude::*;

use crate::config::domains::{DomainSettings, Product};

/// Registers every implemented product's routes on its configured host.
pub fn routes(route: &mut Router, domains: &DomainSettings) {
    route
        .domain(&domains.host(Product::Website))
        .group(website::routes::routes);
    route
        .domain(&domains.host(Product::Accounts))
        .group(accounts::routes::routes);
    route.domain(&domains.host(Product::App)).group(app::routes::routes);
    route.domain(&domains.host(Product::Admin)).group(admin::routes::routes);
}

/// The absolute URL of a path on a product, with the current request's scheme and port, or
/// `APP_URL`'s outside a request. The host always comes from configuration, never the request...
pub fn url(product: Product, path: &str) -> String {
    let reference = laravel::url::to("/");
    let reference = reference.trim_end_matches('/');
    let path = if path.starts_with('/') {
        path.to_owned()
    } else {
        format!("/{path}")
    };

    format!("{}{path}", DomainSettings::current().origin(product, reference))
}

/// The product that serves a request, from its normalized `Host`.
pub fn current(request: &Request) -> Option<Product> {
    DomainSettings::current().product_for_request_host(&request.host())
}

/// A destination on one of our own implemented products, parsed from an untrusted `return` value.
///
/// Only absolute URLs that start with a product's exact origin followed by `/` are accepted, so
/// look-alike hosts, user-info tricks (`https://app.example@evil.test`) and protocol-relative
/// paths are rejected...
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Destination {
    pub product: Product,
    pub path: String,
}

impl Destination {
    pub fn parse(candidate: &str) -> Option<Self> {
        if candidate.len() > 2048 || candidate.contains(['\\', '\r', '\n', '\t']) {
            return None;
        }

        Product::IMPLEMENTED.into_iter().find_map(|product| {
            let origin = url(product, "/");
            let origin = origin.trim_end_matches('/');
            let path = candidate.strip_prefix(origin)?;

            (path.starts_with('/') && !path.starts_with("//")).then(|| Self {
                product,
                path: path.to_owned(),
            })
        })
    }

    pub fn dashboard() -> Self {
        Self {
            product: Product::App,
            path: "/dashboard".to_owned(),
        }
    }

    pub fn url(&self) -> String {
        url(self.product, &self.path)
    }
}
