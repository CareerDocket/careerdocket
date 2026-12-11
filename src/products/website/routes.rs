use laravel::prelude::*;

use super::handlers::home;

pub fn routes(route: &mut Router) {
    route.get("/", home::show);
}
