# arc42 Documentation Update: passuff-merge-pull-request

## Impact assessment

| # | Chapter | Affected? | Reason | Summary of change (if Yes) |
|---|---|---|---|---|
| 1 | 01 introduction-and-goals | Yes | Adds a developer goal and a quality scenario for merging. | Added the merge requirement bullet. |
| 2 | 02 architecture-constraints | Yes | Adds write credentials, the GraphQL/REST split, and the write-access constraint. | Updated the GitHub access constraint and added the write-access constraint. |
| 3 | 03 context-and-scope | Yes | Adds the GitHub write interface and the terminal merge action. | Updated the context diagrams, partner table, and scope boundaries. |
| 4 | 04 solution-strategy | Yes | Adds the narrow write path and its channel choice. | Added the merge strategy bullet and updated the GitHub access row. |
| 5 | 05 building-block-view | Yes | Adds `PullRequestActions`, `ActionService`, and `GitHubWriteGateway`. | Added the components, the level-2 section, and the state-version note. |
| 6 | 06 runtime-view | Yes | Adds the merge runtime flow and asynchronous result polling. | Added the merge scenario. |
| 7 | 07 deployment-view | No | Same binaries, local files, and platform adapters; no deployment change. | |
| 8 | 08 crosscutting-concepts | Yes | Adds permission checks, the confirmation and head pin, error mapping, and own-merge suppression. | Added the pull request write path section, including the permission recheck, the failure path, and the five-second poll bound. |
| 9 | 09 architecture-decisions | Yes | The write path is architecturally significant. | Added ADR-0008. |
| 10 | 10 quality-requirements | Yes | Adds merge accuracy and write-security scenarios. | Added QS-034 and QS-035. |
| 11 | 11 risks-and-technical-debt | Yes | Adds write-credential, stale-head, async-result, stack-scope, stale-permission, and poll-bound risks. | Added R-037 to R-043. |
| 12 | 12 glossary | Yes | The nine pull-request-actions terms are in the glossary; the chapter links to it. | No chapter edit; the glossary already carries the terms. |

## Notes

The write path is the first GitHub mutation in the product. The durable
constraint is explicit: only the confirmed merge is written; approving,
commenting, closing, editing, and stack changes stay outside.

Architectural commitment: a narrow write path with a per-account acting
identity, a confirmed head, and a channel per pull request shape.

Real alternatives: GraphQL merge only (does not support stacks), REST
asynchronous merge only (more client surface for the standalone case), and
delegating to the gh CLI (breaks the per-account credential and expected-login
model).

Durable consequence: the state gains write-related records, a version bump,
and a REST client; reversal would remove the action contract and migrate the
state.

Existing-decision search: ADR-0001 (GraphQL read path), ADR-0004 (delegated
authentication), and ADR-0005 (state versioning) were checked; none owns a
GitHub write path.

Cheaper home considered: the design Decisions ledger and chapter 08; the
choice fixes a lasting external write contract and a channel split, so the
rationale belongs in an ADR rather than a chapter section.

ADR action: NEW_ADR

ADR target: ADR-0008

---

## Status

STATUS: DONE
