//! Signing in to a product through Accounts.
//!
//! Session cookies are host-only, so a session on Accounts doesn't authenticate App or Admin.
//! After signing in, Accounts issues a *grant*: a random, single-use code that expires in a
//! minute and is bound to one product. The browser carries only the code to that product's
//! callback, which redeems it and starts its own session. The destination path stays on the
//! server, in the grant, and for ten minutes after the code expires the code still recovers that
//! destination (never a session), so a failed callback can return the browser there through
//! Accounts.
//!
//! Every session that descends from one sign-in shares a *family*. Signing out anywhere revokes
//! the family, and each product ends its session on its next request (`ensure_family_is_active`)...

use laravel::auth::Auth;
use laravel::cache;
use laravel::inertia::{self, HttpResponse};
use laravel::prelude::*;
use laravel::str::Uuid;
use laravel::time::{Timestamp, ToSpan};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

use crate::config::domains::Product;
use crate::models::{TermsAcceptance, User};
use crate::products::Destination;
use crate::products::accounts::handlers::{authorizations, terms_acceptances};

pub const FAMILY: &str = "auth.family";
pub const AUTHORIZED_AT: &str = "auth.authorized_at";

const GRANT_LIFETIME_SECONDS: i64 = 60;
/// How long after a code expires it still recovers its destination for the fallback.
const RECOVERY_SECONDS: i64 = 10 * 60;

#[derive(Debug, Serialize, Deserialize)]
pub struct Grant {
    pub user_id: Uuid,
    pub product: Product,
    pub path: String,
    pub family: String,
    pub remember: bool,
    pub issued_at: Timestamp,
}

/// Starts a new family for a fresh sign-in on Accounts.
pub fn start_family(session: &laravel::session::Session) -> laravel::Result<String> {
    let family = laravel::str::random(40);
    session.put(FAMILY, &family);

    Ok(family)
}

/// Issues a grant and returns the product callback URL that redeems it.
pub async fn issue(user: &User, product: Product, path: &str, family: &str, remember: bool) -> laravel::Result<String> {
    let code = laravel::str::random(64);
    let grant = Grant {
        user_id: user.id,
        product,
        path: path.to_owned(),
        family: family.to_owned(),
        remember,
        issued_at: laravel::now().timestamp(),
    };

    let key = grant_key(&code);
    // Where the grant goes, kept apart from the grant so a failed callback can recover it whether the grant expired,
    // was spent, or is being redeemed by another request at that moment.
    cache::put(
        &format!("{key}:destination"),
        serde_json::to_string(&(product, path))?,
        (GRANT_LIFETIME_SECONDS + RECOVERY_SECONDS).seconds(),
    )
    .await?;
    cache::put(&key, serde_json::to_string(&grant)?, GRANT_LIFETIME_SECONDS.seconds()).await?;

    let callback = match product {
        Product::App => route!(crate::products::app::handlers::sessions::create, code = &code)?,
        Product::Admin => route!(crate::products::admin::handlers::sessions::create, code = &code)?,
        other => laravel::abort!(500, "{other:?} doesn't accept sign-in grants"),
    };

    Ok(callback)
}

/// Redeems a grant for `product`, at most once.
pub async fn redeem(code: &str, product: Product) -> laravel::Result<Option<Grant>> {
    if code.len() != 64 || !code.chars().all(|c| c.is_ascii_alphanumeric()) {
        return Ok(None);
    }

    let key = grant_key(code);
    let Some(stored) = cache::pull::<String>(&key).await? else {
        return Ok(None);
    };

    // `pull` reads then deletes, so two racing redemptions could both read it; only one wins this...
    if !cache::add(&format!("{key}:redeemed"), true, (GRANT_LIFETIME_SECONDS * 2).seconds()).await? {
        return Ok(None);
    }

    let grant: Grant = serde_json::from_str(&stored)?;
    let age = laravel::now().timestamp().as_second() - grant.issued_at.as_second();

    Ok((grant.product == product && (0..=GRANT_LIFETIME_SECONDS).contains(&age)).then_some(grant))
}

