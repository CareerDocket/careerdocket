# Privacy decisions

- **Ownership:** each record belongs to exactly one account. Recording an organization or a contact never gives them
  access. Administrators see aggregate counts, security events and the account list (names, email addresses,
  verification and suspension status) so they can manage accounts; they never see employment records.
- **Minimal collection:** no medical, disability or protected-characteristic fields. Barriers describe requirements and
  circumstances, not diagnoses.
- **No third parties by default:** no analytics, advertising, trackers, external fonts or AI services. The production
  Content Security Policy only allows same-origin scripts and connections.
- **Email:** sent only to the account holder, only for verification, password reset and opt-in reminders (off by
  default). Reminder emails contain only the reminder title. Nothing is ever sent to employers, contacts or providers.
- **Logging:** security events record the event name, a fixed description and the account's UUID (none for a failed
  sign-in), never IP addresses or record contents. Passwords use a type that is never logged or flashed; notes and
  correspondence are never logged. Application logs record request method, path, status and duration (request lines only
  at debug level outside local development); paths can contain record UUIDs but not record contents, and a password
  reset path contains its single-use reset token.
- **Sessions:** database sessions store the account's UUID, IP address, user agent and last activity, as the framework's
  session driver does; expired rows are removed automatically. Login rate limiting keys on email address and IP
  address in the cache for a short time.
- **Terms acceptance:** each acceptance records the Terms version, the Privacy Policy version presented, the context
  and the server time (ADR 0009). The Privacy Policy is acknowledged, not consented to, and no optional processing is
  bundled with the agreement. See [legal.md](legal.md).
- **Reports:** notes are excluded unless the user opts in; contact and representative names can be redacted; employers
  and referral sources can be excluded. Reports state they are not official forms.
- **Export:** users can download all of their data (including Terms acceptance history) as JSON from Accounts at any
  time, even without accepting updated Terms, and their applications as CSV/XLSX from the App, which (like the rest of
  the App) needs the current Terms.
- **Public policies:** the draft Privacy Policy, Terms of Service and Security page on the Website must stay consistent
  with this file and the code ([legal.md](legal.md)).
- **Deletion:** deleting an account immediately deletes the account and every owned record, including Terms acceptance
  records, through cascading foreign keys. Security log entries that reference the deleted account's UUID remain until
  the operator runs `activitylog:clean`, which removes entries older than 365 days by default; it isn't scheduled
  automatically, so operators choose and schedule their retention. Operators must document how long their database
  backups retain deleted data; see [deployment/self-hosting.md](deployment/self-hosting.md#backups).
- **Exports in transit:** generated spreadsheets are written to a temporary file, read, and deleted within the request.
