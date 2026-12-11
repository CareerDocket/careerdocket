use laravel::model::{BelongsTo, Faker, HasMany, IntoCreate, create, factory, model};
use laravel::str::Uuid;
use laravel::time::Timestamp;

use crate::models::User;

#[model]
pub struct Employer {
    pub id: Uuid,
    pub user_id: Uuid,
    pub name: String,
    #[serde(skip)]
    pub normalized_name: String,
    pub website: Option<String>,
    pub careers_url: Option<String>,
    pub industry: Option<String>,
    pub headquarters: Option<String>,
    pub company_size: Option<String>,
    pub notes: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub user: BelongsTo<User>,
    #[has_many]
    pub contacts: HasMany<EmployerContact>,
}

impl Employer {
    /// The form of a name used to spot duplicate employers: "ACME, Inc." and "acme inc" match...
    pub fn normalize_name(name: &str) -> String {
        name.chars()
            .filter(|c| c.is_alphanumeric() || c.is_whitespace())
            .collect::<String>()
            .split_whitespace()
            .collect::<Vec<_>>()
            .join(" ")
            .to_lowercase()
    }
}

owner_policy!(EmployerPolicy, Employer);

#[factory(Employer)]
pub struct EmployerFactory;

impl EmployerFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Employer> {
        let name = format!("{} {}", fake.company(), fake.alphanumeric(6));
        let normalized_name = Employer::normalize_name(&name);

        create!(Employer {
            user: User::factory(),
            name,
            normalized_name,
        })
    }
}

#[model]
pub struct EmployerContact {
    pub id: Uuid,
    pub user_id: Uuid,
    pub employer_id: Uuid,
    pub name: String,
    pub job_title: Option<String>,
    pub email: Option<String>,
    pub phone: Option<String>,
    pub linkedin_url: Option<String>,
    pub notes: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub employer: BelongsTo<Employer>,
}

owner_policy!(EmployerContactPolicy, EmployerContact);
