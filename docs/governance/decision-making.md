# Decision-making

## What kind of change is it?

| Change | Process |
|---|---|
| Bug fix, small feature, docs fix, refactor, test | Ordinary pull request with review ([code review](code-review.md)) |
| New dependency | Pull request explaining why it's needed; licence on the allowlist in `docs/dependencies.md` |
| Significant architecture choice | Architecture Decision Record in `docs/decisions/`, in the same PR as the change or before it |
| Change to analytics definitions, data ownership, privacy behavior, identifiers or the security model | RFC |
| Large new feature area (imports, organization accounts, integrations) | RFC |
| Governance, Code of Conduct, security policy, contributor or agent rules | RFC |
| Licence change | RFC with a 14-day comment period |

When unsure, open an issue and ask.

## RFCs

RFCs are pull requests that add a file under `docs/rfcs/`. The process is described in [docs/rfcs/README.md](../rfcs/README.md).

1. The author opens the RFC pull request, describing the problem first and the proposal second.
2. A maintainer starts the **comment period** by posting its end date on the pull request: at least **7 days**, or
   **14 days** for governance and licence changes.
3. Anyone may comment. Questions and "this would affect me" comments from people using CareerDocket are as valuable as
   technical review.
4. After the period, the decision is recorded in the RFC's status and the pull request is merged (accepted or
   declined RFCs are both kept).

## Who decides

While the project is [founder-led](../../GOVERNANCE.md#current-model-founder-led), the founder makes the final decision
and records the reasoning on the pull request, addressing the substantive objections raised. When the project has at
least three maintainers, decisions move to maintainer consensus: an RFC is accepted when at least two maintainers who
aren't its author approve and no maintainer's objection is left unresolved. That change itself will be made by RFC.

## Changing a decision

Accepted RFCs and ADRs are not edited to change their meaning. A new RFC or ADR supersedes the old one, and the old one
is marked "Superseded by …".

## Emergencies

Security fixes may be merged without an RFC or comment period. The reasoning is published once the issue is disclosed.
