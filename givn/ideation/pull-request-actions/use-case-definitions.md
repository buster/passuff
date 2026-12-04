# Use Case Definitions: pull-request-actions

Confirmed: 2026-12-04 by the operator (Lgtm). The two-goal cut and its
boundaries are the basis for elaboration; this does not authorize
implementation or change creation.

## Sized list

| Use-case ID | Level | Primary actor | Goal (one active-verb phrase) | Changes or observes | Persona |
|---|---|---|---|---|---|
| `merge-pull-request` | ! | Developer | Merge a watched pull request from the terminal inbox with a chosen strategy. | Changing: the pull request on GitHub; recording the merge result and pending action. | `multi-account-developer` |
| `update-pull-request-branch` | ! | Developer | Bring a watched pull request branch up to date with its base from the terminal inbox. | Changing: the pull request branch on GitHub; recording the pending action and result. | `multi-account-developer` |

Both are leaf use cases. Neither has child use cases.

## `merge-pull-request`

- **Boundary:** the merge request, its confirmation, its acting account, and its
  result on a watched pull request. It does not approve, comment on, close,
  reopen, or edit the pull request. It does not bypass branch protection or
  choose a strategy the repository disallows.
- **Value:** the developer completes an approved pull request without leaving
  the inbox.
- **Primary actor:** developer. **Supporting:** GitHub performs the merge and
  enforces review, branch protection, merge queue, and stack rules.
- **Interactions:** confirm a merge with a chosen strategy; read the result;
  retry after a changed head; open the pull request in a browser when the action
  is unavailable.
- **Rules carried:** Q1 approval condition (closed: review decision approved
  and merge state clean), Q3 acting account (closed: developer chooses from
  accounts with write access, watching account preselected), Q4 strategy set
  (closed: squash and rebase, filtered by repository allowed methods),
  Q5 confirmation and result (closed: confirm the pull request, account,
  strategy, and confirmed head; report the five-state result), Q6 stacked merge
  scope (closed: the selected member and every open downstack member), Q7
  own-merge notification (closed: record read and do not notify).
- **Depends on:** the Watched Pull Request aggregate (review decision, merge
  state, head, stack membership), an acting account that can write to the
  repository, a GitHub write channel, the inbox read model, and the notification
  policy owned by `watch-pull-requests`.
- **Relationship:** uses the inbox read model and the observation cycle. It does
  not extend `review-activity-inbox` or `watch-pull-requests`; the merge is a new
  changing goal, and the resulting activity remains owned by the existing
  notification goal.

## `update-pull-request-branch`

- **Boundary:** the branch update request, its confirmation, its acting account,
  and its result on a watched pull request. It does not merge, does not rewrite
  local history, and does not resolve conflicts by hand.
- **Value:** the developer makes a behind pull request mergeable without
  leaving the inbox.
- **Primary actor:** developer. **Supporting:** GitHub updates the branch.
- **Interactions:** confirm a branch update with a chosen method; read the
  result; retry after a changed head.
- **Rules carried:** Q2 meaning (closed: update the branch onto its base),
  Q3 acting account (closed: developer chooses from accounts with write
  access), Q5 confirmation and result (closed: confirm the pull request,
  account, method, and confirmed head). A branch update changes the head, which
  is not activity by R10, so it produces no notification.
- **Depends on:** the Watched Pull Request aggregate (merge state, head), an
  acting account that can write to the repository, a GitHub write channel, and
  the inbox read model.
- **Relationship:** independent of `merge-pull-request`; the developer may
  update a branch long before merging, and may merge without updating.

## Not cut as separate use cases

| Candidate | Disposition | Reason |
|---|---|---|
| Confirm a merge or branch update | Interaction under each goal | It is the deliberate step of the changing goal, not a separate developer value. |
| Observe the merge or branch result | Rule under `watch-pull-requests` | Observation already belongs to the watcher goal; the action reports its immediate result. |
| Poll an asynchronous merge result | Rule under `merge-pull-request` | It is the system's way to complete the merge result, not a developer goal. |
| Choose the acting account | Rule under each goal | The developer's goal is the action; the account is an execution detail with a stated rule (Q3). |
| Notify on the developer's own merge | Rule under `watch-pull-requests` | Notification rules stay with the existing goal; the merge goal references the decision (Q7). |
| Merge a stack | Rule under `merge-pull-request` | The stack scope changes the effect of the same goal; it is not a separate goal (Q6). |
| Open the pull request in a browser | Existing inbox interaction | It is the fallback when the action is unavailable, not a mutation goal. |
| A command-line merge command | Not this topic | The Frame names the terminal inbox as the channel; a CLI variant would live under the same goal if added later. |

