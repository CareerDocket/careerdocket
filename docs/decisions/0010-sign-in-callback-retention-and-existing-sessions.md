# 10. Sign-in callbacks: grant retention and existing sessions

**Status:** proposed (2026-12-26). Supersedes in part step 6 of the sign-in hand-off in
[ADR 0008](0008-products-and-subdomain-routing.md).

## Context

ADR 0008's step 6 says a product redeems a grant, logs the user in and redirects to the stored path. It doesn't say
how long the destination is kept, what happens when a grant can't be redeemed, or what a callback does when the product
already has a session. Sending a refused callback back to Accounts restarted sign-in without the user asking, and
logging in over an existing session could replace it, including with a different account's.

## Decision

- **The destination lives only in the grant.** The path is kept on the server inside the grant, for the grant's
  60-second lifetime, and nowhere else. Once a grant has expired or been spent, nothing recovers its destination.
- **A refused callback goes to the public Website.** An unknown, expired, spent or wrong-product grant, a grant from a
  revoked sign-in family or for a deleted account, and a grant that doesn't match an existing session all return to the
  Website home page. No new sign-in starts; retrying is a deliberate sign-in. Suspended accounts still get `403`.
- **A callback never replaces an existing session.** If the product already has a session for the grant's user and
  sign-in family, the callback continues to the grant's path without logging in again. A matching Admin grant also
  renews Admin authorization without replacing the session.
- Otherwise the callback logs in as ADR 0008 describes.

Steps 1–5 of ADR 0008's hand-off, the 60-second lifetime, single-use replay protection, coordinated sign-out and the
rest of ADR 0008 are unchanged. The Terms check at redemption is part of
[ADR 0009](0009-terms-acceptance-records.md).

## Consequences

- A user whose grant expired starts sign-in again; the earlier destination isn't remembered.
- Switching accounts on a product means signing out first; a grant for another account is refused, not applied.
- No state is added: grants and family revocation already live in the cache.
