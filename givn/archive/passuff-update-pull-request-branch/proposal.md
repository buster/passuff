# Proposal: passuff-update-pull-request-branch

## Release note

passuff can update a behind watched pull request branch from the terminal inbox by rebasing it onto its base or merging the base into it, using a chosen acting account, and reports the result.

## Use-Case Context

- Use-case ID: update-pull-request-branch
- Ideation topic: pull-request-actions
- Seed path: `givn/ideation/pull-request-actions/changes/passuff-update-pull-request-branch.md`
- Confirmed Personas: multi-account-developer, confirmed 2026-11-02 and extended by the 2026-12-04 running record.

## Review Context

- Review kind: self-review
- Reason: the operator is the only reviewer in this single-operator project; the change visibly changes the terminal inbox, so the design records the terminal visual contract and the confirmed persona.

## Problem / Opportunity

passuff observes every watched pull request and shows its state, CI result, stack position, and activity. When a branch falls behind its base, the inbox reports the merge state but offers no way to update the branch. The developer must leave the inbox for the browser or another terminal, even though the inbox already shows the merge state, the head, and the acting accounts.

The gap costs a context switch at the moment the developer is already looking at the blocking state. It also makes the multi-account case worse, because the developer must remember which account can write before opening GitHub.

## Proposed Solution

The terminal inbox gains a branch update action on a watched pull request.

- **Update a behind pull request.** The inbox offers the action only when the merge state is behind. The two methods are rebase the branch onto its base and merge the base into the branch. A pull request that is not behind leaves the action unavailable with the current merge state.
- **Choose the acting account.** The confirmation lists configured accounts that can write to the repository; the account that watches the pull request is preselected when it can write. A read-only account leaves the action unavailable with a reported reason.
- **Confirm and pin.** The developer confirms the pull request, acting account, method, and confirmed head. The request carries that head, so a change after the confirmation is refused instead of updating a head the developer did not see.
- **Report the result.** The inbox reports updated or failed, with a reason for a failure. A failed update leaves the branch and the pull request unchanged and keeps the browser fallback.
- **Pending action.** A branch update records a pending action that blocks another action on the same pull request until the result settles.
- **Own action.** A branch update changes the head and produces no activity or notification. The next observation shows the new head and merge state.
- **No other mutation.** passuff never merges, approves, comments on, closes, reopens, or edits the pull request, and never resolves conflicts, rewrites local history, or pushes from a local checkout.

## Capability Routing

`givn spec route --change passuff-update-pull-request-branch` reported no signal because the top candidates tied. The decision is recorded directly.

| Proposed capability | Route's recommendation | Decision | Rationale |
|---|---|---|---|
| pull-request-branch-update | no signal | NEW in update-pull-request-branch | The branch update is a new changing goal with its own preconditions, methods, confirmation, and result; no existing capability owns it. The inbox view shows its result as part of the same capability, and the head-change no-notification rule stays with watch-pull-requests. |

## Out of Scope

- Merging, approving, commenting on, closing, reopening, or editing the pull request.
- Local rebase, local checkout, conflict resolution, or push.
- Auto-merge scheduling and branch protection changes.
- A command-line branch update; the terminal inbox is the channel.
- A pull request outside the watch scope or focus.
- The merge action; it is the archived change `passuff-merge-pull-request`.

## Seed Question Status

The seed's accepted decisions answer every intersecting question. Q1, Q4, Q6, and Q7 belong to the archived merge change and do not intersect this change.

| Seed question | Status | Source |
|---|---|---|
| Q2 branch update meaning | answered | Seed accepted decisions; `questions.md` Q2: update the branch onto its base, not rebase-and-merge or a local rebase. |
| Q3 acting account | answered | Seed accepted decisions; `questions.md` Q3: choose from accounts with write access, watching account preselected. |
| Q5 confirmation and result | answered | Seed accepted decisions; `questions.md` Q5: confirm the pull request, account, method, and pinned head; the result is updated or failed. |
| Q1 approval, Q4 merge strategies, Q6 stacks, Q7 own-merge notification | out of scope | Owned by the archived merge change; a branch update does not merge. |

## Open Questions

None. The seed decisions and the confirmed use case close every question; the design records the Ise rebuild decision and the implementation choices.
