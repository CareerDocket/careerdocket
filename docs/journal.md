# Development journal

Source material for the planned article "Building CareerDocket: An Open-Source Job Application Tracker with Laravel
Rust and Laravel Cloud". Entries record what actually happened.

## 2026-12-11: Foundation to first usable build

- Scaffolded with `laravel new careerdocket --rust` (Laravel CLI 0.5.1), which produced `laravel-rust` 0.3.0, Inertia v3,
  React 19, Tailwind 4 and Vite Plus. The starter ships agent skills and bundled docs for the exact framework version;
  `node .agents/skills/writing-laravel-rust-apps/scripts/docs-path.mjs` locates them. The starter has no auth pages, so
  login, registration, reset and verification were written from `authentication.md`, `passwords.md` and `verification.md`.
- Copying a scaffolded project between directories left stale build artifacts that still pointed at the old path
  (tests connected to the default database). Touching `src/app.rs` forced a rebuild. Worth a docs note upstream.
- Typed models, fill structs and `ValidatesRequest::rules` made per-user ownership checks concise:
  `Rule::exists(Employer::id).filter(Employer::user_id.eq(user_id))`.
- Route model binding infers the parameter from the model name (`{employer_contact}`, `{employment_barrier}`), so
  `resource!` with a shorter module name doesn't bind; those routes are registered explicitly.
- Two shallow nested resources named `activities` collided at `/activities/{activity}`; the router reports this clearly.
- PostgreSQL truncated a 64-character generated index name with a notice; long composite indexes are named explicitly.
- Bugs found by tests: adding calendar days to a UTC `Timestamp` errors in jiff (use hours), and an early analytics
  draft filtered by `created_at`, which would have dropped backdated applications from historical reports.
- Spatie crates (`permission` 0.1.5, `activitylog` 0.2.5, `simple-excel` 1.0.2) integrated without patches. Simple Excel
  documents that CSV text can still be interpreted as formulas, so CareerDocket neutralizes CSV cells itself.
- No Laravel Cloud deployment yet; no performance measurements yet.

## 2026-12-11: UUIDv7 identifiers

- Switched every application-owned key to UUIDv7 before the first release by editing the unreleased migrations
  (`table.uuid("id").primary()`, `foreign_uuid`). Models only needed `id: Uuid`; the framework generates version 7
  UUIDs on `create`, route binding returns `404` for malformed IDs, and typed `Uuid` form fields reject bad input.
- Sessions: the framework's `sessions.user_id` column had to become `uuid`, as its session guide describes.
- Spatie Permission's built-in `Role` assumes integer account IDs. The package supports UUID accounts through a custom
  `RoleModel` with `ModelKey = Uuid`, which also means resolving `Registrar<Role>` instead of the integer-keyed
  `HasRoles` convenience helpers. Spatie Activitylog needed nothing: its morph IDs are text.
- Follow-up: roles and permissions moved to UUIDv7 as well. The package accepts `Uuid` keys on application-owned
  `Role`/`Permission` models, and `migrate_for::<Role>` typed every pivot column to match with no other changes.
- The analytics and report code used `u64` IDs as map keys; the compiler found every place that needed `Uuid`.

## 2026-12-11: Products on subdomains

- Laravel for Rust's `route.domain(&str)` takes a runtime string and `with_routing` receives the final configuration,
  so product hosts come straight from `DomainSettings` with no custom dispatch.
- `route!` on a domain route takes the host from the domain and the scheme and port from the current request, which
  made cross-product links work unchanged on `:8000` locally. It fails if a handler is registered on two URIs, so
  `/` on App and Accounts became native `route.redirect` entries.
- Host-only sessions mean the framework's `Authenticate` + `Redirect::intended` can't carry a destination from App to
  Accounts; a small `RequireSignIn` middleware passes it as a validated `return` URL instead.
- `inertia::location` answers Inertia visits with `409` + `X-Inertia-Location`, which is what cross-origin redirects
  need. A test hit the asset-version `409` first, which looks identical unless you check the header's value.
- Enabling oxlint's `jsx-a11y` and `react` plugins found two impure `new Date()` calls during render; pages now read a
  server clock from shared props.
