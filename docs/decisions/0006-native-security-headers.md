# 6. Native security headers middleware

**Status:** accepted (2026-12-11)

## Decision

A small `security_policy` middleware sets a strict Content Security Policy (production only), `Referrer-Policy`,
`Permissions-Policy` and `Cross-Origin-Opener-Policy`; the framework adds `X-Frame-Options` and `nosniff`. Inertia's page
data is a non-executable JSON script, so `script-src 'self'` works without nonces.

## Alternatives considered

`spatie-laravel-csp` (0.1.1). It's a good fit once we need per-route policies or nonces; adopting it is tracked in the
roadmap.
