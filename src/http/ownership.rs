use laravel::prelude::*;
use laravel::str::Uuid;

use crate::models::User;

/// The signed-in user's ID, for `rules` hooks that limit `exists` to the user's own records.
pub async fn user_id(request: &Request) -> laravel::Result<Uuid> {
    Ok(request.user::<User>().await?.or_abort(401)?.id)
}
