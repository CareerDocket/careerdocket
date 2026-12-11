# Dependency compatibility

| Dependency | Version | Notes |
|---|---|---|
| Rust | 1.99 (MSRV in `Cargo.toml`) | |
| `laravel-rust` | 0.3.0 | Starter kit pinned `0.3`; `Cargo.lock` records 0.3.0. Upgrade only with the `upgrading-laravel-rust` skill |
| `spatie-laravel-permission` | 0.1.5 | Requires `laravel-rust` ≥0.3. Teams disabled; `administrator` role only |
| `spatie-laravel-activitylog` | 0.2.5 | Requires `laravel-rust` ≥0.3. Provider registers its own migration |
| `spatie-simple-excel` | 1.0.2 | CSV/XLSX writing. Text cells are literal in XLSX; CSV cells are neutralized by CareerDocket |
| Node | 22.18+ / 24+ | |
| `@inertiajs/react` | ^3.8 | |
| Tailwind CSS | ^4.3 | |
| Vite Plus | 1.8.0 | |
| PostgreSQL | 18 (CI, development) | SQLite is not yet supported: queries are portable, but untested |

All listed crates are MIT licensed. `Cargo.lock` and `package-lock.json` are committed.

Evaluated but not yet installed (installed only when their feature is built): `spatie-laravel-pdf`,
`spatie-laravel-medialibrary`, `spatie-laravel-tags`, `spatie-laravel-query-builder`, `spatie-calendar-links`,
`spatie-laravel-honeypot`, `spatie-laravel-suspicious-login`, `spatie-laravel-csp`, `spatie-laravel-health`,
`spatie-laravel-backup`, `spatie-db-dumper`, `spatie-laravel-schedule-monitor`. As of 2026-12-11 each exists on
crates.io under MIT and declares compatibility with `laravel-rust` 0.3.
