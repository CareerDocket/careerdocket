# Upstream contribution opportunities

Nothing has been filed upstream. Each item needs a minimal reproduction before an issue or pull request, and only with
the maintainer's authorization.

| Project | Observation | Possible contribution |
|---|---|---|
| laravel/rust | Copying a freshly built project to another directory reuses stale artifacts with the old `CARGO_MANIFEST_DIR` | Docs note, or CLI scaffolding directly into an existing empty directory (`--force` is PHP-only) |
| laravel/rust | `#[validate(required_unless(field, a, b))]` accepts only one value | Accept several values, as PHP's rule does |
| laravel/rust | Long generated index names are silently truncated by PostgreSQL | Warn when a generated index name exceeds 63 bytes |
| spatie/simple-excel-rust | CSV formula-injection handling is left to applications | Optional writer setting to neutralize formula prefixes |
