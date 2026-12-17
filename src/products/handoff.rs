//! Signing in to a product through Accounts.
//!
//! Session cookies are host-only, so a session on Accounts doesn't authenticate App or Admin.
//! After signing in, Accounts issues a *grant*: a random, single-use code that expires in a
//! minute and is bound to one product. The browser carries only the code to that product's
//! callback. The destination is retained only for the lifetime of the grant. A callback never
//! replaces an existing product session.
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
use crate::products::{Destination, terms_review};

pub const FAMILY: &str = "auth.family";
pub const AUTHORIZED_AT: &str = "auth.authorized_at";

const GRANT_LIFETIME_SECONDS: i64 = 60;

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

/// A failed hand-off cannot resume a prior identity or recover a private destination.
fn product_home(product: Product) -> String {
    if product == Product::App {
        Destination::dashboard().url()
    } else {
        crate::products::url(product, "/")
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

    let existing = auth.user().await?;
    let Some(grant) = redeem(code, product).await? else {
        return inertia::location(if existing.is_some() {
            product_home(product)
        } else {
            crate::products::url(Product::Website, "/")
        });
    };

    if let Some(existing) = existing {
        let session = request.session()?;
        if existing.id != grant.user_id || session.get::<String>(FAMILY).as_deref() != Some(grant.family.as_str()) {
            return inertia::location(product_home(product));
        }

        // Same account and family: keep the existing session, including its remember choice and age.
        let destination = crate::products::url(product, &grant.path);
        if product == Product::App && !TermsAcceptance::is_current(&existing).await? {
            return inertia::location(terms_review::review_url(Product::App, &destination, &existing)?);
        }
        return inertia::location(destination);
    }

    if is_revoked(&grant.family).await? {
        return inertia::location(crate::products::url(Product::Website, "/"));
    }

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
        return inertia::location(terms_review::review_url(Product::Accounts, &destination, &user)?);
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
