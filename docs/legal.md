# Legal documents and Terms acceptance

CareerDocket publishes three public documents on the Website product: the Privacy Policy (`/privacy`), the Terms of
Service (`/terms`) and a Security page (`/security`). **All three are drafts.** They were prepared for maintainer review
and, where needed, legal review. They have not been approved or reviewed by a lawyer, and each page says so. Text in
square brackets marks information the operator still has to provide (see
[Decisions before publication](#decisions-before-publication)).

## Where things live

| What | Where |
|---|---|
| Versions, status and dates (the server's record) | `src/legal.rs` (`TERMS`, `PRIVACY`, `SECURITY`) |
| Document text | `resources/js/pages/website/{PrivacyPolicy,TermsOfService,Security}.tsx` |
| Shared layout (metadata, table of contents, draft and testing notices) | `resources/js/components/website/LegalDocument.tsx` |
| Routes, head metadata, sitemap | `PAGES` in `src/products/website/routes.rs` |
| Operator name and contact | `CAREERDOCKET_OPERATOR_NAME`, `CAREERDOCKET_LEGAL_CONTACT` (`src/config/legal.rs`) |
| Acceptance records | `terms_acceptances` table, `models::TermsAcceptance` |
| Registration checkbox and review page | `TermsAgreement.tsx`, `accounts/auth/Register.tsx`, `accounts/TermsReview.tsx` |

Every product receives the document metadata and the operator in the shared `legal` prop, and links to the pages in
`links.privacy`, `links.terms` and `links.security`, built from the configured Website host. Other products link to them
with full page loads.

## Writing the documents

- Every statement about what the software does must match the code. If you change behavior that a document describes
  (data collected, cookies, emails, logs, deletion, export, providers), update the document in the same pull request.
- Never invent the operator's identity, addresses, contact details, jurisdiction, governing law, retention periods,
  certifications or audits. Leave a bracketed placeholder and add it to the list below.
- CareerDocket Foundation Inc. does not exist. Don't describe it as an operator, a party to the Terms or a nonprofit.
- The Terms cover the hosted service only. They must not restrict what the MIT License allows.
- Job seeker features stay free (`GOVERNANCE.md`). Don't describe paid job seeker features or the planned employer
  products as available.
- Write for job seekers: short sentences, plain words, no unexplained legal terms.

## Versions

Each document has a `version` (an opaque identifier such as `2026-12-14-draft`), a `status` (`draft` or `approved`), an
`effective_on` date once approved, and `updated_on`.

- **Editorial change** (typo, clearer wording, same meaning): keep `version`, change `updated_on`.
- **Material change** (anything that changes rights, obligations, data handling or providers): give the document a new
  `version` and `updated_on`, and set `effective_on` when it is approved. Once that release is deployed, every user is
  asked to review the Terms and Privacy Policy again on their next App request.
- **Approval**: set `status: Status::Approved` and `effective_on`, with a new `version` (for example `2027-01-15`).

## Acceptance

Registration requires an unchecked-by-default Terms checkbox and records a `terms_acceptances` row in the same
transaction that creates the account. Each row holds the Terms version accepted, the Privacy Policy version presented
with it, the context (`registration` or `review`), and `accepted_at` from the server clock.

- The form submits the versions it showed; the server rejects any that aren't current, so nobody is recorded as
  accepting text they didn't see. Versions and timestamps are never taken from user input beyond that check.
- The Privacy Policy is acknowledged, not consented to: the row records which version was presented. CareerDocket has
  no optional processing, and nothing optional (reminder emails, marketing) is bundled into the agreement.
- Rows are only ever added, so earlier acceptances remain as history. They are deleted with the account, like every
  owned record, and included in the JSON export.
- Accounts that existed before this table have no rows. The migration adds none, so nobody is recorded as accepting
  terms they were never shown.

**Enforcement.** The App requires an acceptance of the Terms and Privacy Policy versions in effect now
(`TermsAcceptance::is_current`, the one check every path uses) at three points:

1. **Every protected App request** (`RequireCurrentTerms`, after `RequireSignIn` and `RequireVerifiedEmail`). This covers
   App sessions that already exist when new documents take effect and sign-ins restored from a remember-me cookie,
   which never pass through Accounts.
2. **Grant redemption** (`handoff::complete`). A grant issued before new documents took effect, and redeemed after,
   doesn't start an App session; the spent grant can't be replayed, and Accounts issues a new one after acceptance.
3. **Accounts' hand-off** (`/authorize`), as an additional check before a grant is issued.

A user without a current acceptance is sent to `/terms-acceptances/create` on Accounts, carrying the App URL they asked
for (or the App root after a form submission, which is never replayed). Accepting records a `review` row and continues
through `/authorize`. Nothing is ever accepted on a user's behalf.

**The account that reviews.** Accounts and the App keep separate host-only sessions, so the account using the App may
not be the one signed in to Accounts. Every redirect to review therefore names the account it was started for (its
UUID, in the `account` query parameter; an identifier, never authorization). If a different account is signed in to
Accounts, the review page explains the mismatch, shows no form and no link onward, and offers to log out. Otherwise the
page names the account, and both its form and its link onward carry that account, including on a review opened directly
in Accounts. The account can change between showing the page and acting on it (someone signs in as another account in a
different tab), so the server checks it at each step: accepting records nothing, and `/authorize` issues no grant, when
the account carried isn't the one signed in to Accounts; both return to the review page, which explains the mismatch.

The review page, account settings, the JSON export, account deletion, sign-out (on every product), sign-in,
registration, password reset, email verification and the documents themselves are outside the App's protected routes, so
a user who declines is never sent round in a loop and keeps all of them. The App's CSV and Excel exports are protected
App routes; the JSON export in Accounts contains everything. Suspension is checked first: a suspended account is signed
out rather than asked to review. Administration is not gated by the Terms.

**Duplicates.** A unique index on (`user_id`, `terms_version`, `privacy_policy_version`) keeps one row per account and
pair of versions; a concurrent second submission is treated as already accepted.

## Deploying and rolling back

The documents in effect are the ones in the build that is running: their text and versions ship together in the same
binary, and so does the gate that enforces them. That has two consequences for releases.

**Rollback targets.** Only a build that includes the App gate described above (the release that ships ADR 0009's
enforcement, or any later one) preserves acceptance. A build from before it does not check acceptance at all, and no
middleware in a newer build can enforce anything while the older build is the one serving requests: sessions and
remembered sign-ins it creates continue until the gate returns. So:

1. Roll back only to a release that includes the gate. The `terms_acceptances` table and its rows are untouched by a
   rollback, because migrations are forward-only, and every such release reads them the same way.
2. Don't roll back across a change to a document's version in `src/legal.rs`. The older build would treat the older
   version as the one in effect, silently reverting the documents users were shown and asking those who accepted the
   newer version to accept the older one. To undo code in that situation, roll forward instead: revert the faulty
   change in a new release that keeps `src/legal.rs` and the document pages at the current version.
3. If no acceptable build can be deployed, stop serving the App and Accounts hosts at the hosting platform (for
   example by removing their domains from the environment) until a release with the gate is deployed. A build without
   the gate must not serve either: in the App it checks nothing, and in Accounts it registers accounts without an
   agreement and leaves acceptance history out of the JSON export. The Website may stay up. Export and deletion are
   unavailable during that outage, as is everything else in Accounts; restore them by deploying a build with the gate,
   not by serving an older one.

We considered storing the version in effect in the database, so a rollback couldn't change it. We rejected that for now:
the text lives in the build, and a database setting could name a version whose text the running build doesn't have.
The rules above give the same protection without that risk. Revisit this if documents move out of the build.

**Releases that change a document version.** Every product is served by the same build, so a form's versions match the
pages it links to and the App gate expects what Accounts records, except while instances of two releases serve traffic
together. During that overlap the Website could show one version while Accounts records another, and Accounts could
record a version the App doesn't yet recognize, sending the user back to review until the overlap ends. An acceptance
recorded against text the user wasn't shown can't be corrected afterwards, so a release that changes a version in
`src/legal.rs`:

1. contains only the document change and what it needs;
2. is deployed as a cutover with no overlap: stop serving the Website, Accounts and App hosts at the hosting platform,
   deploy, check that all three serve the new versions, then restore traffic. Don't use a rolling or zero-downtime
   deployment for it;
3. is checked afterwards by signing in with a test account that accepted the previous version, and confirming the
   review page asks again and accepting returns to the App.

Releases that don't change a version may overlap as usual; the server still accepts only the versions of the build
handling the submission.

## Testing environments

On beta, staging and demo deployments, each legal page and the registration and review forms show a notice, alongside
the environment banner, that the site is for testing, that records must be fictional and may be reset without notice,
that production availability and retention commitments don't apply, and that confidential information shouldn't be
entered. The noindex headers and robots meta tag apply to the legal pages like every other page.

## Self-hosted installations

Operators of other installations are responsible for their own privacy practices, retention, terms and providers.
CareerDocket's maintainers don't receive or control their data, and the software contacts no central service to
check or record acceptance.

To publish your own documents, set `CAREERDOCKET_OPERATOR_NAME` and `CAREERDOCKET_LEGAL_CONTACT`, edit the three page
components, and give each changed document a new version in `src/legal.rs`. The documents in this repository describe
CareerDocket's own hosted service and are drafts; don't adopt them for your installation without reviewing them.

## Decisions before publication

These need a maintainer decision, and in some cases legal advice, before the drafts can be approved. Nothing in the
drafts should be read as having decided them.

1. The operator of the hosted service and its legal name (not CareerDocket Foundation Inc., which doesn't exist).
2. A privacy and legal contact address.
3. Minimum age and any other eligibility requirements.
4. Governing law, venue and any dispute process.
5. Warranty disclaimer and limitation of liability wording, reviewed for the jurisdictions that apply.
6. Legal bases for processing and the privacy rights regimes that apply (if any).
7. Hosting provider, hosting region and underlying infrastructure providers, and any international transfer safeguards.
8. The email delivery provider.
9. Database backup frequency, retention and location.
10. Security log retention, and scheduling `activitylog:clean` to match.
11. Hosting and email provider log retention.
12. Whether inactive or never-verified accounts are ever deleted.
13. How suspended users appeal and obtain their data, and when and with what notice the operator may close accounts.
14. Notice before shutting down the service or removing data.
15. Who has infrastructure access to stored data and when they may use it.
16. How legal requests for user data are handled.
17. Whether the CareerDocket name and logo have a trademark policy.
18. Whether acceptance records should outlive a deleted account (they are deleted today).
19. Whether merging these drafts into `develop` (which deploys to beta) is acceptable before approval.
