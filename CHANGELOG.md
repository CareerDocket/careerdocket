# Changelog

All notable changes to CareerDocket are documented here. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/).

## [Unreleased]

### Added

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
