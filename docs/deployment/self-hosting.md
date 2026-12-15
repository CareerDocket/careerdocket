# Self-hosting

CareerDocket runs as one binary plus PostgreSQL. You need a web server process, a queue worker, and the scheduler.

## Host names

CareerDocket serves four products from one process, each on its own host. Set `CAREERDOCKET_BASE_DOMAIN` (for example
`careers.example.org`) and point these DNS names at your server or reverse proxy:

| Product | Host |
|---|---|
| Website | `careers.example.org` (and `www.careers.example.org`, which redirects) |
| Accounts | `accounts.careers.example.org` |
| App | `app.careers.example.org` |
| Admin | `admin.careers.example.org` |

A wildcard record (`*.careers.example.org`) plus the bare name covers them all. Override any one host with
`CAREERDOCKET_<PRODUCT>_HOST`; values are host names only, without scheme, port or path. The application refuses to
start if two products share a host or `SESSION_DOMAIN` is set. Your TLS certificate must cover every host. Set
`APP_URL` to the website URL (`https://careers.example.org`).

**Limitation:** a single-host deployment (everything under one name with path prefixes) is not supported yet. Don't
try to emulate it by giving every product the same host; validation rejects that because the host decides which
product answers.

## Deployment environment

`CAREERDOCKET_ENVIRONMENT` says what kind of deployment this is: `production` (the default when unset), `beta`,
`staging`, `demo` or `local`. A real installation sets `production`: `.env.example` sets `local` for development, so
change it when you copy that file (an unset variable also means `production`). For a copy that people test with, set
`beta`, `staging` or `demo` (keeping `APP_ENV=production`): every page then shows a banner asking for fictional data
only, and responses ask search engines not to index the site (`X-Robots-Tag: noindex, nofollow` and a robots meta
tag). Those robots directives are a request to crawlers, not access control. Give a test copy its own database, keys
and mail credentials, and never load production data into it.

## Your legal documents

Your installation is operated by you, not by CareerDocket's maintainers, who never receive or control its data. You are
responsible for your own privacy practices, data retention, terms and infrastructure providers. The Privacy Policy and
Terms of Service in this repository are approved for CareerDocket's own hosted service; review them before relying on
them. Because they are approved, a production installation (`CAREERDOCKET_ENVIRONMENT=production`, the default) won't
start until `CAREERDOCKET_OPERATOR_NAME` and `CAREERDOCKET_LEGAL_CONTACT` are set.

Set `CAREERDOCKET_OPERATOR_NAME` and `CAREERDOCKET_LEGAL_CONTACT` (an email address or an `https://` URL) so the
documents name you. To publish your own text, edit `resources/js/pages/website/{PrivacyPolicy,TermsOfService,Security}.tsx`
and version and approve them in `src/legal.rs`. A new Terms version asks registered users to accept it on their next
App request, including those already signed in (see [legal.md](../legal.md#versions-and-approval)). Terms acceptance
is recorded only in your own database.

## With Docker Compose

```sh
cp .env.example .env
# Set APP_ENV=production, CAREERDOCKET_ENVIRONMENT=production, APP_DEBUG=false, APP_URL=https://your.host,
# CAREERDOCKET_BASE_DOMAIN=your.host, SESSION_SECURE_COOKIE=true and a strong POSTGRES_PASSWORD.
docker compose build
docker compose run --rm web careerdocket key:generate --show   # put the value in APP_KEY
docker compose up -d postgres
docker compose run --rm web careerdocket migrate --force
docker compose up -d
```

The web service listens on `127.0.0.1:${APP_PORT:-8000}`. Put a TLS-terminating reverse proxy (Caddy, nginx, Traefik)
in front of it and point its health check at `GET /up`. If the proxy runs on another host, list its address with
`middleware.trust_proxies([...])` in `src/app.rs` so client IPs and HTTPS are detected correctly.

Containers run as an unprivileged user with a read-only root filesystem, no capabilities and `no-new-privileges`.
Secrets come from `.env` at runtime and are never baked into the image.

### Persistent data

| Volume | Contents |
|---|---|
| `postgres` | All application data |
| `storage` | Logs and (future) private uploads |

## Without Docker

```sh
cargo build --release && npm ci && npm run build
```

Copy `target/release/careerdocket`, `public/`, `resources/views/` and `storage/` to the server, run
`careerdocket migrate --force`, then run `careerdocket` and `careerdocket queue:work` under systemd and add:

```
* * * * * cd /srv/careerdocket && ./careerdocket schedule:run >> /dev/null 2>&1
```

## Upgrades

Back up the database, deploy the new build, run `careerdocket migrate --force`, then restart the web server and worker.
Migrations are forward-only. To go back to an earlier build, follow the rules in
[legal.md](../legal.md#deploying-and-rolling-back): don't serve the App or Accounts from a build without the Terms
acceptance gate, and don't go back across a change to a legal document's version. Deploy a release that changes a
document version with every instance stopped, so old and new builds never serve traffic together.

## Backups

Application-managed backups (`spatie-laravel-backup`) are not yet integrated. Until they are:

```sh
docker compose exec postgres pg_dump -U careerdocket -Fc careerdocket > careerdocket-$(date +%F).dump
```

Store dumps encrypted and outside public locations. **Verify restores**, for example into a scratch database:

```sh
createdb careerdocket_restore_test && pg_restore -d careerdocket_restore_test careerdocket-YYYY-MM-DD.dump
```

Decide and publish how long backups are kept: deleted accounts remain in backups until those expire.

## Single-user installations

A single person can run the same stack on a home server or VPS. SQLite support is planned but not yet tested.
