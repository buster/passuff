# arc42 Documentation Update: passuff-update-pull-request-branch

## Impact assessment

| # | Chapter | Affected? | Reason | Summary of change (if Yes) |
|---|---|---|---|---|
| 1 | 01 introduction-and-goals | Yes | Adds a developer goal for bringing a behind branch up to date. | Added the branch update requirement bullet. |
| 2 | 02 architecture-constraints | Yes | The write path now includes a second GitHub mutation with two update methods. | Updated the GitHub write-access constraint. |
| 3 | 03 context-and-scope | Yes | Adds the terminal branch update action and the GitHub update interface. | Updated the context and scope notes. |
| 4 | 04 solution-strategy | Yes | Adds the synchronous branch update path next to the merge path. | Added the branch update strategy bullet and updated the write-access row. |
| 5 | 05 building-block-view | Yes | `ActionService` and `GitHubWriteGateway` gain the branch update operation; no new component. | Added the branch update operation to the component notes. |
| 6 | 06 runtime-view | Yes | Adds the branch update runtime flow, including the confirmation, request, result, and silent head change. | Added the branch update scenario. |
| 7 | 07 deployment-view | No | Same binaries, local files, and platform adapters; no deployment change. | |
| 8 | 08 crosscutting-concepts | Yes | Adds the branch update gate, result mapping, pending action, restart reconciliation, and silent head change. | Extended the pull request write path section. |
| 9 | 09 architecture-decisions | Yes | The write path contract is refined by a second mutation. | Amended ADR-0008. |
| 10 | 10 quality-requirements | Yes | Adds branch update accuracy and write-security scenarios. | Added QS-036 and QS-037. |
| 11 | 11 risks-and-technical-debt | Yes | Adds conflict, stale-head, restart, and no-notification risks. | Added R-044 to R-047. |
| 12 | 12 glossary | Yes | The glossary gains the branch update method and result terms. | No chapter edit; the glossary carries the terms. |

## Notes

The write path now has two operations: merge and branch update. The durable
constraint stays narrow: only the confirmed merge or branch update is written;
approving, commenting, closing, editing, conflict resolution, and local history
stay outside.

Architectural commitment: a single pull request action component with a
per-account acting identity, a confirmed head, and one synchronous GraphQL
mutation for the branch update.

Real alternatives: rebase-and-merge (already a merge strategy and does not
unblock a behind branch), a local rebase (no checkout, credentials, or conflict
surface), and a REST update-branch route (no expected-head pin in the chosen
contract). The GraphQL mutation carries the expected head.

Durable consequence: the action interface, the persisted pending action, and
the branch update result become part of the state and the write contract;
reversal would remove the action and migrate the state.

Existing-decision search: ADR-0008 (pull request write path) owns the write
contract; ADR-0001 (GraphQL read path), ADR-0004 (delegated authentication), and
ADR-0005 (state versioning) were checked and do not own a second mutation.

Cheaper home considered: the design Decisions ledger and chapter 08; the
lasting external write contract and the expected-head mutation make the
rationale part of ADR-0008.

ADR action: AMEND_ADR

ADR target: ADR-0008

---

## Status

STATUS: DONE
