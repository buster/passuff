# Proposal: passuff-merge-pull-request

## Release note

passuff can merge an approved, clean watched pull request from the terminal inbox with squash or rebase, including every open downstack member, and reports the result.

## Use-Case Context

- Use-case ID: merge-pull-request

- Ideation topic: pull-request-actions

- Seed path: `givn/ideation/pull-request-actions/changes/passuff-merge-pull-request.md`

- Confirmed Personas: multi-account-developer, confirmed 2026-11-02 and extended by the 2026-12-04 running record.

## Review Context

- Review kind: self-review
- Reason: the operator is the only reviewer in this single-operator project; the change visibly changes the terminal inbox, so the design records the terminal visual contract and the confirmed persona.

## Problem / Opportunity

passuff observes every watched pull request and already shows its state, CI
result, stack position, and activity. It never writes to GitHub. When a pull
request is approved and ready, the developer must leave the inbox for the
browser or another terminal to merge it. The same is true when a branch falls
behind its base: the developer sees the state but cannot update the branch.

The gap costs a context switch at the moment the developer has the least
reason to leave: the inbox already shows the approval, the readiness, the head,
and the stack. It also makes the multi-account case worse, because the
developer must remember which account can write before opening GitHub.

## Proposed Solution

The terminal inbox gains two actions on a watched pull request.

- **Merge an approved, clean pull request.** The inbox offers merge only when
  GitHub reports the review decision as approved and the merge state as clean.
  The offered strategies are squash and rebase, filtered by the repository's
  allowed methods; merge commit is not offered. A repository that allows
  neither leaves merge unavailable and keeps the browser fallback.
- **Choose the acting account.** The confirmation lists configured accounts
  that can write to the repository; the account that watches the pull request
  is preselected when it can write. A read-only account leaves the action
  unavailable with a reported reason.
- **Confirm and pin.** The developer confirms the pull request, acting account,
  strategy, and confirmed head. The request carries that head, so a change
  after confirmation is refused instead of merging unseen code.
- **Report the result.** The inbox reports merged, enqueued, pending, refused,
  or failed, with a reason for a refusal or failure. A pending asynchronous
  merge is polled to a final result.
- **Stacks.** Merging a member follows GitHub's stack rule and includes every
  open downstack member. The confirmation and result name the selected member
  and the downstack members.
- **Own merge.** A merge requested through the inbox is recorded read and does
  not notify. A merge the developer performs outside passuff remains a state
  change that notifies.
- **No other mutation.** passuff never approves, comments on, closes, reopens,
  or edits the pull request, and never bypasses branch protection.

## Capability Routing

`givn spec route --change passuff-merge-pull-request` reported no signal
because the top candidates tied. The decision is recorded directly.

| Proposed capability | Route's recommendation | Decision | Rationale |
|---|---|---|---|
| pull-request-merge | no signal | NEW in merge-pull-request | The capability is the new changing goal of the use case. No existing capability owns a GitHub mutation. |
| activity-inbox | no signal | EXTEND activity-inbox | The state-version scenario modifies the existing activity-inbox capability; it adds no new capability. |

## Out of Scope

- Approving, commenting on, closing, reopening, or editing the pull request.
- Reviewing code diffs.
- Merge commit as a strategy, and a repository that allows neither squash nor
  rebase.
- Auto-merge scheduling, admin bypass, and branch protection changes.
- Local git operations: checkout, local rebase, cherry-pick, push.
- A command-line merge action; the terminal inbox is the channel.
- Merging a pull request outside the watch scope or focus.
- The branch update action; it is the separate change
  `passuff-update-pull-request-branch`.

## Seed Question Status

The seed's accepted decisions answer every intersecting question. Q2 belongs to
the branch update change and does not intersect this change.

| Seed question | Status | Source |
|---|---|---|
| Q1 approval condition | answered | Seed accepted decisions; `questions.md` Q1: approved and clean. |
| Q3 acting account | answered | Seed accepted decisions; `questions.md` Q3: choose from writers. |
| Q4 merge strategies | answered | Seed accepted decisions; `questions.md` Q4: squash and rebase, filtered by the repository. |
| Q5 confirmation and result | answered | Seed accepted decisions; `questions.md` Q5: confirm with a pinned head; five-state result. |
| Q6 stacked merge | answered | Seed accepted decisions; `questions.md` Q6: the selected member and every open downstack member. |
| Q7 own-merge notification | answered | Seed accepted decisions; `questions.md` Q7: record read and do not notify when passuff requested it. |
| Q2 branch update meaning | out of scope | Owned by `passuff-update-pull-request-branch`. |

## Rebuild finding

- Outcome: `spec gap`
- Artifact: `givn/specs/merge-pull-request/usecase.md` (R3, R8, R12, R13,
  extensions 2c and 3e) and the delta feature's failure scenarios. The
  Specification did not require the service to recheck the acting account's
  write permission after the overlay opens, did not force the cross-account
  owner path in the fixture, and did not bound the pending-result poll. The
  second fresh rebuild exposed all three.

## Open Questions

None. The seed decisions and the confirmed use case close every question; the
design records the Ise rebuild decision and the implementation choices.
