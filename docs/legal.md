# Legal documents and Terms acceptance

CareerDocket publishes three public pages on the Website product:

- the **Terms of Service** (`/terms`): the agreement for using the hosted service, which users accept;
- the **Privacy Policy** (`/privacy`): how the hosted service handles personal information, which users are shown
  but don't agree to; and
- the **Security page** (`/security`): how the software protects accounts, kept up to date as the code changes.

The Terms and the Privacy Policy were **approved** by the maintainer as version `2026-12-15`, effective 2026-12-15.
A new version starts as a draft (labeled as such on the page) until the maintainer approves it. The aim is
documents that are accurate, plain and proportionate for a free, early-stage, open-source service, not an exhaustive
enterprise document set.

## Where things live

| What | Where |
|---|---|
| Versions, status and dates (the server's record) | `src/legal.rs` (`TERMS`, `PRIVACY`, `SECURITY`) |
| Document text | `resources/js/pages/website/{PrivacyPolicy,TermsOfService,Security}.tsx` |
| Shared layout, draft and testing notices, `Placeholder`, `OperatorDetails` | `resources/js/components/website/LegalDocument.tsx` |
| Routes, head metadata, sitemap | `PAGES` in `src/products/website/routes.rs` |
| Operator name and contact | `CAREERDOCKET_OPERATOR_NAME`, `CAREERDOCKET_LEGAL_CONTACT` (`src/config/legal.rs`) |
| Acceptance records | `terms_acceptances` table, `models::TermsAcceptance` |
| Registration checkbox and review page | `TermsAgreement.tsx`, `accounts/auth/Register.tsx`, shared `TermsReview.tsx`, `src/products/terms_review.rs` |
| Infrastructure, providers and operations | `docs/deployment/` (not the public documents) |

Every product receives the document metadata and the operator in the shared `legal` prop, and links to the pages in
`links.privacy`, `links.terms` and `links.security`, built from the configured Website host.

## Writing the documents

- **Accurate.** Every statement about what the software does must match the code. If you change something a document
  describes (data collected, cookies, emails, logs, deletion, export, the kinds of provider used), update the document
  in the same pull request.
- **Plain.** Write for job seekers: short sentences, everyday words, no unexplained legal terms.
- **Proportionate.** Describe providers by what they do (hosting, networking and security, database, email delivery),
  not by the infrastructure behind them; that detail belongs in `docs/deployment/`, which can change without a new
  policy. Describe retention as what actually happens or the criteria used ("until you delete your account", "while
  it's needed to protect accounts"), not fixed periods nobody has committed to. If the law where the service operates
  requires naming providers or more detail, add it.
- **Honest.** Never invent the operator, contacts, certifications, audits, legal compliance, security guarantees or
  operational practices, and don't describe planned features as available. CareerDocket Foundation Inc. does not
  exist; don't describe it as an operator, a party to the Terms or a nonprofit.
- **The MIT License is separate.** The Terms cover only the hosted service and must not restrict what the MIT License
  allows. Job seeker features stay free (`GOVERNANCE.md`).
- **Gaps use `<Placeholder>`.** Anything genuinely still to be decided is written with the `Placeholder` component
  (shown in square brackets), never as plain bracketed text, so the safeguard below can find it.

Legal advice is recommended, not required, before approval, and becomes more important as the service grows (see
[Future considerations](#future-considerations)).

## Versions and approval

The **Terms of Service** and **Privacy Policy** each have a `version` (an opaque identifier such as
`2026-12-15-draft`), a `status` (`draft` or `approved`), an `effective_on` date once approved, and `updated_on`.

- **Editorial change** (typo, clearer wording, same meaning): keep `version`, change `updated_on`.
- **Material change to the Terms** (rights or obligations change): new `version` and `updated_on`. Once deployed, every
  user accepts the new Terms before they next use the App.
- **Material change to the Privacy Policy** (how information is used or shared changes): new `version` and
  `updated_on`. Users are **not** asked to accept the Terms again; acceptances from then on record the new version as
  the one presented. Tell users about a significant change before it takes effect, for example with a notice on the
  Website or an email to account holders. If a change needs users' consent under the law that applies, consent has
  to be collected separately: CareerDocket has no consent mechanism yet, so build one before making such a change.
- **Approval** is the maintainer's decision; no external sign-off is needed. Set `status: Status::Approved`, set
  `effective_on`, and give the document a new `version` (for example `2027-01-15`), in a pull request whose
  description records that the maintainer approved the text.

The **Security page** has no version, status or approval. It is information, nobody accepts it, and it is updated in
any pull request that changes what it describes, with a new `updated_on`.

### The approval safeguard

Approval is blocked only by things that would make a published document incomplete:

1. **No placeholders.** `tests/legal.rs` fails if an approved document's page still contains a `<Placeholder>`.
2. **An effective date and an operator.** A production server (`CAREERDOCKET_ENVIRONMENT=production`) refuses to start
   if an approved document has no `effective_on`, or if `CAREERDOCKET_OPERATOR_NAME` or `CAREERDOCKET_LEGAL_CONTACT`
   is unset (`legal::publication_problems`). Drafts and non-production deployments may leave them unset, and then show
   a placeholder.

There is deliberately no wider checklist in code. The decisions below are guidance for the maintainer.

## Acceptance

Registration requires an unchecked Terms checkbox and records a `terms_acceptances` row in the same transaction that
creates the account. Each row holds the Terms version accepted, the Privacy Policy version presented with it, the
context (`registration` or `review`) and `accepted_at` from the server clock.

- The form submits the versions it showed; the server rejects any that aren't current, so nobody is recorded as
  accepting Terms, or being shown a policy, they didn't see. Versions and timestamps never come from user input
  beyond that check.
- The Privacy Policy is acknowledged, not agreed to. Nothing optional (reminder emails, marketing) is bundled into the
  agreement.
- Rows are only ever added, so earlier acceptances remain as history. They are deleted with the account and included
  in the JSON export.
- Accounts created before this table have no rows, and the migration adds none: nobody is recorded as accepting terms
  they were never shown.
- A unique index on (`user_id`, `terms_version`, `privacy_policy_version`) keeps one row per account and pair of
  versions; a concurrent second submission is treated as already accepted.

### Enforcement

The App requires an acceptance of the Terms version in effect now (`TermsAcceptance::is_current`, the one check every
path uses) at three points:

1. **Every protected App request** (`RequireCurrentTerms`, after `RequireSignIn` and `RequireVerifiedEmail`), which
   covers sessions that already exist when new Terms take effect and sign-ins restored from a remember-me cookie.
2. **Grant redemption** (`handoff::complete`): a grant issued before new Terms took effect doesn't start an App session.
3. **Accounts' hand-off** (`/authorize`), before a grant is issued.

An already signed-in App user reviews at `/terms-acceptances/create` on the App, using that same session, and
accepting takes them to the App dashboard. A user who has not yet signed in to the App reviews at the same path on
Accounts, and accepting continues through the ordinary `/authorize` hand-off to the dashboard. Both routes use the
same form and acceptance logic (`products::terms_review`), and acceptance is recorded against the authenticated user.
Nothing is accepted on anyone's behalf.

Review is a prerequisite, not a way back to a page. The page that was requested isn't carried through the review, a
blocked request (a form submission or a download) is never replayed, and accepting never starts a download. After
accepting, users can reopen the page they wanted.

The form carries the signed-in account's identifier, and the server refuses it with a validation error if it doesn't
match the authenticated user. That only stops a form left open in another tab across a sign-out and sign-in from
accepting for the new account; CareerDocket doesn't support switching between accounts.

A sign-in callback does not replace an authenticated product session. A grant for the same account and sign-in
family can continue to its destination without logging in again (the App then asks for review if it needs one); a
valid matching Admin grant also renews Admin authorization. A refused callback returns to the public Website,
regardless of session state, so retrying requires a deliberate sign-in action. The destination is kept only for the
life of a valid grant; no expired or spent grant recovers it
([ADR 0010](decisions/0010-sign-in-callback-retention-and-existing-sessions.md)).

The review pages, account settings, the JSON export, account deletion, sign-out, sign-in, registration, password reset,
email verification and the documents themselves are outside the App's Terms-gated routes, so someone who declines is
never sent round in a loop and keeps all of them. CSV and Excel downloads are offered only on the App's Applications
page; the JSON export in Accounts contains everything. The review page links to Accounts settings for export or
deletion rather than starting a download. Every export is scoped to the authenticated user. Deletion names the
signed-in account's email, needs its password and `DELETE`, and refuses a form rendered for a different account.
Suspension is checked first. Administration is not gated by the Terms.

## Deploying and rolling back

A document's text, its version and the gate that enforces acceptance ship together in the build.

- **Roll back only to a release that includes the App gate**, and never across a change to a version in
  `src/legal.rs`; to undo code in that case, roll forward with a revert that keeps the current documents. The
  `terms_acceptances` rows are untouched either way. If no acceptable release can be deployed, stop serving the App
  and Accounts hosts until one can (an older Accounts registers without an agreement and exports no acceptance
  history); the Website may stay up.
- **Release any document version change as a cutover.** While two releases overlap, the Website could show one
  version while Accounts records another: a form from the older build could record the previous Terms, or the previous
  Privacy Policy as the one presented, after the user read the new one. A release that changes `TERMS.version` or
  `PRIVACY.version` contains only the document change, is deployed with the Website, Accounts and App hosts stopped
  (not a rolling deployment), and is checked afterwards: for a Terms change, with a test account that accepted the
  previous version. After the cutover, a form still showing the previous version is rejected and asked to reload.
  Releases that change no document version may overlap as usual.

The version in effect deliberately isn't stored in the database: a stored version could name text the running build
doesn't have.

## Testing environments

On beta, staging and demo deployments, each legal page and the registration and review forms show a notice, alongside
the environment banner, that the site is for testing with fictional data only, may be reset without notice, carries no
production commitments, and shouldn't be given confidential information. The noindex headers apply to the legal pages
too.

## Self-hosted installations

Operators of other installations are responsible for their own privacy practices, retention, terms and providers.
CareerDocket's maintainers don't receive or control their data, and the software contacts no central service. To
publish your own documents, set `CAREERDOCKET_OPERATOR_NAME` and `CAREERDOCKET_LEGAL_CONTACT`, edit the page
components, and version and approve them in `src/legal.rs`. The documents in this repository describe CareerDocket's own
hosted service; review them before adopting them.

## Decisions

### Essential before launch

The maintainer approved the text on 2026-12-15, including the eligibility wording ("old enough to enter into this
agreement where you live") and the warranty and liability sections. Two things remain before the first production
release:

1. **Who operates the service, and how to contact them.** Set `CAREERDOCKET_OPERATOR_NAME` (a person or an existing
   organization, not CareerDocket Foundation Inc.) and `CAREERDOCKET_LEGAL_CONTACT` in production.
2. **The providers match the Privacy Policy.** Production has a hosting provider, a database and an email delivery
   provider in place (email is needed for verification and password resets), each used only for the functions the
   policy describes, with their terms reviewed. Record which providers are used in `docs/deployment/`.

### Recommended operational improvements

Worth doing soon; none blocks approval, and the documents are accurate without them.

- Schedule `activitylog:clean` so security log entries are removed on a regular basis, record the period in
  `docs/deployment/`, and update the Privacy Policy, which says entries are currently kept indefinitely.
- Redact password reset tokens from technical logs, with the email delivery work (`ROADMAP.md`).
- Decide the backup schedule and how long backups are kept, and record it in `docs/deployment/`.
- Get a lawyer to review the Terms and Privacy Policy, particularly the warranty, liability and eligibility sections.
- Write down how privacy requests, legal demands for user data and suspected security incidents are handled.
- Decide whether to name a specific minimum age instead of the eligibility criterion.

### Future considerations

Revisit the documents, and get legal advice, before any of these:

- paid features, donations, or the planned employer and agency products;
- forming CareerDocket Foundation Inc. or another organization to operate the service;
- serving users in places with specific requirements, such as naming providers, a representative or transfer
  safeguards, or choosing a governing law and venue for disputes;
- privacy changes that need consent (build a consent mechanism first);
- deleting inactive or never-verified accounts, or keeping acceptance records after an account is deleted;
- a trademark policy for the CareerDocket name and logo.
