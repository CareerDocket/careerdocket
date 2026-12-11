# 7. UUIDv7 identifiers for application-owned entities

**Status:** accepted (2026-12-11), before the first release

## Context

CareerDocket started with the starter kit's auto-incrementing `BIGINT` keys. Before anything was released or deployed,
we reconsidered identifiers for the long term: self-hosted installations exporting and importing data, future
integrations and APIs, possible distributed infrastructure, and a JavaScript frontend.

Running out of `BIGINT` values is **not** a reason for this change. A signed 64-bit key allows about 9.2 × 10¹⁸ rows;
a job seeker recording thousands of applications a year will never approach it, and neither will any plausible hosted
installation.

## Decision

Every application-owned table uses a native PostgreSQL `uuid` primary key holding a **UUIDv7**, and every foreign key
to those tables is `uuid` too. This covers users, user preferences, campaigns, employers, employer contacts,
opportunities, job applications, application status changes, application activities, interviews, assistance providers,
assistance activities, referrals, barrier categories, employment barriers and reminders, and the
Spatie Permission roles and permissions, which CareerDocket owns through `models::Role` and `models::Permission`. Future application-owned
models follow the same convention unless an ADR establishes an exception.

- Keys are generated **in the application** by Laravel for Rust's native support: a model whose key field is
  `laravel::str::Uuid` gets a time-ordered version 7 UUID from `create`. No UUID crate was added and no database
  function is required, so PostgreSQL 18's `uuidv7()` is not a dependency.
- Columns use the schema builder's `uuid`/`foreign_uuid`, which map to PostgreSQL's 16-byte `uuid` type, never
  `VARCHAR(36)`.
- Identifiers cross into JavaScript as hyphenated strings; TypeScript interfaces type them as `string`.
- `created_at` and `updated_at` remain the lifecycle timestamps. The time embedded in a UUIDv7 is never read by
  application code, and UUIDv7 is not treated as a global ordering: lists order by explicit columns with the ID only as
  a tie-breaker.

## Why UUIDv7

| Benefit | Notes |
|---|---|
| Globally unique generation | Keys can be created before insert, offline, or on several servers without coordination |
| Data portability | Records keep their identity when exported from one installation and imported into another, without remapping integer keys |
| Index locality | The leading 48-bit millisecond timestamp makes new keys mostly increasing, so B-tree inserts land near the right edge like a sequence. UUIDv4's random keys split pages across the whole index |
| Less enumeration | IDs aren't guessable sequences, so URLs don't reveal record counts or invite stepping through `/applications/1, 2, 3` |
| Consistency | One identifier format across routes, exports, future APIs and integrations |
| JavaScript safety | IDs are strings, so they can't lose precision as numbers above 2⁵³ |
| Native support | Laravel for Rust generates, binds, validates and route-binds `Uuid` keys |

## Alternatives considered

- **Keep `BIGINT`.** Smallest and fastest, but sequential, not portable across installations, and unsafe as JavaScript
  numbers beyond 2⁵³.
- **UUIDv4.** Portable and unguessable, but random insert order fragments indexes.
- **ULID.** Similar ordering properties; the framework supports it, but UUID has a native PostgreSQL type and wider
  tooling support.
- **BIGINT keys with a separate public UUID column.** Two identifiers per row, with the risk of exposing the wrong one.
- **Database-generated UUIDv7 (`uuidv7()`).** Requires PostgreSQL 18 and differs on SQLite; application generation is
  portable.

## Costs

- **Storage:** 16 bytes per key instead of 8, repeated in every foreign key and index. For CareerDocket's data
  volumes (thousands of rows per user) this is negligible.
- **Readability:** IDs are long in URLs and logs. Acceptable for an application whose URLs aren't typed by hand.

## Security considerations

- **Timestamp disclosure:** a UUIDv7 reveals its creation time to the millisecond. The records it identifies are
  visible only to their owner, who already sees their dates, so this reveals nothing new. Don't use UUIDv7 keys where
  creation time is sensitive to the viewer.
- **Not a secret:** UUIDs are identifiers, not capabilities. Authentication, `*Policy::manage` ownership checks and
  ownership-filtered `exists` rules still guard every record. A UUID must never serve as a token, password-reset value
  or share link secret.
- **Untrusted input:** IDs arrive as text. Route binding parses them with the column's type and returns `404` for
  malformed values; typed `Uuid` input fields reject malformed values as validation errors; lenient query filters
  drop them. `tests/identifiers.rs` covers each case.

## Framework and package exceptions

These tables keep their owners' defaults on purpose:

| Table | Key | Reason |
|---|---|---|
| `migrations` | integer | Framework migration history |
| `cache`, `cache_locks` | string keys | Framework cache store |
| `jobs`, `failed_jobs`, `job_batches`, `job_batch_jobs` | integer / string | Framework queue infrastructure; jobs carry no domain keys today |
| `sessions` | string `id` | Framework session ID. Its `user_id` column **is** `uuid`, as `session.md` prescribes for UUID users |
| `activity_log` | `BIGINT` `id`; text `subject_id`/`causer_id` | Spatie Activitylog stores polymorphic IDs as text so any key type works; UUIDs are stored in their hyphenated form |

Spatie Permission's tables are **not** an exception. The package supports UUID keys through application-owned models:
`models::Role` and `models::Permission` declare `id: Uuid`, and `RoleModel::ModelKey = Uuid` types the user column.
`migrate_for::<Role>` therefore creates `roles.id`, `permissions.id`, `role_has_permissions.{role_id, permission_id}`
and `model_has_{roles,permissions}.{role_id|permission_id, model_id}` as `uuid`. These relationship tables keep the
package's composite primary keys and cascading foreign keys.

## Migration strategy

No CareerDocket migration had been released or deployed, and the only data was the fictional demo account and
disposable test databases. The original migrations were therefore edited directly and the development database was
rebuilt with `migrate:fresh`; no conversion migrations were written. From the first public release, migrations are
immutable and changes go through forward migrations.
