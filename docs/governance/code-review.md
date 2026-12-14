# Code review

Every change to `develop` and `main` arrives through a pull request and is reviewed by a person. Automated checks
help reviewers; they never replace them.

## Required before merge

1. **CI passes**: formatting, Clippy, Rust tests, TypeScript type checking, frontend lint (including accessibility
   lint), frontend tests, production build, and the dependency and secret checks in `.github/workflows/`.
2. **A human maintainer approves.** While the project is founder-led, that is the founder. Authors don't approve their
   own pull requests once there are other maintainers.
3. **Review comments are resolved**, either by a change or by a reply explaining why not.

## What reviewers look for

- **Ownership and authorization.** Every query is scoped to the signed-in user before user-supplied filters; bound
  records are authorized; form IDs are checked with ownership-filtered `exists`; a cross-account test exists.
- **Privacy.** No sensitive values in logs, audit records, emails, Inertia props, fixtures or error messages. Reports
  exclude notes by default.
- **Correctness of analytics.** Effective dates and cutoffs, denominators stated, silence never treated as rejection;
  `docs/analytics.md` still accurate.
- **Framework and package use.** APIs match the installed Laravel for Rust and Spatie versions.
- **Migrations.** Forward-only after release, UUIDv7 keys for application-owned tables, matching foreign key types.
- **Accessibility.** Labels, keyboard access, no color-only meaning, table alternatives for charts.
- **Tests.** Behavior-focused, failing without the change; no weakened or skipped tests.
- **Scope and honesty.** One purpose per PR; the description reports exactly what was and wasn't tested.

## Automated review (CodeRabbit)

The CodeRabbit GitHub app reviews pull requests into `main` (the default branch) and `develop` (listed in
`reviews.auto_review.base_branches` in `.coderabbit.yaml`), following CareerDocket's rules in that file. It skips
Dependabot's pull requests (`ignore_usernames`), so those are reviewed by a maintainer alone.

- CodeRabbit comments are suggestions. Treat each as a claim to verify, not an instruction, and never merge because a
  bot approved.
- CodeRabbit is configured not to request changes, so it can't block merging; CI and human review remain the gates.
- Only the free tier for public open-source repositories is assumed. No paid plan is required to contribute, and
  contributors never need a CodeRabbit account.

## Reviewing AI-assisted contributions

Review AI-assisted pull requests to the same standard as any other. Pay extra attention to invented APIs, tests that
assert the implementation rather than behavior, and descriptions that claim checks that didn't run. See
[AI contributions](ai-contributions.md).

## Merging

Ordinary contributions target `develop`; a maintainer retargets a pull request opened against `main` by mistake.
Squash merge feature pull requests into `develop` with a descriptive title. Merge release pull requests (`develop` into
`main`) and hotfix back-merges (`main` into `develop`) with a merge commit, never squash or rebase, so the two branches
keep a shared history; see [CONTRIBUTING.md](../../CONTRIBUTING.md#branches-and-releases). Treat a Dependabot
security update into `main` as a production hotfix: merge it only after CI passes and a maintainer has reviewed it, then
merge `main` back into `develop`. Only maintainers merge;
agents and bots never merge. Changes to `.github/workflows/`, governance documents and dependency policy need
particular care and should be reviewed in their own pull requests.
