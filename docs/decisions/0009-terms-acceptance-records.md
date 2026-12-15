# 9. Terms acceptance records and server-controlled document versions

**Status:** proposed (2026-12-14), pending maintainer review with the draft legal documents

## Context

Before the first production release, CareerDocket needs public Terms of Service and a Privacy Policy, a required Terms
agreement at registration, and a record of which version each account accepted. Documents will change, existing
accounts were created before any Terms existed, and a user who declines new Terms must still be able to export and
delete their data. Self-hosted installations must be able to publish their own documents without depending on a
central service.

## Decision

- **Versions live on the server.** `src/legal.rs` defines each document's version, status and dates. The pages read
  them from shared props, and forms submit the versions they displayed. The server accepts only the current versions,
  so a user is never recorded as accepting a version they weren't shown. Timestamps come from `laravel::now()`.
- **A dedicated table.** `terms_acceptances` (UUIDv7 key, `user_id` with `ON DELETE CASCADE`) stores one row per
  acceptance: Terms version, the Privacy Policy version presented with it, context (`registration` or `review`) and
  `accepted_at`. We chose a table over columns on `users` because it keeps history (rows are only added), keeps legal
  fields off the authentication model, and lets a new document version be detected with one query.
- **Acknowledgment is not consent.** The Privacy Policy version is recorded as presented. There is no optional
  processing to consent to, and the agreement never bundles reminder emails or anything else optional.
- **No retroactive acceptance.** The migration creates an empty table. Existing accounts are asked to review the Terms
  the next time Accounts hands them to the App.
- **Review at the hand-off.** `authorizations::show` sends users without an acceptance of the current versions to
  `/terms-acceptances/create`. Account settings, JSON export and deletion stay available without accepting.
- **Operators supply their own identity.** `CAREERDOCKET_OPERATOR_NAME` and `CAREERDOCKET_LEGAL_CONTACT` are optional;
  when unset, the documents say the details haven't been provided rather than guessing.

## Consequences

- Changing a document's `version` is a product decision: every user reviews the documents again the next time Accounts
  hands them to the App.
- The check runs at the hand-off, so an App session that already exists keeps working until it ends, and a
  remembered App sign-in can outlive the session without passing through Accounts again. Checking on every
  App request would close that gap at the cost of a query per request and changes to every App test; revisit if
  material changes ever need to take effect mid-session.
- Acceptance rows are deleted with the account. If the operator needs to keep proof of acceptance after deletion, that
  needs a privacy decision and a new ADR.
- Self-hosted operators edit the page text and versions in their own copy; nothing calls a central service.
