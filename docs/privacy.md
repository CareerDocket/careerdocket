# Privacy decisions

- **Ownership:** each record belongs to exactly one account. Recording an organization or a contact never gives them
  access. Administrators see aggregate counts, security events and the account list (names, email addresses,
  verification and suspension status) so they can manage accounts; they never see employment records.
- **Minimal collection:** no medical, disability or protected-characteristic fields. Barriers describe requirements and
  circumstances, not diagnoses.
- **No third parties by default:** no analytics, advertising, trackers, external fonts or AI services. The production
  Content Security Policy only allows same-origin scripts and connections.
- **Email:** sent only for verification, password reset and opt-in reminders. Reminder emails contain only the
  reminder title.
- **Logging:** security events record event names and user IDs only. Passwords use a type that is never logged or
  flashed; notes and correspondence are never logged.
- **Reports:** notes are excluded unless the user opts in; contact and representative names can be redacted; employers
  and referral sources can be excluded. Reports state they are not official forms.
- **Export:** users can download all of their data as JSON and their applications as CSV/XLSX at any time.
- **Deletion:** deleting an account immediately deletes the account and every owned record through cascading foreign
  keys. Security log entries that reference the deleted account's numeric ID remain for the operator's audit retention
  period (Activitylog's cleanup command defaults to 365 days). Operators must document how long their database backups
  retain deleted data; see [deployment/self-hosting.md](deployment/self-hosting.md#backups).
- **Exports in transit:** generated spreadsheets are written to a temporary file, read, and deleted within the request.