/// The path a refused code was going to on `product`, if it was issued for it and expired no more than
/// `RECOVERY_SECONDS` ago (or was spent). Never a session: only where to send the browser next.
async fn refused_destination(code: &str, product: Product) -> laravel::Result<Option<String>> {
    if code.len() != 64 || !code.chars().all(|c| c.is_ascii_alphanumeric()) {
        return Ok(None);
    }
    let Some(stored) = cache::get::<String>(&format!("{}:destination", grant_key(code))).await? else {
        return Ok(None);
    };
    let (granted_for, path): (Product, String) = serde_json::from_str(&stored)?;

    Ok((granted_for == product).then_some(path))
}

/// Where to send a browser whose grant expired or was spent: back through Accounts to the same destination on this
/// product and, if this product is already signed in, for that same account, so a different account signed in to
/// Accounts since can't take over this session. Accounts validates both, as it does for every hand-off.
async fn fallback(product: Product, auth: &Auth<User>, code: &str) -> laravel::Result<String> {
    let destination = refused_destination(code, product)
        .await?
        .map(|path| crate::products::url(product, &path))
        .filter(|url| Destination::parse(url).is_some_and(|destination| destination.product == product));
    let account = auth.user().await?.map(|user| user.id.to_string());

    match (destination, account) {
        (Some(url), Some(account)) => route!(authorizations::show, "return" = url, "account" = account),
        (Some(url), None) => route!(authorizations::show, "return" = url),
        (None, Some(account)) => route!(authorizations::show, "account" = account),
        (None, None) => route!(authorizations::show),
    }
}

/// Completes sign-in on a product from a grant, or sends the browser back to Accounts.
pub async fn complete(
    product: Product,
    auth: Auth<User>,
    request: &Request,
    code: &str,
) -> laravel::Result<HttpResponse> {
    if laravel::config().app.env.is_production() && !request.is_secure() {
        laravel::abort!(400, "Sign-in requires HTTPS.");
    }

    let Some(grant) = redeem(code, product).await? else {
        return inertia::location(fallback(product, &auth, code).await?);
    };
    let Some(user) = User::find(grant.user_id).await? else {
        return inertia::location(crate::products::url(Product::Website, "/"));
    };
    if user.is_suspended() {
        laravel::abort!(403, "This account has been suspended.");
    }
    // A grant issued before new documents took effect must not start an App session without them. The grant is
    // already spent; Accounts issues a fresh one after the user accepts.
    if product == Product::App && !TermsAcceptance::is_current(&user).await? {
        let destination = crate::products::url(product, &grant.path);
        return inertia::location(terms_acceptances::review_url(&destination, &user)?);
    }

    auth.login(&user).remember(grant.remember).await?;

    let session = request.session()?;
    session.put(FAMILY, &grant.family);
    session.put(AUTHORIZED_AT, laravel::now().timestamp().as_second());

    inertia::location(crate::products::url(product, &grant.path))
}

/// Signs out of this product and revokes the whole family, so every product signs out.
pub async fn sign_out(auth: Auth<User>, request: &Request) -> laravel::Result<HttpResponse> {
    if let Some(family) = request.session()?.get::<String>(FAMILY) {
        revoke(&family).await?;
    }

    auth.logout().await?;

    inertia::location(crate::products::url(Product::Website, "/"))
}

pub async fn revoke(family: &str) -> laravel::Result<()> {
    let lifetime = laravel::config().session.lifetime;
    cache::put(&revoked_key(family), true, (lifetime.as_secs() as i64 + 3600).seconds()).await?;

    Ok(())
}

pub async fn is_revoked(family: &str) -> laravel::Result<bool> {
    Ok(cache::get::<bool>(&revoked_key(family)).await?.unwrap_or(false))
}

fn grant_key(code: &str) -> String {
    format!("auth:grant:{}", hex::encode(Sha256::digest(code.as_bytes())))
}

fn revoked_key(family: &str) -> String {
    format!("auth:family:{family}:revoked")
}
