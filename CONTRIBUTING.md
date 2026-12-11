# Contributing to CareerDocket

Thank you for helping. CareerDocket handles sensitive employment information, so correctness, privacy and
accessibility come first.

## Getting started

Follow the development setup in the [README](README.md). Run the full check suite before opening a pull request:

```sh
cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test
npm run types:check && npm run check && npm run build
```

## Guidelines

- Read [AGENTS.md](AGENTS.md); its conventions apply to human contributors too.
- Keep handlers resource-oriented and lean; put multi-step operations in `src/actions/`.
- Add tests for every behavior change. New endpoints need unauthenticated, cross-account, invalid-input and happy-path
  coverage.
- Migrations are forward-only. Never edit a migration that has shipped in a release.
- Never commit real job applications, correspondence, documents or credentials. Use invented data.
- Significant architectural decisions get an ADR in `docs/decisions/`.
- Note user-visible changes in `CHANGELOG.md` under "Unreleased".

## Reporting issues

Use the issue templates. For security problems, follow [SECURITY.md](SECURITY.md) instead of opening a public issue.
