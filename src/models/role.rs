use laravel::db::Builder;
use laravel::db::schema::Blueprint;
use laravel::model::{BelongsToMany, Column, ManyToMany, create, model};
use laravel::str::Uuid;
use laravel::time::Timestamp;
use spatie_permission::{GrantModel, PermissionModel, RoleModel};

/// A Spatie Permission role. Roles, permissions and the users they're assigned to all use UUIDv7
/// keys, so every key in the package's tables is a UUID...
#[model(table = "roles")]
pub struct Role {
    pub id: Uuid,
    pub name: String,
    pub guard_name: String,
    pub created_at: Option<Timestamp>,
    pub updated_at: Option<Timestamp>,

    #[belongs_to_many(
        table = "role_has_permissions",
        foreign_join_key = "role_id",
        related_join_key = "permission_id"
    )]
    pub permissions: BelongsToMany<Permission>,
}

impl GrantModel for Role {
    const NAME: Column<Self, String> = Self::name;
    const GUARD: Column<Self, String> = Self::guard_name;

    fn additional_columns(table: &mut Blueprint) {
        table.timestamps();
    }

    fn query() -> Builder<Self> {
        Self::query()
    }
}

impl RoleModel for Role {
    type Permission = Permission;
    type ModelKey = Uuid;
    type TeamKey = i64;

    async fn create_role(name: &str, guard: &str, _team: Option<&str>) -> laravel::Result<Self> {
        create!(Role {
            name,
            guard_name: guard
        })
        .await
    }

    fn permission_relation(&self) -> ManyToMany<Self, Permission> {
        self.permissions()
    }
}

#[model(table = "permissions")]
pub struct Permission {
    pub id: Uuid,
    pub name: String,
    pub guard_name: String,
    pub created_at: Option<Timestamp>,
    pub updated_at: Option<Timestamp>,

    #[belongs_to_many(
        table = "role_has_permissions",
        foreign_join_key = "permission_id",
        related_join_key = "role_id"
    )]
    pub roles: BelongsToMany<Role>,
}

impl GrantModel for Permission {
    const NAME: Column<Self, String> = Self::name;
    const GUARD: Column<Self, String> = Self::guard_name;

    fn additional_columns(table: &mut Blueprint) {
        table.timestamps();
    }

    fn query() -> Builder<Self> {
        Self::query()
    }
}

impl PermissionModel for Permission {
    async fn create_permission(name: &str, guard: &str) -> laravel::Result<Self> {
        create!(Permission {
            name,
            guard_name: guard
        })
        .await
    }
}
