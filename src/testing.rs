use laravel::Application;
use laravel::foundation::ApplicationBuilder;

/// Create a fresh application for tests, reading `.env.testing` or `.env` with the overrides below.
pub fn create() -> Application {
    configure().create()
}

pub fn configure() -> ApplicationBuilder {
    crate::configure()
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .with_envs([
            ("APP_ENV", "testing"),
            ("APP_NAME", "CareerDocket"),
            // Relative test URLs go to the App; other products use their full URLs...
            ("APP_URL", "http://app.careerdocket.test"),
            ("CAREERDOCKET_BASE_DOMAIN", "careerdocket.test"),
            ("CAREERDOCKET_ENVIRONMENT", "production"),
            ("CAREERDOCKET_DONATION_URL", "null"),
            // Invented details: approved legal documents need an operator before production starts.
            ("CAREERDOCKET_OPERATOR_NAME", "CareerDocket Test Operator"),
            ("CAREERDOCKET_LEGAL_CONTACT", "legal@example.test"),
            ("APP_DEBUG", "true"),
            ("BCRYPT_ROUNDS", "4"),
            ("BROADCAST_CONNECTION", "discard"),
            ("CACHE_STORE", "memory"),
            ("FEATURE_STORE", "memory"),
            ("INERTIA_SSR", "false"),
            ("MAIL_MAILER", "log"),
            ("OTEL_SDK_DISABLED", "true"),
            ("QUEUE_CONNECTION", "sync"),
            ("SEARCH_ENGINE", "database"),
            ("SESSION_DRIVER", "memory"),
            ("SMS_SENDER", "log"),
            ("WORKFLOW_STORE", "memory"),
        ])
        .refresh_database()
}
