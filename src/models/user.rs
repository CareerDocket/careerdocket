use laravel::auth::{Authenticatable, MustVerifyEmail, RememberToken};
use laravel::hash::PasswordHash;
use laravel::mail::Address;
use laravel::model::{Faker, IntoCreate, create, factory, model};
use laravel::time::Timestamp;

#[model]
#[derive(Authenticatable, MustVerifyEmail)]
pub struct User {
    pub id: u64,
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

    pub fn suspended(self) -> Self {
        self.state(|user, _| user.suspended_at(laravel::now()))
    }
}

impl User {
    pub const ADMINISTRATOR: &'static str = "administrator";

    pub async fn is_administrator(&self) -> laravel::Result<bool> {
        use spatie_permission::HasRoles;

        self.has_role(Self::ADMINISTRATOR).await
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
