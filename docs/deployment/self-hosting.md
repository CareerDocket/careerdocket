# Self-hosting

CareerDocket runs as one binary plus PostgreSQL. You need a web server process, a queue worker, and the scheduler.

## With Docker Compose

```sh
cp .env.example .env
# Set APP_ENV=production, APP_DEBUG=false, APP_URL=https://your.host,
# SESSION_SECURE_COOKIE=true and a strong POSTGRES_PASSWORD.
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
Migrations are forward-only.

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
