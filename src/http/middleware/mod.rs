mod handle_inertia_requests;

use laravel::auth::Auth;
use laravel::http::{Next, middleware};
use laravel::prelude::*;

pub use handle_inertia_requests::HandleInertiaRequests;

use crate::models::User;

/// Signs out an account an administrator suspended, on its next request...
#[middleware]
pub async fn ensure_account_is_active(auth: Auth<User>, request: Request, next: Next) -> laravel::Result<Response> {
    let user = auth.user().await?;

    if user.is_some_and(|user| user.is_suspended()) {
        auth.logout().await?;

        return Ok(Redirect::to("/login")
            .with(
                "status",
                "This account has been suspended. Contact the site administrator.",
            )
            .into_response());
    }

    Ok(next.run(request).await)
}

/// Adds a Content Security Policy and related headers to every response.
///
/// The policy allows only same-origin scripts, so it's skipped locally where Vite serves
/// assets from its own origin...
#[middleware]
pub async fn security_policy(request: Request, next: Next) -> Response {
    let local = laravel::config().app.env.is_local();
    let response = next.run(request).await;

    let response = response.with_headers([
        ("referrer-policy", "strict-origin-when-cross-origin"),
        (
            "permissions-policy",
            "camera=(), microphone=(), geolocation=(), payment=()",
        ),
        ("cross-origin-opener-policy", "same-origin"),
    ]);

    if local {
        return response;
    }

    response.with_header(
        "content-security-policy",
        "default-src 'self'; script-src 'self'; style-src 'self' 'unsafe-inline'; img-src 'self' data:; \
         font-src 'self'; connect-src 'self'; object-src 'none'; base-uri 'self'; form-action 'self'; \
         frame-ancestors 'self'",
    )
}

pub use ensure_account_is_active as EnsureAccountIsActive;
pub use security_policy as SecurityPolicy;
