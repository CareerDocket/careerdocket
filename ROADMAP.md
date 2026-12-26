# Roadmap

Status as of December 2026. "Done" means implemented and covered by tests; "partial" means usable with known gaps.

## Initial release acceptance criteria

| # | Criterion | Status |
|---|---|---|
| 1 | Register and authenticate securely | Done |
| 2 | Create a job search campaign | Done |
| 3 | Add an employer | Done |
| 4 | Save an employment opportunity | Done |
| 5 | Record a submitted application | Done |
| 6 | Update application status | Done |
| 7 | View application status history | Done |
| 8 | Record employer communications | Done |
| 9 | Distinguish automated acknowledgments from human responses | Done |
| 10 | Record employment barriers | Done |
| 11 | Record agency referrals | Done |
| 12 | Document reasons for not pursuing opportunities | Done |
| 13 | Schedule and record interviews | Done |
| 14 | Track follow-up reminders | Done (in-app; email opt-in needs a configured mailer) |
| 15 | View accurate basic analytics | Done |
| 16 | Generate a monthly employment search report | Done (printable HTML; browser print-to-PDF) |
| 17 | Export application information | Done (CSV, XLSX, full JSON) |
| 18 | Maintain control of personal information | Done |
| 19 | Delete the account and associated data | Done |
| 20 | Run in a supported deployment environment | Partial: beta (careerdocket.dev) and production (careerdocket.org) are deployed without databases yet; the first production release is pending |

## Next (before the first production release)

- Server-side PDF generation (evaluate `spatie-laravel-pdf` and its renderer dependencies on Laravel Cloud).
- CSV/XLSX import with column mapping, preview, duplicate detection and row-level errors (`spatie-simple-excel` reader).
- Document uploads with private storage and versioning (`spatie-laravel-medialibrary`); version references exist today.
- Tags (`spatie-laravel-tags`) and saved filters.
- Honeypot on registration (`spatie-laravel-honeypot`), suspicious login notices, health endpoints
  (`spatie-laravel-health`), backups (`spatie-laravel-backup`), schedule monitoring.
- Security improvement, with the email delivery work: redact password reset tokens from technical logs. A reset link's
  path carries its single-use token, which request logging records when debug logging is on.
- Before the first production release: set `CAREERDOCKET_OPERATOR_NAME` and `CAREERDOCKET_LEGAL_CONTACT` in production
  (it won't start without them now that the Privacy Policy and Terms are approved), and confirm production's hosting,
  database and email providers match the Privacy Policy (`docs/legal.md`).
- Rendered-page accessibility checks (axe) and a documented manual keyboard review; static `jsx-a11y` lint runs in CI.
- Browser end-to-end tests for critical workflows.

## Later

Email and calendar integrations, browser extension, public API, organization accounts with consent-based sharing,
agency portal, institutional reporting, optional managed hosting. Billing is out of scope until there's a genuine need.
