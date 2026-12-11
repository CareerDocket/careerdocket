# 1. Laravel for Rust modular monolith

**Status:** accepted (2026-12-11)

## Context

CareerDocket must be self-hostable by individuals and deployable to Laravel Cloud, with strong typing for a domain that
handles confidential data.

## Decision

Build a single binary on the official Laravel for Rust starter kit (`laravel-rust` 0.3.0) with Inertia + React. Separate
domains by module; no microservices, no separate REST API for the frontend.

## Consequences

One deployable artifact with compiled-in migrations. The framework is young (0.x), so APIs may change; we pin versions
and read the bundled docs for the installed version rather than assuming Laravel PHP behavior.
