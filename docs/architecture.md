# Architecture

CareerDocket is a modular monolith on the official Laravel for Rust framework (`laravel-rust` 0.3.0). It follows the
starter kit's layout; domains are separated by module rather than by service.

## Layout

| Path | Contents |
|---|---|
| `src/app.rs` | Providers (Spatie Permission, Activitylog), password rule, auth guard, routing, middleware |
| `src/routes/web.rs` | All browser routes, grouped by guest, authenticated, verified and admin |
| `src/http/handlers/` | Resource handlers (`index`/`create`/`store`/`show`/`edit`/`update`/`destroy`) and sub-resources such as `applications/status_changes.rs` and `completed_reminders.rs` |
| `src/http/middleware/` | Inertia shared props, suspended-account sign-out, security headers |
| `src/http/ownership.rs` | Helper for ownership-limited `exists` rules |
| `src/models/` | One file per model with its enums and policy (`owner_policy!` macro) and factory |
| `src/actions/` | Multi-step domain operations: submitting applications, status changes, reminder sync |
| `src/analytics.rs` | Metric computation (see [analytics.md](analytics.md)) |
| `src/reports.rs` | Report assembly on top of analytics |
| `src/exports.rs` | CSV/XLSX writing via Spatie Simple Excel |
| `src/jobs/` | `SendDueReminders`, scheduled every five minutes in `src/console/mod.rs` |
| `src/audit.rs` | Security events in Spatie Activitylog's `security` log |
| `src/support/` | Select-list choices and timezone helpers |
| `resources/js/` | Inertia pages, layouts and accessible UI components |
| `database/migrations/` | Forward-only Rust migrations compiled into the binary |

## Data model

```
users ─┬─ user_preferences (1:1)
       ├─ campaigns
       ├─ employers ── employer_contacts
       ├─ opportunities (employer, optional campaign)
       │     ├─ job_applications (opportunity, employer, optional campaign)
       │     │     ├─ application_status_changes (history: from, to, effective_at, recorded_by)
       │     │     ├─ application_activities (kind, response_type, occurred_at, optional contact)
       │     │     └─ interviews
       │     ├─ referrals (optional assistance_provider)
       │     └─ employment_barriers (category; opportunity and/or application)
       ├─ assistance_providers ── assistance_activities
       ├─ barrier_categories (user-defined; rows with NULL user_id are shared defaults)
       └─ reminders (optional application/interview; automation_key unique per user)
```

Every domain table carries `user_id` with `ON DELETE CASCADE`, so deleting an account removes everything it owns.
Child tables also carry `user_id`, which keeps ownership checks to one comparison and lets indexes lead with it.
Employer duplicate detection uses a unique `(user_id, normalized_name)` index, so it never crosses accounts.

`job_applications` is named to avoid confusion with the framework's `Application` type. Money uses `DECIMAL(12,2)`
mapped to `laravel::numeric::Decimal`. Timestamps are stored in UTC; calendar dates (submission, discovery, deadlines)
are `DATE` columns because users think in days.

## Authorization

- `Authenticate` + `RequireVerifiedEmail` protect all domain routes.
- Each owned model has a policy with a single `manage` ability that denies other users with `404`.
- Form inputs that name other records are validated with `Rule::exists(...).filter(Model::user_id.eq(user))` in a
  `ValidatesRequest::rules` hook, so a foreign ID is a validation error, never a silent cross-account link.
- Fill structs (`#[laravel::input(fills = ...)]`) prevent mass assignment of `user_id` and other columns.
- Administration uses Spatie Permission's `administrator` role, granted only via `admins:grant`. `AdminPolicy::access`
  denies with `404`. The first account is not promoted.

## Background work

Reminder sync runs inline after the relevant write (it's a few queries). Delivery runs in `SendDueReminders`, a queued
job scheduled every five minutes with `without_overlapping` and `on_one_runner`; each reminder is claimed by a
conditional `UPDATE ... WHERE notified_at IS NULL`, so overlapping runs cannot notify twice. Durable workflows were not
needed (see ADR 0004).

## Frontend

Inertia pages under `resources/js/pages/` mirror the handlers. Shared props carry only a user summary and display
preferences. Forms use Inertia's `<Form>` with uncontrolled inputs, so server validation errors appear next to fields.
