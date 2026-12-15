use laravel::auth::{Authenticatable, MustVerifyEmail, RememberToken};
use laravel::hash::PasswordHash;
use laravel::mail::Address;
use laravel::model::{Faker, IntoCreate, create, factory, model};
use laravel::time::Timestamp;
use spatie_permission::Registrar;

use crate::models::Role;
use laravel::str::Uuid;

#[model]
#[derive(Authenticatable, MustVerifyEmail)]
pub struct User {
    pub id: Uuid,
    pub name: String,
    pub email: String,
    pub email_verified_at: Option<Timestamp>,
    #[serde(skip)]
    pub password: PasswordHash,
    #[serde(skip)]
    pub remember_token: Option<RememberToken>,
    #[serde(skip)]
    pub suspended_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

impl User {
    pub fn is_suspended(&self) -> bool {
        self.suspended_at.is_some()
    }
}

impl From<&User> for Address {
    fn from(user: &User) -> Self {
        Address::new(&user.email).with_name(&user.name)
    }
}

#[factory(User)]
pub struct UserFactory;

impl UserFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<User> {
        create!(User {
            name: fake.name(),
            email: fake.unique().email(),
            email_verified_at: laravel::now(),
            password: "password",
        })
    }

    pub fn unverified(self) -> Self {
        self.state(|user, _| user.email_verified_at(None::<Timestamp>))
    }

    /// A user who accepted the documents in effect now, as everyone who registers does. The default factory user has
    /// accepted nothing, like an account created before the Terms existed.
    pub fn accepted_terms(self) -> Self {
        self.after_creating(|user| async move {
            crate::models::TermsAcceptance::record(&user, crate::models::AcceptanceContext::Registration).await?;

            Ok(())
        })
    }

    pub fn suspended(self) -> Self {
        self.state(|user, _| user.suspended_at(laravel::now()))
    }
}

impl User {
    pub const ADMINISTRATOR: &'static str = "administrator";

    pub async fn is_administrator(&self) -> laravel::Result<bool> {
        let registrar = laravel::resolve::<Registrar<Role>>().await?;

        registrar.for_model(self)?.has_role(Self::ADMINISTRATOR).await
    }

    pub async fn grant_administrator(&self) -> laravel::Result<()> {
        let registrar = laravel::resolve::<Registrar<Role>>().await?;
        registrar.find_or_create_role(Self::ADMINISTRATOR, "web", None).await?;

        registrar.for_model(self)?.assign_role(Self::ADMINISTRATOR).await
    }

    pub async fn revoke_administrator(&self) -> laravel::Result<()> {
        let registrar = laravel::resolve::<Registrar<Role>>().await?;

        registrar.for_model(self)?.remove_role(Self::ADMINISTRATOR).await
    }
}

/// Administration covers the platform, never users' employment records...
pub struct AdminPolicy;

#[laravel::auth::policy]
impl AdminPolicy {
    pub async fn access(user: &User) -> laravel::Result<laravel::auth::Access> {
        if user.is_administrator().await? {
            Ok(laravel::auth::Access::allow())
        } else {
            Ok(laravel::auth::Access::deny_as_not_found())
        }
    }
}
