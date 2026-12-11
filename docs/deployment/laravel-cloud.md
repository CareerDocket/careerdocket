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
8. Custom domain and HTTPS are configured in Cloud; Cloud's proxy is trusted automatically.
9. Point health checks at `/up`.
10. Verify: register an account, verify the email, record an application, run a report.

Object storage is not needed until document uploads ship. Rollback: redeploy the previous commit; migrations are
forward-only, so schema changes must remain backward compatible for one release.
