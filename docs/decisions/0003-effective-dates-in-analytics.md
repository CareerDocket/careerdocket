# 3. Effective dates and cutoffs in analytics

**Status:** accepted (2026-12-11)

## Context

Users often record applications and responses after the fact. Reports for past periods must be reproducible.

## Decision

Analytics include records by their effective dates and exclude events after the period's cutoff, computed in the user's
timezone. `created_at` is never used to decide inclusion. Historical status comes from the status history.

## Consequences

Backdated entries appear in the right month. A report regenerated later can change only if the user records or corrects
events dated within the period, which is the intended behavior for corrections.
