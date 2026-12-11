use laravel::prelude::*;

use super::handlers::{overview, sessions, suspensions, users};
use crate::http::middleware::{RequireAdministrator, RequireSignIn};

pub fn routes(route: &mut Router) {
    route.get("/auth/callback", sessions::create);
    route.post("/logout", sessions::destroy);

    route
        .middleware(RequireSignIn)
        .middleware(RequireAdministrator)
        .group(|route| {
            route.get("/", overview::show);
            route.get("/users", users::index);
            route.post("/users/{user}/suspension", suspensions::store);
            route.delete("/users/{user}/suspension", suspensions::destroy);
        });
}
