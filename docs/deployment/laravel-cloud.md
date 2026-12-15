# Deploying to Laravel Cloud

> **Status (2026-12-14):** both environments are deployed, but neither has a PostgreSQL database attached yet, so
> registration, sign-in and the App don't work there. Beta answers at `careerdocket.dev` as
> `CAREERDOCKET_ENVIRONMENT=beta`, and production answers at `careerdocket.org`, still running `main` from before the
> first release. This guide records the intended configuration, following the framework's bundled deployment
> documentation for `laravel-rust` 0.3.0 and Laravel Cloud's own documentation; confirm each environment's actual
> settings in Laravel Cloud. Creating Cloud resources may incur charges.

## Environments

| Environment | Git branch | `CAREERDOCKET_ENVIRONMENT` | `CAREERDOCKET_BASE_DOMAIN` | Data |
|---|---|---|---|---|
| Production | `main` | `production` | `careerdocket.org` | Real user accounts |
| Beta | `develop` | `beta` | `careerdocket.dev` | Fictional demonstration data only |

Each Laravel Cloud environment deploys from the Git branch configured for it, and push to deploy is on by default, so
merging into `develop` will update beta and merging a release into `main` will update production. The branch workflow
is described in [CONTRIBUTING.md](../../CONTRIBUTING.md#branches-and-releases).

Each environment serves every implemented product from its own hosts:

| Product | Production | Beta |
|---|---|---|
| Website | `careerdocket.org` (`www.` redirects here) | `careerdocket.dev` (`www.` redirects here) |
| Accounts | `accounts.careerdocket.org` | `accounts.careerdocket.dev` |
| App | `app.careerdocket.org` | `app.careerdocket.dev` |
| Admin | `admin.careerdocket.org` | `admin.careerdocket.dev` |

## Setting up an environment

These steps apply to both environments. Values that differ are in the next two sections.

1. Connect the repository in Laravel Cloud and create the environment for its branch.
2. Add a managed **PostgreSQL** database and attach it (Cloud provides `DATABASE_URL`).
3. Build commands:
   ```sh
   cargo build --release
   npm ci && npm run build
   ```
4. Deploy commands:
   ```sh
   careerdocket migrate --force
   ```
5. Environment variables: `APP_NAME=CareerDocket`, `APP_ENV=production` (on beta too), `APP_DEBUG=false`, `APP_URL`,
   `CAREERDOCKET_ENVIRONMENT`, `CAREERDOCKET_BASE_DOMAIN`, `CAREERDOCKET_OPERATOR_NAME` and
   `CAREERDOCKET_LEGAL_CONTACT` once the operator is decided ([legal.md](../legal.md)), `SESSION_DRIVER=database`, `SESSION_ENCRYPT=true`, `CACHE_STORE=database` (shared across instances), mail settings.
   Cloud sets `APP_KEY` and the listen address, and gives each environment its own key. Leave `SESSION_DOMAIN` unset.
6. Queues: either run a worker with `QUEUE_CONNECTION=database`, or enable the `sqs` feature (already enabled in
   `Cargo.toml`) and set `QUEUE_CONNECTION=cloud` for managed queues.
7. Enable the **Scheduler** toggle. The reminder job uses `on_one_runner`, so multiple instances are safe with a shared
   cache store.
8. Custom domains: add the environment's five hosts from the table above to the same environment and create the DNS
   records Cloud shows. No extra compute is needed for additional hosts. Cloud's proxy is trusted automatically and
   provides HTTPS, which the sign-in hand-off requires in production mode.
9. Point health checks at `/up`.
10. Verify: register an account, verify the email, record an application, run a report.

Object storage is not needed until document uploads ship.

## Production

- Branch `main`; `CAREERDOCKET_ENVIRONMENT=production`, `CAREERDOCKET_BASE_DOMAIN=careerdocket.org`,
  `APP_URL=https://careerdocket.org`. Production shows no environment banner and sends no robots restrictions.
- Never run the demo seeder (`db:seed`) here.
- The Privacy Policy and Terms of Service are drafts. Approve them, after the essential decisions in
  [legal.md](../legal.md#essential-before-launch), before the release that first deploys them here. Set
  `CAREERDOCKET_OPERATOR_NAME` and `CAREERDOCKET_LEGAL_CONTACT` first: a production server won't start with approved
  documents and no operator.
- Deploys happen when a release or hotfix pull request is merged into `main`, and each release is tagged. Merging a
  Dependabot security update into `main` also deploys to production, so it gets the same review as a hotfix.
- Rollback: redeploy the previous release tag. Migrations are forward-only, so schema changes must remain backward
  compatible for one release. Never roll back to a release from before the App's Terms acceptance gate, and never across
  a change to a legal document's version: roll forward with a revert instead. If no acceptable release can be deployed,
  remove the App and Accounts domains from the environment until one can. A release that changes a legal document's
  version is deployed as a cutover, with no overlap between releases. See
  [legal.md](../legal.md#deploying-and-rolling-back).
- Back up the production database and decide how long backups are kept; see
  [self-hosting](self-hosting.md#backups) for what that means for deleted accounts.

## Beta

- Branch `develop`; `CAREERDOCKET_ENVIRONMENT=beta`, `CAREERDOCKET_BASE_DOMAIN=careerdocket.dev`,
  `APP_URL=https://careerdocket.dev`. The environment is set explicitly; CareerDocket never guesses it from the host
  name, and an unset value means production.
- **Identified as beta.** Every page of every product (Website, Accounts, App and Admin) shows a "CareerDocket Beta"
  banner asking for fictional data only and warning that records may be reset without notice.
- **Not indexed.** Every response carries `X-Robots-Tag: noindex, nofollow` and every page a matching robots meta tag.
  These only ask well-behaved search engines to stay away. They are not access control: anything private on beta is
  protected by sign-in, as on production. There is deliberately no `robots.txt` that disallows crawling, because
  crawlers that can't fetch a page never see its `noindex`.
- **Isolated infrastructure.** Beta is its own environment with its own database, cache, queue, storage, `APP_KEY`,
  `SESSION_COOKIE` name, secrets and mail settings. Don't share or reuse production's resources: when creating beta
  by replicating production, choose a new database and a new cache, not shared ones.
- **Fictional demonstration data only.** Seed beta with `careerdocket db:seed --force` (beta runs with
  `APP_ENV=production`, so the command otherwise asks for confirmation). It creates the fictional
  `demo@careerdocket.test` account, whose password is published in the source, so never run it on production.
  Never copy, sync or restore production records, database dumps or backups into beta, not even temporarily or
  "anonymized" by hand. Reproduce production problems with invented data instead.
- Beta administrators are granted on beta separately; production roles don't carry over.
- `careerdocket.org` and `careerdocket.dev` are different sites, and sessions are host-only and encrypted with each
  environment's own `APP_KEY`, so a production session is never sent to or accepted by beta.
- `.dev` domains are HTTPS-only in browsers, which matches Cloud's HTTPS.

**Outbound email.** CareerDocket never contacts employers, contacts or anyone other than the account holder: it sends
only email verification, password reset and opt-in reminder emails, each to the account's own address. Beta can
therefore use a real mail service so testers can verify their accounts, but give it its own sender and credentials, not
production's. Any future feature that contacts third parties must stay disabled unless `CAREERDOCKET_ENVIRONMENT` is
`production`.

**Before inviting testers:** anyone can register on beta. The banner asks for fictional data, but it can't stop
someone entering real details, so tell testers too, and reset beta data periodically.
