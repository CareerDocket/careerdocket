# Contributing to CareerDocket

Thank you for helping. CareerDocket stores some of the most sensitive information in a person's working life, so
correctness, privacy and accessibility come first. Contributions of every size are welcome: bug reports, documentation,
accessibility feedback, translations of ideas into issues, code and reviews. You don't need permission to comment on
an issue, pull request or RFC.

## Before you start

- Read [AGENTS.md](AGENTS.md). Its rules apply to everyone, with or without AI tools.
- Search existing issues and pull requests. Comment on an issue before starting substantial work so effort isn't
  duplicated.
- Large or architectural changes start as an issue or an [RFC](docs/rfcs/README.md). See
  [decision-making](docs/governance/decision-making.md).

## Development setup

Follow the [README](README.md#development-setup). Tests need the development PostgreSQL container from
`compose.dev.yaml`.

## Branches and releases

CareerDocket has two long-lived branches, both protected:

| Branch | Purpose | Deployment |
|---|---|---|
| `develop` | Integration of finished work. Target of contributor pull requests. | Beta (`careerdocket.dev`) |
| `main` | Default branch. Stable production code, changed only through release and hotfix pull requests. | Production (`careerdocket.org`) |

See [docs/deployment/laravel-cloud.md](docs/deployment/laravel-cloud.md) for how each environment is configured.

- **Feature work.** Branch from `develop` and open your pull request into `develop`. GitHub suggests `main`, the
  default branch, so choose `develop` as the base when you open it; a maintainer will retarget it otherwise.
  Maintainers squash merge feature pull requests, so the pull request title becomes the commit message.
- **Releases.** A maintainer opens a release pull request from `develop` into `main` once the changes have been tested
  on beta, and merges it with a **merge commit**, never squash or rebase, so `main` and `develop` keep the same
  history. The release is then tagged on `main` (for example `v0.1.0`).
- **Hotfixes.** An urgent production fix is branched from `main`, merged into `main` by pull request and tagged as a
  patch release. It is then merged back into `develop` with a pull request from `main` into `develop` (a merge commit,
  not squash), so the next release can't undo it.
- **Security fixes are never held for the next scheduled release.** They ship as hotfixes as soon as they're fixed
  and reviewed. Report and discuss them privately as described in [SECURITY.md](SECURITY.md), never in a public
  branch, issue or pull request before the fix is released.
- **Dependency updates.** Dependabot opens version update pull requests against `develop`, through `target-branch`
  in `.github/dependabot.yml`. GitHub reads that file only from the default branch, so it must also be on `main`.
  Dependabot **security** update pull requests always target the default branch, `main`, and `target-branch` can't
  change that. Because `target-branch` names a non-default branch, the ecosystem options in `dependabot.yml` (such as
  `ignore` rules and pull request limits) apply only to version updates, not to security updates.
- **Dependabot security updates are potential production hotfixes.** A maintainer reviews each one like any hotfix:
  all CI and security checks must pass and a person reviews the change and its release notes before merging. CodeRabbit
  skips Dependabot pull requests, so the human review is not optional. After it merges into `main`, merge `main` back
  into `develop` with a merge commit.
- **Protection.** Both branches require a pull request, all CI and security checks to pass and review conversations
  to be resolved, and refuse force pushes and deletion. GitHub Actions checks every pull request, and CodeRabbit
  reviews pull requests into both branches (see [code review](docs/governance/code-review.md)).

## Making a change

- Keep each pull request to one purpose. Put CI changes, dependency bumps and refactors in their own pull requests.
- Follow the conventions in `AGENTS.md`: resource-oriented handlers, ownership checks on every record, UUIDv7 keys,
  forward-only migrations, accessible components.
- Add tests that fail without your change. New endpoints need cross-account coverage in `tests/isolation.rs`.
- Never commit real job applications, correspondence, resumes, credentials or other personal data. Invent fixtures.
- Note user-visible changes in `CHANGELOG.md` under "Unreleased" and keep `ROADMAP.md` accurate.

## Checks

Run what applies to your change and report the results honestly in the pull request:

```sh
cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test
npm run types:check && npm run check && npm test && npm run build
cargo deny check   # if you changed dependencies
```

## AI-assisted contributions

AI assistance is welcome. You remain accountable for everything you submit, must verify framework and package APIs,
and should disclose substantial AI assistance in the pull request. Read
[docs/governance/ai-contributions.md](docs/governance/ai-contributions.md).

## Review

Pull requests are reviewed by a maintainer and must pass CI. Automated review comments are suggestions to evaluate.
See [docs/governance/code-review.md](docs/governance/code-review.md).

## Licensing

CareerDocket is MIT licensed. By contributing, you agree that your contribution is licensed under the MIT license and
that you have the right to submit it. New dependencies need a licence on the allowlist in
[docs/dependencies.md](docs/dependencies.md#licence-allowlist).

## Reporting problems

Use the issue templates for bugs and feature requests. Report security vulnerabilities privately as described in
[SECURITY.md](SECURITY.md), and conduct concerns as described in the [Code of Conduct](CODE_OF_CONDUCT.md).
