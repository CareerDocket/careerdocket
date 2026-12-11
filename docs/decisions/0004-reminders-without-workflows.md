# 4. Reminders with a scheduled job, not durable workflows

**Status:** accepted (2026-12-11)

## Decision

Follow-up and interview reminders are rows with a per-user unique `automation_key`, synchronized after each relevant
write. A queued job, scheduled every five minutes, claims due reminders with a conditional update and optionally emails.

## Alternatives considered

A durable workflow per application that sleeps until each threshold. It would add workflow tables and replay rules for
what is a simple time-based query, and would need cancellation whenever an application changes.

## Consequences

Idempotent, testable with time travel, no long-running sleeps. Responsiveness thresholds are computed on read, so they
need no background updates.
