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
