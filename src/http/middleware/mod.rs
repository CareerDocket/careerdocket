mod handle_inertia_requests;

use laravel::auth::Auth;
use laravel::http::{Next, middleware};
use laravel::inertia;
use laravel::prelude::*;

pub use handle_inertia_requests::HandleInertiaRequests;

use crate::config::deployment::Deployment;
use crate::config::domains::{DomainSettings, Product, normalize_host};
use crate::models::{TermsAcceptance, User};
use crate::products::{self, handoff};

/// Signs out an account an administrator suspended, on its next request...
#[middleware]
pub async fn ensure_account_is_active(auth: Auth<User>, request: Request, next: Next) -> laravel::Result<Response> {
    let user = auth.user().await?;

    if user.is_some_and(|user| user.is_suspended()) {
        auth.logout().await?;

        return Ok(inertia::location(products::url(Product::Website, "/"))?.into_response());
    }

    Ok(next.run(request).await)
}

/// Ends this product's session once its sign-in family was signed out on any product.
#[middleware]
pub async fn ensure_family_is_active(auth: Auth<User>, request: Request, next: Next) -> laravel::Result<Response> {
    let family = request
        .session()
        .ok()
        .and_then(|session| session.get::<String>(handoff::FAMILY));

    if let Some(family) = family
        && handoff::is_revoked(&family).await?
    {
        auth.logout().await?;
    }

    Ok(next.run(request).await)
}

/// Sends guests to Accounts to sign in, then back to the page they asked for.
///
/// Products don't share session cookies, so the framework's `Authenticate` can't carry the
/// destination across hosts; the URL is rebuilt from the configured product host, never from
/// the request's `Host`...
#[middleware]
pub async fn require_sign_in(auth: Auth<User>, request: Request, next: Next) -> laravel::Result<Response> {
    if auth.check().await? {
        return Ok(next.run(request).await);
    }

    let Some(product) = products::current(&request) else {
        laravel::abort!(404);
    };
    let path = request
        .uri()
        .path_and_query()
        .map_or("/", |path| path.as_str())
        .to_owned();
    let destination = if request.method().as_str() == "GET" {
        products::url(product, &path)
    } else {
        products::url(product, "/")
    };
    let accounts = route!(
        crate::products::accounts::handlers::authorizations::show,
        "return" = destination
    )?;

    Ok(inertia::location(accounts)?.into_response())
}

/// Keeps the App behind the Terms and Privacy Policy in effect now, on every request, so sessions that already exist
/// and remembered sign-ins are covered too, not only new hand-offs from Accounts. It sends the user to Accounts to
/// review them, and Accounts' own pages (settings, export, deletion, sign-out) never pass through here, so a user who
/// declines can't be sent round in a loop.
#[middleware]
pub async fn require_current_terms(auth: Auth<User>, request: Request, next: Next) -> laravel::Result<Response> {
    let Some(user) = auth.user().await? else {
        return Ok(next.run(request).await);
    };
    if TermsAcceptance::is_current(&user).await? {
        return Ok(next.run(request).await);
    }

    let path = request
        .uri()
        .path_and_query()
        .map_or("/", |path| path.as_str())
        .to_owned();
    let destination = if request.method().as_str() == "GET" {
        products::url(Product::App, &path)
    } else {
        products::url(Product::App, "/")
    };
    let review = crate::products::accounts::handlers::terms_acceptances::review_url(&destination, &user)?;

    Ok(inertia::location(review)?.into_response())
}

/// Administration needs the administrator role on every request, and a sign-in to
/// administration within the last eight hours...
#[middleware]
pub async fn require_administrator(auth: Auth<User>, request: Request, next: Next) -> laravel::Result<Response> {
    const MAXIMUM_AGE_SECONDS: i64 = 8 * 60 * 60;

    let user = auth.user().await?.or_abort(401)?;
    if !user.is_administrator().await? {
        laravel::abort!(403, "Your account doesn't have access to CareerDocket administration.");
    }

    let authorized_at = request.session()?.get::<i64>(handoff::AUTHORIZED_AT).unwrap_or(0);
    if laravel::now().timestamp().as_second() - authorized_at > MAXIMUM_AGE_SECONDS {
        auth.logout().await?;
        let destination = products::url(Product::Admin, "/");
        let accounts = route!(
            crate::products::accounts::handlers::authorizations::show,
            "return" = destination
        )?;

        return Ok(inertia::location(accounts)?.into_response());
    }

    Ok(next.run(request).await)
}

/// Redirects `www.` to the canonical website host, keeping the path and query.
#[middleware]
pub async fn canonical_host(request: Request, next: Next) -> laravel::Result<Response> {
    let domains = DomainSettings::current();

    if normalize_host(&request.host()).is_some_and(|host| host == domains.www_host()) {
        let path = request
            .uri()
            .path_and_query()
            .map_or("/", |path| path.as_str())
            .to_owned();
        let location = products::url(Product::Website, &path);

        return Ok((StatusCode::MOVED_PERMANENTLY, [("location", location)]).into_response());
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

/// Asks search engines not to index deployments other than production. Robots directives are a courtesy that
/// well-behaved crawlers follow, not access control.
#[middleware]
pub async fn discourage_indexing(request: Request, next: Next) -> Response {
    let response = next.run(request).await;

    if Deployment::current().is_indexable() {
        return response;
    }

    response.with_header("x-robots-tag", "noindex, nofollow")
}

pub use canonical_host as CanonicalHost;
pub use discourage_indexing as DiscourageIndexing;
pub use ensure_account_is_active as EnsureAccountIsActive;
pub use ensure_family_is_active as EnsureFamilyIsActive;
pub use require_administrator as RequireAdministrator;
pub use require_current_terms as RequireCurrentTerms;
pub use require_sign_in as RequireSignIn;
pub use security_policy as SecurityPolicy;
