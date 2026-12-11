use laravel::prelude::*;

use crate::config::domains::DomainSettings;
use crate::products;

/// Browser routes. Every product registers on its own host; see `products::routes`.
pub fn routes(route: &mut Router, domains: &DomainSettings) {
    products::routes(route, domains);

    route.fallback(async || laravel::abort(404));
}
