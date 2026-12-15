# Upstream contribution opportunities

Each item needs a minimal reproduction before an issue or pull request, and only with the maintainer's authorization.

## Filed

| Project | Issue | Effect on CareerDocket |
|---|---|---|
| inertiajs/inertia | [#3434](https://github.com/inertiajs/inertia/issues/3434): the `title` callback receives HTML-encoded text and its return value is parsed as HTML | Titles use a fixed product name (`resources/js/lib/title.ts`) instead of `APP_NAME`, so no configured text passes through the callback |

## Not yet filed

| Project | Observation | Possible contribution |
|---|---|---|
| laravel/rust | Copying a freshly built project to another directory reuses stale artifacts with the old `CARGO_MANIFEST_DIR` | Docs note, or CLI scaffolding directly into an existing empty directory (`--force` is PHP-only) |
| laravel/rust | `#[validate(required_unless(field, a, b))]` accepts only one value | Accept several values, as PHP's rule does |
| laravel/rust | Long generated index names are silently truncated by PostgreSQL | Warn when a generated index name exceeds 63 bytes |
| spatie/laravel-permission-rust | `HasRoles` helpers resolve the integer-keyed `PermissionRegistrar`, so they can't serve UUID accounts | Document this, or make the helpers generic over the registered `RoleModel` |
| laravel/rust | `Redirect::intended` stores the destination in a host-only session, so it can't follow a sign-in on another subdomain | Docs guidance for multi-domain sign-in, or an `Authenticate` option to pass the intended URL as a validated parameter |
| laravel/rust | `route!` fails when a handler serves two URIs, which is easy to hit with domain groups | Document it next to domain routing, or allow a primary URI |
| spatie/simple-excel-rust | CSV formula-injection handling is left to applications | Optional writer setting to neutralize formula prefixes |