## Sizing checks

- **One goal, one primary actor:** each Goal is one verb phrase naming the
  developer's outcome; the developer can stop after either and the system is
  consistent.
- **Goal-shaped:** no use-case name names a component, mechanism, or channel.
- **Level discipline:** both are `!`; no summary use case is needed.
- **Mutation containment:** both declare a change, and their success guarantees
  name the changed state. The observation and notification consequences stay
  with the existing observing and notification goals.
- **Extension discipline:** refusals, head mismatch, pending action, missing
  write permission, merge queue, stack scope, and asynchronous failure are
  extensions or rules under these goals, not new actor goals.
- **Preconditions:** a valid configuration, a watched and visible pull request,
  an open pull request, an acting account that can write, the approval condition
  (merge), the behind merge state (branch update), and no pending action. None is
  established by the main flow.
- **Implementation independence:** Goal, Trigger, Main flow, and Guarantees name
  GitHub, accounts, and observable outcomes, not protocols, tokens, or client
  libraries.
- **Relationship semantics:** neither use case includes or extends the other;
  both use the inbox read model and the existing observation cycle.

## Affected stakeholders

| Stakeholder | Interest |
|---|---|
| Developer (operator) | Completes the pull request from the inbox with a deliberate confirmation and a visible result. |
| Maintainer (cited from `docs/arc42/02`) | A UI-agnostic core, explicit failure reporting, and no hosted infrastructure. |
| GitHub | Receives the write request and enforces review, branch protection, merge queue, and stack rules. |
| Pull request participants | See the merge or branch update on the pull request; their approval makes the merge available. |
| Other configured accounts | Their credentials do not act unless chosen; a read-only account cannot block another account. |

## Interaction inventory draft

| Use case | Interaction | Kind |
|---|---|---|
| `merge-pull-request` | Confirm a merge with a chosen strategy | changing |
| `merge-pull-request` | Read the merge result | observing, inside the changing goal |
| `merge-pull-request` | Retry after a changed head | changing variant |
| `update-pull-request-branch` | Confirm a branch update with a chosen method | changing |
| `update-pull-request-branch` | Read the branch update result | observing, inside the changing goal |

The E2E cut is decided at Handoff.

## Elaboration review

The two use case files are written:

- `use-cases/merge-pull-request.md`
- `use-cases/update-pull-request-branch.md`

- **Rules complete:** approval and readiness, strategy filtering, acting
  account, confirmation and head pin, pending action, stacked scope, the finite
  result set, own-merge read, and the no-other-mutation boundary.
- **Examples concrete:** named repositories, accounts, strategies, heads, merge
  states, failing checks, stacks, and conflicts.
- **Contract unambiguous:** every extension branches from a main-flow step and
  protects a named guarantee; the merge use case declares the changed GitHub
  state and the read notification consequence; the branch update declares the
  head change and the absence of activity.
- **Preconditions:** all hold before the trigger and are not established by the
  main flow.
- **Implementation independence:** Goal, Trigger, Main flow, and Guarantees name
  GitHub, accounts, and observable outcomes, not protocols or libraries.
- **Relationships:** neither use case includes or extends the other; both use
  the inbox read model and the existing observation cycle.
- **Corrections during review:** Q2 separated the branch update from
  rebase-and-merge; Q7 narrowed the own-merge rule to merges requested through
  the inbox; Q5 added the acting account to the confirmation.
- **Open questions:** none. Q1-Q7 are closed.

## Handoff

Confirmed 2026-12-04 by the operator (Lgtm).

| Use case | Permanent leaf | Relationship |
|---|---|---|
| `merge-pull-request` | `givn/specs/merge-pull-request/usecase.md` (new) | standalone |
| `update-pull-request-branch` | `givn/specs/update-pull-request-branch/usecase.md` (new) | standalone |

Seeds: `passuff-merge-pull-request` (start 1), then
`passuff-update-pull-request-branch` (start 2, depends on the first).
Published topic: `docs/ideation/pull-request-actions.md`.
