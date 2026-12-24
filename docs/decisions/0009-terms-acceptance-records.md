# 9. Terms acceptance records and server-controlled document versions

**Status:** proposed (2026-12-14; revised before merging to enforce acceptance at the App boundary, and on 2026-12-15
to separate the Privacy Policy and Security page from Terms acceptance). The maintainer approved the Terms of Service
and Privacy Policy it governs on 2026-12-15 (version `2026-12-15`).

## Context

Before the first production release, CareerDocket needs public Terms of Service and a Privacy Policy, a required Terms
agreement at registration, and a record of which version each account accepted. Documents will change, existing
accounts were created before any Terms existed, and a user who declines new Terms must still be able to export and
delete their data. Self-hosted installations must be able to publish their own documents without depending on a
central service. CareerDocket is free, early-stage and open source, so the process should be proportionate: accurate
documents the maintainer can approve, not an enterprise legal programme.

## Decision

- **Versions live on the server.** `src/legal.rs` defines the Terms' and Privacy Policy's version, status and dates.
  The pages read them from shared props, and forms submit the versions they displayed. The server accepts only the
  current versions, so a user is never recorded as accepting Terms, or being shown a policy, they didn't see.
  Timestamps come from `laravel::now()`.
- **Only the Terms are accepted.** Acceptance is required for the current Terms version. The Privacy Policy version is
  recorded as presented with each acceptance, but a new Privacy Policy version doesn't ask anyone to accept the Terms
  again: privacy changes are communicated by notice, and if a change ever needs consent, that needs its own mechanism.
- **The Security page isn't a versioned document.** It describes how the software works, nobody accepts it, and it is
  updated with the code it describes; it has only a last-updated date.
- **The maintainer approves.** Approval is setting `Status::Approved`, an effective date and a new version; no external
  legal sign-off is required, though legal advice is recommended. The only automated safeguards are the ones that stop
  an incomplete document being published: an approved document may contain no `<Placeholder>` (tests/legal.rs), and a
  production server won't start with an approved document that lacks an effective date or with no operator name and
  contact configured (`legal::publication_problems`).
- **A dedicated table.** `terms_acceptances` (UUIDv7 key, `user_id` with `ON DELETE CASCADE`) stores one row per
  acceptance: Terms version, the Privacy Policy version presented with it, context (`registration` or `review`) and
  `accepted_at`. A table rather than columns on `users` keeps history (rows are only added) and keeps legal fields off
  the authentication model.
- **Acknowledgment is not consent.** There is no optional processing to consent to, and the agreement never bundles
  reminder emails or anything else optional.
- **No retroactive acceptance.** The migration creates an empty table. Existing accounts accept the Terms on their next
  App request.
- **Enforced at the App boundary, not only at the hand-off.** One check, `TermsAcceptance::is_current`, runs in three
  places: the `RequireCurrentTerms` middleware on every protected App route (covering existing sessions and remembered
  sign-ins); grant redemption, so a grant issued before new Terms took effect can't start a session; and Accounts'
  `/authorize`, before a grant is issued. Account settings, the JSON export, deletion, sign-out, sign-in and recovery
  stay available without accepting, so declining can't cause a redirect loop. Suspension is checked first.
  Administration is not gated.
- **Review is a prerequisite, not a destination.** A signed-in App user reviews and accepts on the App host, in the
  same session, and continues to the App dashboard. Accounts reviews before a new App sign-in and continues through
  the ordinary `/authorize` hand-off to the dashboard. Both use the same acceptance logic, recorded against the
  authenticated user. The requested page isn't carried through the review, blocked requests aren't replayed and
  accepting never starts a download; users reopen the page they wanted. The form carries the signed-in account's
  identifier and is refused with a validation error if it doesn't match, so a form left open across a sign-out and
  sign-in can't accept for the new account. CareerDocket doesn't support switching between accounts, so there is no
  mismatch screen and no account parameter on review or hand-off URLs. Review routes are authenticated but not
  Terms-gated.
- **Sign-in callbacks preserve existing product sessions.** This updates the hand-off in
  [ADR 0008](0008-products-and-subdomain-routing.md). Grants are single-use, expire after 60 seconds along with their
  destinations, and cannot be used by revoked families or suspended accounts. If a product already has a session, a
  grant for the same account and family can continue to its destination without logging in again. A valid matching
  Admin grant also renews the Admin authorization timestamp. Wrong-account, wrong-family, expired or spent grants
  return to the public Website without initiating another sign-in.
- **Data rights remain available.** The review page links to Accounts settings, where the JSON export and account
  deletion never require accepting, instead of downloading data directly. CSV and Excel downloads stay on the App's
  Applications page. Every export is scoped to the authenticated user. Deletion names the signed-in account and
  refuses a form rendered for a different one, with an ordinary validation error rather than an account-binding
  mechanism.
- **Rollback preserves the gate, and the version ships with the build.** Roll back only to releases that include the
  gate and never across a version change (roll forward with a revert instead); otherwise stop serving the App and
  Accounts hosts. Any change to a document version (Terms or Privacy Policy) is deployed as a cutover with no overlap
  between releases. We considered storing the version in effect in the database and rejected it: a stored version
  could name text the running build doesn't have.
- **Operators supply their own identity.** `CAREERDOCKET_OPERATOR_NAME` and `CAREERDOCKET_LEGAL_CONTACT` are shown in
  the documents; unset, a placeholder is shown, which only drafts and non-production deployments allow.

## Consequences

- Changing the Terms version is a product decision: once deployed, every user accepts the new Terms on their next App
  request, mid-session included. Changing the Privacy Policy version asks nobody to accept anything.
- Every protected App request runs one indexed existence query on `terms_acceptances`.
- App tests sign in with users who have accepted (`UserFactory::accepted_terms`); the default factory user has accepted
  nothing, like an account created before the Terms existed.
- A production deployment with approved documents needs the operator variables set, or it won't start.
- Acceptance rows are deleted with the account. Keeping proof of acceptance after deletion would need a privacy
  decision and a new ADR.
- Self-hosted operators edit the page text and versions in their own copy; nothing calls a central service.
