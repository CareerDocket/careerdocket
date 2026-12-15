# 9. Terms acceptance records and server-controlled document versions

**Status:** proposed (2026-12-14; revised before merging to enforce acceptance at the App boundary), pending maintainer
review with the draft legal documents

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
  on their next App request.
- **Enforced at the App boundary, not only at the hand-off.** Acceptance of the documents in effect now is required
  before any protected App functionality, and existing sessions and remembered sign-ins are not exempt. One check,
  `TermsAcceptance::is_current`, runs in three places: the `RequireCurrentTerms` middleware on every protected App
  route; grant redemption, so a grant issued before new documents took effect can't start a session after; and
  Accounts' `/authorize`, before a grant is issued. Users without a current acceptance go to
  `/terms-acceptances/create` in Accounts. Account settings, the JSON export, deletion, sign-out, sign-in and recovery
  are outside the App's protected routes and stay available without accepting, so declining can't cause a redirect
  loop. Suspension is checked before acceptance. Administration is not gated.
- **Rollback preserves the gate.** A build without the gate can't be a rollback target for the App: middleware in a
  newer build enforces nothing while an older build serves requests. Roll back only to releases that include the gate,
  never across a change to a document's version (roll forward with a revert instead), and otherwise stop serving the
  App and Accounts hosts until such a release is deployed: a build without the gate registers accounts without an
  agreement and exports no acceptance history (docs/legal.md).
- **Version changes are cutovers.** An acceptance records the versions shown only if the Website, Accounts and the App
  run the same release, so a release that changes a document version is deployed with no overlap between releases.
- **The review is bound to the account that started it.** Accounts and the App keep separate sessions, so each
  redirect to review names the account the App or grant was serving, and the review form and its continuation to
  `/authorize` carry the account shown. Accounts shows no form, records nothing and issues no grant while a different
  account is signed in to it; the user logs out and signs in as the right account.
- **The version in effect ships with the build.** We considered managing it in the database, independent of
  application rollback, and rejected it for now: the document text is part of the build, so a stored version could name
  text the running build doesn't have. The rollback rules prevent a rollback from silently reverting the documents in
  effect.
- **Operators supply their own identity.** `CAREERDOCKET_OPERATOR_NAME` and `CAREERDOCKET_LEGAL_CONTACT` are optional;
  when unset, the documents say the details haven't been provided rather than guessing.

## Consequences

- Changing a document's `version` is a product decision: once the release is deployed, every user reviews the documents
  again on their next App request, mid-session included.
- Every protected App request runs one indexed existence query on `terms_acceptances`.
- App tests sign in with users who have accepted (`UserFactory::accepted_terms`); the default factory user has accepted
  nothing, like an account created before the Terms existed.
- Releases that change a document's version constrain rollback and must be deployed as a cutover, as described above.
- Acceptance rows are deleted with the account. If the operator needs to keep proof of acceptance after deletion, that
  needs a privacy decision and a new ADR.
- Self-hosted operators edit the page text and versions in their own copy; nothing calls a central service.
