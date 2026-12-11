use laravel::console::{Console, command};

use crate::audit;
use crate::models::User;

/// Grant platform administration to an account. Administrators can't read employment records.
#[command("admins:grant")]
pub async fn grant(
    /// The email address of the account.
    email: String,
    console: &mut Console,
) -> laravel::Result<u8> {
    let Some(user) = User::first_where(User::email.eq(email.to_lowercase())).await? else {
        console.error(format!("No account uses {email}."));
        return Ok(1);
    };

    user.grant_administrator().await?;

    audit::record(
        "admin_granted",
        "Administrator role granted from the console",
        None,
        Some(user.id),
    )
    .await?;
    console.info(format!("{} is now an administrator.", user.email));

    Ok(0)
}

/// Revoke platform administration from an account.
#[command("admins:revoke")]
pub async fn revoke(
    /// The email address of the account.
    email: String,
    console: &mut Console,
) -> laravel::Result<u8> {
    let Some(user) = User::first_where(User::email.eq(email.to_lowercase())).await? else {
        console.error(format!("No account uses {email}."));
        return Ok(1);
    };

    if user.is_administrator().await? {
        user.revoke_administrator().await?;
        audit::record(
            "admin_revoked",
            "Administrator role revoked from the console",
            None,
            Some(user.id),
        )
        .await?;
    }

    console.info(format!("{} is not an administrator.", user.email));

    Ok(0)
}
