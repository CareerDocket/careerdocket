# CareerDocket

**Every application. Every response. Every opportunity.**

CareerDocket is an open-source, privacy-first employment management platform. It tracks job applications like other
trackers do, and goes further: it records whether employers actually respond (and whether that response came from a
person or an automated system), documents the barriers that keep people from otherwise suitable jobs, and measures how
well employment assistance services and referrals work. It produces clear, reproducible reports for the job seeker and,
when they choose, for the counselors and agencies helping them.

> **Status:** pre-release (0.1, under active development for a first usable release in January 2027). See
> [ROADMAP.md](ROADMAP.md) for what's done and what isn't.

## The problem

Job seekers can submit dozens of applications without a meaningful reply, meet the same barriers again and again (a
driving requirement, a personal vehicle, a certification), and still struggle to show anyone, including vocational
rehabilitation counselors and placement agencies, what actually happened. CareerDocket makes that record accurate,
private, and easy to share on the user's terms.

## Who it helps

People who are unemployed or seeking advancement, recent graduates, people with disabilities, vocational rehabilitation
participants, and the career counselors, agencies, career centers and coaches who work with them. The first release
focuses on individuals; organization features are planned around explicit, revocable consent.

## Features (implemented)

- Accounts: registration, email verification, login with rate limiting, password reset and change, sign-out of other
  sessions on password change, account suspension, account deletion with all records, full JSON data export.
- Job search campaigns with targets and campaign analytics.
- Private employer directory with contacts and per-account duplicate detection.
- Opportunities, separate from applications, with detailed requirements (including the difference between driving as
  part of the job and getting to a fixed workplace) and documented reasons for not pursuing.
- Applications with 20 statuses, free transitions and reopening, an atomic status history with effective and recorded
  times, and a chronological activity timeline with backdating and corrections.
- Employer responsiveness: automated vs. human vs. unclassified communication, time-to-response, threshold-based
  classifications in factual language. Silence is never treated as rejection.
- Interviews (multiple per application) with downloadable `.ics` calendar files.
- Employment assistance providers and activities, referrals with suitability, and referral effectiveness metrics.
- Employment barriers with default and user-defined categories, stated vs. inferred basis, and their effect.
- Reminders: automatic follow-up and interview reminders, custom reminders, idempotent processing, opt-in email.
- Dashboard with filters (date range, campaign, employer, source, provider, employment type, workplace, status),
  accessible charts with table alternatives.
- Eight report types with section selection, employer/provider exclusion, note inclusion and contact redaction; printable
  HTML (print or save as PDF from the browser).
- CSV and Excel exports of applications, with spreadsheet formula-injection protection.
- Minimal administration: aggregate statistics, health, security audit log, account suspension. Administrators cannot
  open users' employment records.

See [ROADMAP.md](ROADMAP.md) for planned work such as server-side PDF, imports, document uploads and organization accounts.

## Architecture

CareerDocket is a modular monolith built with the official [Laravel for Rust](https://laravel.com/rust/docs) framework
(`laravel-rust` 0.3.0), Inertia v3, React, TypeScript and Tailwind CSS v4, on PostgreSQL. Read
[docs/architecture.md](docs/architecture.md), [docs/analytics.md](docs/analytics.md) and the
[decision records](docs/decisions/).

## Development setup

Requirements: Rust 1.99+, Node 22.18+/24+, Docker (for the development database).

```sh
cp .env.example .env
cargo run -- key:generate        # writes APP_KEY to .env
docker compose -f compose.dev.yaml up -d
npm ci
cargo run -- migrate
cargo run -- db:seed             # optional: fictional demo account demo@careerdocket.test
npm run dev                      # server, queue worker and Vite
```

Open http://localhost:8000. The demo account's password is `demo-password-123`; it holds invented data only.

## Testing

```sh
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test                        # needs the development database running
npm run types:check
npm run check
npm run build
```

Tests run against isolated copies of the database, so they never touch your development data.

## Self-hosting

A production `Dockerfile` and `compose.yaml` (web, queue worker, scheduler, PostgreSQL) are included. See
[docs/deployment/self-hosting.md](docs/deployment/self-hosting.md).

## Laravel Cloud

See [docs/deployment/laravel-cloud.md](docs/deployment/laravel-cloud.md). Cloud is optional; CareerDocket never requires it.

## Security and privacy

CareerDocket stores confidential employment information. Every record belongs to one account, and every query is
scoped to it before any filter is applied; other users' records return `404`. There is no third-party analytics,
advertising, tracking or AI service. Report vulnerabilities as described in [SECURITY.md](SECURITY.md). Privacy and
retention decisions are documented in [docs/privacy.md](docs/privacy.md).

## Contributing

Contributions are welcome. Read [CONTRIBUTING.md](CONTRIBUTING.md) and the [Code of Conduct](CODE_OF_CONDUCT.md).
Contributors using AI agents should read [AGENTS.md](AGENTS.md).

## License

[MIT](LICENSE.md).
