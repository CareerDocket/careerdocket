# 8. Products on subdomains, with one identity

**Status:** accepted (2026-12-11)

## Context

CareerDocket started as a single web application. Its roadmap adds an agency portal, a job marketplace, an employer
product and an API, while the job-seeker application must stay free, private and self-hostable. We wanted clear
boundaries between these audiences without the cost of separate services, especially on a 512 MiB Laravel Cloud Flex
instance.

## Decision

### Products, not services

CareerDocket is one modular monolith: one binary, one PostgreSQL database, shared models, services and identity. HTTP
interfaces are organized by **product**, each answering on its own host:

| Product | Default host | Status |
|---|---|---|
| Website | `careerdocket.org` | Implemented: public home page |
| Accounts | `accounts.careerdocket.org` | Implemented: sign-in, registration, recovery, verification, account settings, export, deletion |
| App | `app.careerdocket.org` | Implemented: all employment management |
| Admin | `admin.careerdocket.org` | Implemented: aggregates, account suspension, security events |
| Agency, Jobs, Employers, Api | `agency.`, `jobs.`, `employers.`, `api.` | Reserved: hosts defined and validated, no routes |

`src/config/domains.rs` defines the `Product` enum and `DomainSettings` (one base domain, optional per-product host
overrides). Hosts are validated at startup: names only (no scheme, port or path), valid labels, no duplicates, no
product on the `www` host. `Product::IMPLEMENTED` separates built products from reserved ones.

Each product lives in `src/products/<product>/` with `routes.rs` and `handlers/`, and registers its routes inside a
native Laravel for Rust domain group (`route.domain(host).group(..)`) in `src/products/mod.rs`. A handler belongs to
exactly one product; the framework's URL generation requires it. Pages follow the same split under
`resources/js/pages/<product>/`, which keeps the Inertia convention of resolving pages from `resources/js/pages`.

Docs, status and demonstration sites are deployments, not products.

### One identity, centralized in Accounts

There is one `users` table. Signing in, registration, password recovery, verification and account-wide settings
(name, email, password, timezone, language, currency, date format, appearance, export, deletion) live in Accounts.
Product-specific settings stay in their product: the App's job-search and reminder preferences are at `/preferences`.
Authentication never implies access to a product: each product checks its own authorization.

### Host-only sessions and a sign-in hand-off

Session cookies are **host-only**. A parent-domain cookie (`SESSION_DOMAIN=.careerdocket.org`) would be sent to every
subdomain, including independently hosted docs or status pages, and to a demo deployment on the same domain. The
application refuses to start when `SESSION_DOMAIN` is set.

Products therefore receive users from Accounts through a hand-off (`src/products/handoff.rs`):

1. A guest on App or Admin is redirected to `accounts…/authorize?return=<the page they asked for>`. The return URL is
   rebuilt from the configured product host, not the request's `Host`.
2. Accounts signs them in if needed, then validates `return`: only an absolute URL that starts with an implemented
   product's exact origin followed by `/` is accepted; anything else falls back to the App dashboard. This rules out
   open redirects through look-alike hosts, user-info (`https://app.example@evil.test`) and protocol-relative paths.
3. Accounts checks product authorization: a verified email for the App; the administrator role plus a password
   confirmed within 15 minutes for Admin.
4. Accounts stores a **grant** in the cache under the SHA-256 of a random 64-character code: user, product, path,
   sign-in family and remember choice. It expires after 60 seconds, and the destination expires with it.
5. The browser goes to `<product>/auth/callback?code=…`. Only the code is in the URL; no session ID, user ID or
   destination.
6. The product redeems the code once (`cache::pull` plus an atomic `cache::add` marker defeats concurrent replay),
   checks that the grant is for this product and not expired, refuses suspended accounts and revoked families,
   logs a guest in (which regenerates the session ID), and redirects to the stored path. An existing product session
   is never replaced: a grant for that account and family continues without another login. A failed callback returns
   to the product home if signed in, or the Website if a guest; it never recovers an expired destination or silently
   starts another sign-in. Production requires HTTPS for the hand-off.

Redirects between products use `inertia::location`, so Inertia visits perform a full page load instead of a
cross-origin XHR.

### Coordinated sign-out

Every session created from one sign-in shares a random **family** ID. Signing out of any product, or deleting the
account, revokes the family in the cache for longer than the session lifetime, and `ensure_family_is_active` ends
every session of that family on its next request. Signing out also rotates remember-me tokens, so remembered
sessions on other devices end too.

### Administration

Admin routes require a sign-in, the Spatie `administrator` role on every request, and a hand-off within the last
eight hours; older sessions are signed out and sent back through Accounts with password confirmation. Administrators
still cannot open other users' employment records.

### Trusted and canonical hosts

`DomainSettings::trusted_hosts()` configures the framework's trusted hosts; in production, any other `Host` gets `400`.
Reserved products' hosts are trusted but serve no routes (`404`). `www.<base>` is redirected (`301`) to the Website
with its path and query. Product detection normalizes the host (lowercase, no port, no trailing dot).

## Alternatives considered

- **Shared parent-domain session cookie.** Simplest, but exposes the session to every subdomain and to any future
  service hosted on one. Rejected.
- **OAuth 2.0 / OpenID Connect provider in Accounts.** The standard answer for many clients, but heavy for four
  first-party products in one binary. The hand-off follows the same principles (single-use, short-lived, audience-bound
  codes) and can be replaced by OIDC if third-party clients arrive.
- **Path prefixes on one host** (`/app`, `/accounts`). Avoids DNS setup but blurs boundaries and shares one cookie
  across products. Not implemented; see self-hosting limitations.
- **Separate services per product.** Rejected: more memory, deployments and network calls with no benefit at this size.

## Consequences

- Local development needs host entries for `careerdocket.test` subdomains (README).
- Self-hosting requires one DNS name per implemented product (four), or wildcard DNS. A single-host mode would need
  explicit routing with non-conflicting path prefixes and a separate URL scheme; it is not implemented, and must not be
  faked by giving every product the same host, which validation rejects.
- Framework `Authenticate` is used inside Accounts; App and Admin use `RequireSignIn`, because the framework's
  intended-URL redirect lives in a host-only session. The App's authenticated Terms review uses `Authenticate`
  because an expired review session should start afresh, not forward the old review URL.
- Laravel Cloud serves all four products from one environment with four custom domains.
- A demo deployment (for example `CAREERDOCKET_APP_HOST=demo.careerdocket.org`) must use its own `APP_KEY`, database,
  cache, storage, `SESSION_COOKIE` name and mail configuration. Host-only cookies plus a different `APP_KEY` mean
  production sessions are neither sent to nor accepted by it.
