# Security Policy

## Supported versions

CareerDocket is pre-release. Security fixes are made on the `main` branch.

## Reporting a vulnerability

Please **do not** open a public issue. Use GitHub's private vulnerability reporting ("Report a vulnerability" on the
repository's Security tab). Include steps to reproduce and the impact you observed. Never include real users' data in a
report.

We aim to acknowledge reports within five business days and will credit reporters who wish to be named.

## Security model

- Every domain record belongs to one account; cross-account access returns `404` (see `tests/isolation.rs`).
- Passwords are hashed with bcrypt; login, registration, password reset and verification are rate limited.
- Sessions use HttpOnly, SameSite=Lax cookies, secure when `APP_URL` is HTTPS; changing a password signs out other
  sessions. Inertia history encryption prevents restoring pages after logout.
- CSRF protection, a strict Content Security Policy in production, and `X-Frame-Options`, `Referrer-Policy` and
  `Permissions-Policy` headers.
- Security events (sign-ins, failures, password changes, suspensions, administrator changes, account deletion) are
  recorded with Spatie Activitylog without sensitive values.
- CSV exports neutralize spreadsheet formulas.
