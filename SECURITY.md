# Security Policy

CareerDocket stores confidential employment information. We take vulnerabilities seriously and appreciate responsible
disclosure.

## Supported versions

CareerDocket is pre-release. Security fixes are never held for the next scheduled release: they are prepared
privately, merged into `main` as a hotfix, tagged and released as soon as they are fixed and reviewed, then merged back
into `develop` (see [CONTRIBUTING.md](CONTRIBUTING.md#branches-and-releases)). Dependabot security updates open
against `main`, the default branch, and are handled the same way: each is a potential production hotfix that needs
passing CI and a maintainer's review before it merges, and is then merged back into `develop`. Once releases begin,
this section will list which versions receive fixes.

## Reporting a vulnerability

Please **do not** open a public issue, pull request, discussion or commit describing the problem.

Use GitHub's private vulnerability reporting: the "Report a vulnerability" button on the repository's Security tab.
(This must be enabled in the repository settings before the repository is published.) Include:

- what's affected and how to reproduce it,
- the impact you observed or expect,
- any suggested fix.

Never include real users' data. Use invented records to demonstrate the problem.

We aim to acknowledge reports within five business days, keep you informed, and credit reporters who want to be named.
While the project is founder-led, the founder handles reports.

## Scope

In scope: this repository's code, configuration, default deployment files and documentation that could lead to insecure
deployments. Out of scope: vulnerabilities in third-party hosting you operate yourself, social engineering, and denial
of service against installations you don't own. Don't test against installations you don't operate.

## AI tools

Don't paste unpublished vulnerability details into AI tools that retain or train on input. AI agents working in this
repository must route any security finding to a human maintainer rather than discussing it publicly.

## Security model

- Every domain record belongs to one account; cross-account access returns `404` (`tests/isolation.rs`). Record
  identifiers are UUIDv7 values and are never used as secrets or for authorization.
- Passwords are hashed with bcrypt; login, registration, password reset and verification are rate limited.
- Each product runs on its own host with host-only session cookies; products receive users from Accounts through a
  single-use, 60-second, product-bound hand-off code, and signing out ends every session from that sign-in
  (ADRs 0008 and 0010). Administration requires the administrator role and a recent password confirmation.
- Sessions use HttpOnly, SameSite=Lax cookies, secure when `APP_URL` is HTTPS; changing a password signs out other
  sessions. Inertia history encryption prevents restoring pages after logout.
- CSRF protection, a strict Content Security Policy in production, and `X-Frame-Options`, `Referrer-Policy` and
  `Permissions-Policy` headers.
- Security events (sign-ins, failures, password changes, suspensions, administrator changes, account deletion) are
  recorded with Spatie Activitylog without sensitive values.
- CSV exports neutralize spreadsheet formulas.
- CI runs dependency advisory and secret scans (`.github/workflows/security.yml`).
