# Deploying to Laravel Cloud

> CareerDocket has **not yet been deployed to Laravel Cloud**. This guide follows the framework's bundled deployment
> documentation for `laravel-rust` 0.3.0; it will be updated with real observations after the first deployment.
> Creating Cloud resources may incur charges.

1. Connect the repository in Laravel Cloud and create an environment.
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
5. Environment variables: `APP_ENV=production`, `APP_DEBUG=false`, `APP_URL`, `SESSION_DRIVER=database`,
   `SESSION_ENCRYPT=true`, `CACHE_STORE=database` (shared across instances), mail settings. Cloud sets `APP_KEY` and the
   listen address.
6. Queues: either run a worker with `QUEUE_CONNECTION=database`, or enable the `sqs` feature (already enabled in
   `Cargo.toml`) and set `QUEUE_CONNECTION=cloud` for managed queues.
7. Enable the **Scheduler** toggle. The reminder job uses `on_one_runner`, so multiple instances are safe with a shared
   cache store.
8. Custom domains: one environment serves every implemented product. Set `CAREERDOCKET_BASE_DOMAIN=careerdocket.org`
   and `APP_URL=https://careerdocket.org`, then add custom domains for `careerdocket.org`, `www.careerdocket.org`,
   `accounts.careerdocket.org`, `app.careerdocket.org` and `admin.careerdocket.org` to the same environment, and create
   the DNS records Cloud shows. No extra compute is needed for additional hosts. Leave `SESSION_DOMAIN` unset. Cloud's
   proxy is trusted automatically and provides HTTPS, which the sign-in hand-off requires in production.
9. Point health checks at `/up`.
10. Verify: register an account, verify the email, record an application, run a report.

Object storage is not needed until document uploads ship. Rollback: redeploy the previous commit; migrations are
forward-only, so schema changes must remain backward compatible for one release.

## Demonstration environment

Run a demo as a **separate** Cloud environment, never as hosts on the production one. Give it its own database,
cache, storage, `APP_KEY`, `SESSION_COOKIE` name and mail settings (use the `log` mailer so nothing reaches real
employers), and point its hosts somewhere distinct, for example `CAREERDOCKET_APP_HOST=demo.careerdocket.org` with
its own Website and Accounts hosts. Seed only fictional data. Production session cookies are host-only and encrypted
with the production `APP_KEY`, so they are neither sent to nor accepted by the demo.
