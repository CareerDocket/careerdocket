# Analytics methodology

All metrics are computed in `src/analytics.rs` from one user's records, loaded with `user_id` scoping before any
filter. Computation is a pure function (`analytics::compute`) over the loaded dataset, so the same inputs always produce
the same results. Tests live in `tests/analytics.rs`.

## Reporting period and cutoff

A period has inclusive `from` and `to` dates and a **cutoff**: the end of `to` in the user's timezone, or now if that is
earlier. Inclusion is decided by *effective* dates (submission date, `occurred_at`, `effective_at`, `referred_on`,
`identified_on`), never by when a record was entered, so backdated records appear in the right period and later events
never leak into earlier reports. An interview counts from the earlier of when it was recorded and when it took place.

An application's status at the cutoff is the `to_status` of its latest history entry effective by the cutoff; if every
entry is later, the `from_status` of the earliest one applies.

## Eligible submitted applications (the denominator)

Applications with a submission date inside the period whose status at the cutoff is not `interested` or
`preparing_application`. Every rate below divides by this count, and the count is shown with each rate. When it is zero,
rates are reported as "n/a", never 0%.

## Communication types

Each activity has a `response_type`: `human`, `automated`, `unclassified` or `not_a_response`. New activities get a
default from their kind (an automated acknowledgment is `automated`; human responses, interview invitations, offers and
assessment requests are `human`; emails, calls and rejections received are `unclassified`), and the user can change it.
Unclassified communication counts toward neither acknowledgments nor human responses.

## Metrics

| Metric | Definition |
|---|---|
| Human response rate | Distinct eligible applications with ≥1 `human` activity by the cutoff ÷ eligible applications |
| Acknowledgment rate | Distinct eligible applications with ≥1 `automated` or `human` activity ÷ eligible applications |
| Automated only | Eligible applications with an acknowledgment but no human response |
| Interview rate | Distinct eligible applications with ≥1 non-canceled interview, or an interview invitation activity ÷ eligible |
| Interviews completed | Eligible applications with an interview marked completed and scheduled by the cutoff |
| Offer rate | Eligible applications that reached an offer status, or recorded an offer, ÷ eligible |
| Rejections | Eligible applications that reached `rejected` or recorded a rejection. Silence is never a rejection |
| Time to first acknowledgment / human response / interview | Days from the start of the submission day (user timezone) to the first qualifying event; average and median over applications that have one |
| Awaiting within threshold | No human response, not closed, fewer than *threshold* days since submission at the cutoff |
| No human response past threshold | No human response, not closed, ≥ *threshold* days since submission |
| No human response after 14/30/60 days | Same, for fixed tiers |
| Closed without meaningful response | Closed (accepted, declined, rejected, withdrawn, position closed, archived) without a human response |
| Opportunities identified / not pursued | Opportunities discovered in the period; those marked not pursuing |
| Referral application rate | Distinct referred opportunities (referred in the period) with a submitted application by the cutoff ÷ distinct referred opportunities |
| Provider interview rate | Referred opportunities with an interview ÷ referred opportunities applied to, per provider |
| Barrier frequency | Distinct opportunities affected per category for barriers identified in the period (a barrier tied only to an application counts once on its own) |

The threshold comes from the user's preferences (default 14 days).

## Attribution

Sources come from the opportunity's `discovery_channel`. When several referrals point to one opportunity, each
provider is credited with that opportunity in its own row, but totals count the opportunity once. Applications are never
multiplied by referrals.

## Language

Reports describe what was recorded ("No human employer response recorded within 30 days of application submission").
They never state or imply that an employer ignored, ghosted or discriminated against anyone.

## Limits

A single computation loads at most 20,000 applications for a user. Dashboard and report filters (employer, source,
provider, employment type, workplace arrangement, status) narrow the dataset before computation.
