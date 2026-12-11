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
