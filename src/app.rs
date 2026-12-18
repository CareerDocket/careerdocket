use laravel::foundation::ApplicationBuilder;
use laravel::validation::PasswordRule;
use laravel::{Application, inertia, model};

use crate::config::deployment::{Deployment, DeploymentSettings};
use crate::config::domains::DomainSettings;
use crate::config::legal::LegalSettings;
use crate::config::website::WebsiteSettings;
use crate::http::middleware::{
    CanonicalHost, DiscourageIndexing, EnsureAccountIsActive, EnsureFamilyIsActive, HandleInertiaRequests,
    SecurityPolicy,
};
use crate::models::{Role, User};
use crate::routes;

laravel::db::migrations!(fn migrations = "database/migrations");

pub fn configure() -> ApplicationBuilder {
    Application::configure()
        .with_migrations(migrations())
        .with_schema(laravel::db::schema!("database/schema"))
        .with_providers(|providers| {
            providers.add(spatie_permission::service_provider::<User, Role>());
            providers.add(spatie_activitylog::service_provider());
        })
        .with_services(|app| {
            app.instance(PasswordRule::min(12).max(128).letters().numbers());
        })
        .with_auth(|auth, _| {
            auth.session::<model::Users<User>>();
        })
        .with_routing(|routing, config| {
            let domains = config.section::<DomainSettings>().clone();
            if let Err(error) = domains.validate() {
                panic!("CareerDocket's domain configuration is invalid: {error}");
            }
            if let Err(error) = config.section::<WebsiteSettings>().validate() {
                panic!("CareerDocket's website configuration is invalid: {error}");
            }
            let legal_settings = config.section::<LegalSettings>();
            if let Err(error) = legal_settings.validate() {
                panic!("CareerDocket's operator details are invalid: {error}");
            }
            if config.section::<DeploymentSettings>().environment == Deployment::Production {
                let problems = crate::legal::publication_problems(
                    &[crate::legal::TERMS, crate::legal::PRIVACY],
                    &legal_settings.operator(),
                );
                if !problems.is_empty() {
                    panic!(
                        "CareerDocket's legal documents can't be published: {}",
                        problems.join("; ")
                    );
                }
            }
            if config.session.domain.is_some() {
                panic!(
                    "SESSION_DOMAIN is set, which would share session cookies with every subdomain. CareerDocket keeps \
                     sessions host-only and signs in to products through Accounts; unset SESSION_DOMAIN."
                );
            }

            routing
                .web(move |route| routes::web::routes(route, &domains))
                .api(routes::api::routes)
                .channels(routes::channels::routes)
                .health("/up");
        })
        .with_views(|views, config| {
            let deployment = config.section::<DeploymentSettings>().environment;
            views.share("indexable", deployment.is_indexable());
        })
        .with_middleware(|middleware, config| {
            middleware.trust_hosts(config.section::<DomainSettings>().trusted_hosts());
            middleware
                .append(DiscourageIndexing)
                .append(CanonicalHost)
                .append(SecurityPolicy);
            middleware.web(|web| {
                web.append(inertia::middleware(HandleInertiaRequests))
                    .append(EnsureFamilyIsActive)
                    .append(EnsureAccountIsActive);
            });
        })
}

pub fn create() -> Application {
    configure().create()
}
