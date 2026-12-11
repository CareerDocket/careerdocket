use laravel::prelude::*;

use crate::models::User;

/// The signed-in user's ID, for `rules` hooks that limit `exists` to the user's own records.
pub async fn user_id(request: &Request) -> laravel::Result<u64> {
    Ok(request.user::<User>().await?.or_abort(401)?.id)
}
