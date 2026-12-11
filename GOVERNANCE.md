# Governance

CareerDocket is an open-source project, released under the MIT license, that helps people document and understand
their job search. This document explains who makes decisions today, how anyone can take part, and how the project
intends to move toward community leadership.

## Current model: founder-led

CareerDocket is in its earliest stage, and it is **founder-led**. The project founder:

- sets the roadmap and accepts or declines proposals,
- reviews and merges pull requests,
- manages the repository's settings, security reports and releases,
- is accountable for the project's privacy and security commitments.

There are no other maintainers, committees or officers yet; [docs/governance/maintainers.md](docs/governance/maintainers.md)
lists who holds which role. Decisions follow [docs/governance/decision-making.md](docs/governance/decision-making.md):
small changes go through ordinary pull requests, and significant changes go through public
[RFCs](docs/rfcs/README.md), so the reasoning is recorded even while one person decides.

## Principles

These commitments bind every governance model the project adopts, now and later:

1. **Users own their records.** No governance decision, sponsor or partner may gain access to users' employment data.
   Any future sharing feature must be explicit, consent-based, granular and revocable.
2. **The core stays free.** Individual job-search functionality remains free and open source. Self-hosting is never
   artificially restricted to favor a hosted service.
3. **Decisions are public.** Proposals, discussion and outcomes happen in the open repository, except security and
   conduct matters, which are handled privately.
4. **Contributions are judged on their merits**, whoever or whatever helped write them. Human contributors remain
   accountable for what they submit ([AI contributions](docs/governance/ai-contributions.md)).
5. **Funding never buys control.** See [Funding](#funding).

## Path to community governance

The project intends to become community-led as it gains regular contributors. The steps below are goals, not
commitments with dates; each one is adopted through an RFC when the project is ready for it.

1. **Additional maintainers.** Contributors with a sustained record of high-quality reviews and contributions are
   invited to become maintainers ([criteria](docs/governance/maintainers.md#becoming-a-maintainer)).
2. **Shared decision-making.** Once there are at least three maintainers, RFCs are decided by maintainer consensus
   instead of by the founder alone, and the founder's veto is limited to the principles above.
3. **Steering group.** With a broader contributor base, an elected steering group may take over roadmap and
   governance decisions, with representation for people who use CareerDocket in their own job search.
4. **Independent nonprofit.** The project may eventually move to an independent nonprofit organization, provisionally
   named **CareerDocket Foundation Inc.** *That organization does not exist.* It has not been incorporated, has no
   tax-exempt status, and can't accept donations or hold assets. Nothing in this repository should be read as an
   offer on its behalf. If it is formed, this document will be updated with its legal details through an RFC.

## Funding

CareerDocket doesn't currently accept donations. If funding channels are opened later, they will be listed in
`.github/FUNDING.yml` and here, and these rules apply:

- Donations and sponsorships are voluntary and buy no features, roadmap priority, votes or review shortcuts.
- Sponsors never receive access to user data, private repositories of user information, or security reports before
  they're public.
- Any future paid offering (such as managed hosting) must not reduce what self-hosters can do.
- Funds are accounted for publicly once there is an organization able to receive them.

## Code of conduct and security

Participation is governed by the [Code of Conduct](CODE_OF_CONDUCT.md). Security vulnerabilities are reported privately
as described in [SECURITY.md](SECURITY.md).

## Changing this document

Changes to governance documents (this file, `CODE_OF_CONDUCT.md`, `SECURITY.md`, `docs/governance/` and the rules
section of `AGENTS.md`) require an RFC. Typo and link fixes that don't change meaning may be ordinary pull requests.
AI agents must not modify these documents (see [AI contributions](docs/governance/ai-contributions.md)).
