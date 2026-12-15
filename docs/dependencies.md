# Dependency compatibility

| Dependency | Version | Notes |
|---|---|---|
| Rust | 1.99 (MSRV in `Cargo.toml`) | |
| `laravel-rust` | 0.3.0 | Starter kit pinned `0.3`; `Cargo.lock` records 0.3.0. Upgrade only with the `upgrading-laravel-rust` skill |
| `spatie-laravel-permission` | 0.1.5 | Requires `laravel-rust` ≥0.3. Teams disabled; `administrator` role only. Uses the app-owned `models::Role` and `models::Permission` with UUID keys and `ModelKey = Uuid` (package-supported), so every key in its tables is a UUID; the package's `HasRoles` helpers assume integer IDs and are not used |
| `spatie-laravel-activitylog` | 0.2.5 | Requires `laravel-rust` ≥0.3. Provider registers its own migration. Subject and causer IDs are text, so UUIDs work unchanged |
| `spatie-simple-excel` | 1.0.2 | CSV/XLSX writing. Text cells are literal in XLSX; CSV cells are neutralized by CareerDocket |
| `url` | 2.5 | Already in the tree through the framework; used directly to validate configured URLs (`CAREERDOCKET_DONATION_URL`). MIT or Apache-2.0 |
| Node | 22.18+ / 24+ | |
| `@inertiajs/react` | ^3.8 | |
| Tailwind CSS | ^4.3 | |
| Vite Plus | 1.8.0 | |
| PostgreSQL | 18 (CI, development) | SQLite is not yet supported: queries are portable, but untested |

All listed crates are MIT licensed (`url` is MIT or Apache-2.0). `Cargo.lock` and `package-lock.json` are committed.

Evaluated but not yet installed (installed only when their feature is built): `spatie-laravel-pdf`,
`spatie-laravel-medialibrary`, `spatie-laravel-tags`, `spatie-laravel-query-builder`, `spatie-calendar-links`,
`spatie-laravel-honeypot`, `spatie-laravel-suspicious-login`, `spatie-laravel-csp`, `spatie-laravel-health`,
`spatie-laravel-backup`, `spatie-db-dumper`, `spatie-laravel-schedule-monitor`. As of 2026-12-11 each exists on
crates.io under MIT and declares compatibility with `laravel-rust` 0.3.

When Media Library or Tags are installed, check how their polymorphic `model_id` columns are typed and use the
package's UUID option (for example `uuid_morphs`) so they match UUID models.

## Licence allowlist

CareerDocket is MIT licensed. Dependencies must use one of these licences, enforced in CI by `cargo deny check`
(`deny.toml`), `.github/scripts/check-npm-licenses.mjs` and GitHub's dependency review on pull requests:

| Licence | Notes |
|---|---|
| MIT, MIT-0, ISC, 0BSD | Permissive |
| Apache-2.0, Apache-2.0 WITH LLVM-exception | Permissive with patent grant |
| BSD-2-Clause, BSD-3-Clause, Zlib, BSL-1.0, CC0-1.0 | Permissive |
| Unicode-3.0, CDLA-Permissive-2.0 | Data licences used by Unicode and certificate crates |
| MPL-2.0 | File-level copyleft. Allowed for unmodified dependencies (today only `lightningcss`, a build tool). Modifying MPL files requires publishing those files' changes |

GPL, LGPL, AGPL, SSPL and other network or strong copyleft licences are not allowed. Adding a licence to this list
requires an RFC ([decision-making](governance/decision-making.md)).

`cargo deny check` reports one expected warning: `color-rs2` (through `spatie-simple-excel`) has no licence field in its
manifest; cargo-deny identifies its `LICENSE` file as Apache-2.0.
