# Changelog

All notable changes to CareerDocket are documented here. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/).

## [Unreleased]

### Changed

- Branch workflow: `develop` is the integration branch and `main` the default, stable production branch. Feature pull
  requests are squash merged into `develop`, releases merge into `main` with merge commits and are tagged there, and
  hotfixes (including security fixes, which are never held for a scheduled release) are merged back into `develop`.
  Documented the planned Laravel Cloud environments: production from `main` at `careerdocket.org` and an isolated beta
  with fictional data from `develop` at `careerdocket.dev` (both now deployed, with no databases attached yet).
- Products on subdomains (ADR 0008): Website, Accounts, App and Admin each register routes on their own host from
  `DomainSettings`, which is now validated at startup. Sign-in, registration, recovery, verification and account-wide
  settings moved to Accounts; job-search preferences stay in the App at `/preferences`. Products receive users from
  Accounts through a single-use, product-bound hand-off; sessions are host-only, signing out ends every session from
  the same sign-in, administration needs a recent password confirmation, and `www` redirects to the website.

- Repository governance: founder-led `GOVERNANCE.md` with a path to community governance, decision-making and RFC
  process, maintainer, code review and AI contribution policies, contributor and agent rules in `AGENTS.md`, and
  Copilot instructions pointing to them.
- CI: frontend unit tests, accessibility lint (`jsx-a11y`), dependency advisories and licence checks (cargo-deny,
  npm audit, dependency review), secret scanning (gitleaks), Dependabot, and actions pinned to commit SHAs.
- Pages read the time from a server-provided clock prop instead of the browser clock during render.

- Application-owned entities use native PostgreSQL `uuid` primary and foreign keys holding framework-generated
  UUIDv7 values (ADR 0007). Spatie Permission roles, permissions and
  assignments use UUID keys through app-owned `Role` and `Permission` models.

### Added

- Legal pages on the Website: the Privacy Policy (`/privacy`) and Terms of Service (`/terms`), approved by the
  maintainer as version 2026-12-15 and effective 2026-12-15, and a Security page (`/security`) kept up to date without
  versions. Plain-English text, a table of contents and a testing-environment notice on beta, staging and demo. Links
  in the website footer, sign-in and registration pages, account settings, the App and the Support page.
  `CAREERDOCKET_OPERATOR_NAME` and `CAREERDOCKET_LEGAL_CONTACT` name an installation's operator; unset, the documents
  show a placeholder, and a production server won't start with approved documents and no operator.
- Terms acceptance (ADR 0009): registration requires agreeing to the Terms of Service (an unchecked checkbox, validated
  on the server against the current version) and acknowledges the Privacy Policy. Acceptances are recorded with
  server-controlled versions and timestamps in a new append-only `terms_acceptances` table, shown in account settings
  and included in the JSON export. Existing accounts, which have no acceptance, and accounts that accepted an earlier
  version of the Terms must accept the current Terms before using the App (a Privacy Policy update doesn't ask again): the App's `RequireCurrentTerms` middleware checks
  every protected request, including existing and remembered sign-ins, and App hand-offs check on issuance and
  redemption. Existing App users review and accept in their current session, without another sign-in grant, and
  continue to the dashboard; users not yet signed in to the App review in Accounts first. A review form left open for
  a different account is refused. A failed sign-in callback returns to the public Website without restarting
  sign-in, and a matching Admin grant renews Admin authorization without replacing its session (ADR 0010). The JSON
  export and account deletion in Accounts never require accepting; deletion names the signed-in account and refuses a
  form left open for a different one. CSV and Excel downloads are offered on the App's Applications page and need the
  current Terms like the rest of the App.
- Public website: a redesigned homepage and pages for features, job seekers, employment assistance, about, open
  source, roadmap, community, support and FAQ, all on the Website product with a shared layout, responsive navigation,
  light and dark appearance, and screenshots of the fictional demonstration account. Pages have server-rendered
  titles, descriptions, canonical URLs and social sharing tags; `/sitemap.xml` lists only these public pages and
  `/robots.txt` points to it. An optional `CAREERDOCKET_DONATION_URL` adds a donation link.
- Deployment identification: `CAREERDOCKET_ENVIRONMENT` (production, beta, staging, demo or local; production when
  unset) is shared with every page. Beta, staging and demo show an accessible banner on every product asking for
  fictional data only, and every non-production deployment sends `X-Robots-Tag: noindex, nofollow` and a robots meta
  tag.
- Initial application built on the official Laravel for Rust starter kit (`laravel-rust` 0.3.0).
- Authentication: registration, email verification, login with throttling, password reset and change, logout,
  account suspension, account deletion and JSON data export.
- Campaigns, employers and contacts, opportunities with detailed requirements, applications with status history and an
  activity timeline, interviews with `.ics` downloads, assistance providers and activities, referrals, employment
  barriers with custom categories, and reminders with an idempotent scheduled job.
- Responsiveness analytics, dashboard with filters and accessible charts, eight printable report types, CSV and XLSX
  exports.
- Administration overview, account management, security audit log (Spatie Activitylog) and administrator roles
  (Spatie Permission) granted only from the console.
- Fictional demo data seeder, production Dockerfile and Compose file, CI workflow and documentation.
