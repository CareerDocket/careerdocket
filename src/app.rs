use laravel::foundation::ApplicationBuilder;
use laravel::validation::PasswordRule;
use laravel::{Application, inertia, model};

use crate::http::middleware::{EnsureAccountIsActive, HandleInertiaRequests, SecurityPolicy};
use crate::models::User;
use crate::routes;

laravel::db::migrations!(fn migrations = "database/migrations");

pub fn configure() -> ApplicationBuilder {
    Application::configure()
        .with_migrations(migrations())
        .with_schema(laravel::db::schema!("database/schema"))
        .with_providers(|providers| {
            providers.add(spatie_permission::service_provider::<User, spatie_permission::Role>());
            providers.add(spatie_activitylog::service_provider());
        })
        .with_services(|app| {
            app.instance(PasswordRule::min(12).max(128).letters().numbers());
        })
        .with_auth(|auth, _| {
            auth.session::<model::Users<User>>();
        })
        .with_routing(|routing, _| {
            routing
                .web(routes::web::routes)
                .api(routes::api::routes)
                .channels(routes::channels::routes)
                .health("/up");
        })
        .with_middleware(|middleware, _| {
            middleware.append(SecurityPolicy);
            middleware.web(|web| {
                web.append(inertia::middleware(HandleInertiaRequests))
                    .append(EnsureAccountIsActive);
            });
        })
}

pub fn create() -> Application {
    configure().create()
}
