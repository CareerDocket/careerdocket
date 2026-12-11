use laravel::inertia::{self, Props, props};
use laravel::prelude::*;
use serde_json::json;

use crate::models::{User, UserPreference};

pub struct HandleInertiaRequests;

impl inertia::Middleware for HandleInertiaRequests {
    async fn share(&self, request: &Request) -> laravel::Result<Props> {
        let user: Option<User> = request.user().await?;

        let auth = match &user {
            Some(user) => {
                let preferences = UserPreference::for_user(user).await?;
                json!({
                    "user": {
                        "id": user.id,
                        "name": &user.name,
                        "email": &user.email,
                        "emailVerified": user.email_verified_at.is_some(),
                        "isAdministrator": user.is_administrator().await?,
                    },
                    "preferences": {
                        "timezone": preferences.timezone,
                        "appearance": preferences.appearance,
                        "dateFormat": preferences.date_format,
                        "currency": preferences.currency,
                    },
                })
            }
            None => json!({ "user": null, "preferences": null }),
        };

        Ok(props! {
            name => laravel::config().app.name.clone(),
            auth => auth,
            status => request.session().ok().and_then(|session| session.get::<String>("status")),
        })
    }

    fn error_page(&self) -> Option<&str> {
        Some("Error")
    }

    fn configure(&self, config: inertia::Config) -> inertia::Config {
        config.encrypt_history(true)
    }
}
