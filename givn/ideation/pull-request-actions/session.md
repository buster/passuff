# Session: pull-request-actions

- Phase: Handoff (complete)
- Progress: Frame confirmed 2026-12-04; personas confirmed as reuse-only; nine
  terms confirmed; Event Storming complete with a rendered legend and three
  focused diagrams; two-use-case cut confirmed 2026-12-04 (Lgtm); both use
  cases elaborated; Q1-Q7 closed; handoff confirmed 2026-12-04; topic
  published; seeds written; nine terms added to the glossary; persona record
  appended
- Next: run `/givn-propose passuff-merge-pull-request`, then
  `passuff-update-pull-request-branch` when the first change is ready
- Last updated: 2026-12-04

## Decisions

### Persona set

- Context: the Frame lists Developer, Maintainer, GitHub, pull request
  participants, and other accounts as stakeholders. The project has one
  confirmed persona, `multi-account-developer`.
- Chosen: reuse `multi-account-developer` with a topic stance. Rejected: a new
  `passuff-maintainer` persona because the user chose reuse-only and the
  maintainer interests can be cited from `docs/arc42/02`.
- Consequence: GitHub, pull request participants, and other accounts have no
  persona; they are an external system, affected parties without a review role,
  and credential identities.

### Domain terms

- Context: Event Storming needed vocabulary for the GitHub write path.
- Chosen: nine terms confirmed 2026-12-04 (Lgtm): Merge strategy, Review
  decision, Merge state, Acting account, Branch update, Merge result, Confirmed
  head, Pending action, Merge queue.
- Rejected: coining Merge readiness before Q1 closes; treating a pending action
  as a new aggregate.
- Consequence: the event chain, read models, and future use cases use these
  terms. Pending action and Merge result are records on the Watched Pull
  Request aggregate.

### Event Storming

- Context: two mutation chains share the existing observation cycle.
- Chosen: reuse the Watched Pull Request and Activity Record aggregates; model
  the merge and branch update requests as a pending action record. The legend
  and three focused diagrams render with `mermaid-cli`.
- Rejected: a new Pull Request Action aggregate because the pending request is a
  record inside the existing consistency boundary; a single canvas because the
  first render at 784x550 was illegible.
- Consequence: all seven behavior questions are closed; the branch update is
  a separate goal from rebase-and-merge.

## Persona inventory

| Stakeholder type | Persona | Basis |
|---|---|---|
| Developer (operator) | `multi-account-developer` (reuse, base 2026-11-02) | Same person and authority to merge; adds a topic stance on deliberate merge and read-only fallback. |
| Maintainer (same person) | none | Reuse-only decision; code-maintenance interests are cited from `docs/arc42/02`. |
| GitHub | none | External system; enforces review, branch protection, merge queue, and stack rules; no persona interests. Appears as a supporting actor. |
| Pull request participants | none | Affected parties who do not use passuff; their interests are represented by GitHub's review and branch protection rules; no review role in this project. |
| Other configured accounts | none | Credential identities, not people; they act only when selected. Covered by Q3. |

### Use case cut

- Context: Event Storming produced two changing chains, merge and branch update.
- Chosen: two leaf `!` use cases, `merge-pull-request` and
  `update-pull-request-branch`, confirmed 2026-12-04 (Lgtm).
- Rejected: a summary use case and a single combined "act on a pull request"
  goal because each goal has its own success guarantee and either can stop
  independently.
- Consequence: elaboration starts with `merge-pull-request`; Q1 is closed,
  then Q3, Q4, Q5, Q6, Q7; Q2 belongs to the branch update.

### Q1 approval condition

- Context: the request says "when a PR was approved"; passuff stored no current
  decision, and GitHub exposes both a review decision and a merge state.
- Chosen: merge is available when the review decision is approved and the merge
  state is clean. Rejected: review decision alone because it offers merges
  GitHub can refuse; latest approving review because it is stale; no client gate
  because it contradicts the request.
- Consequence: a repository with no required reviews and no approval has no
  approved decision, so merge stays unavailable and the browser is the fallback.

### Q3 acting account

- Context: the inbox flattens accounts, a mutation uses one credential, and the
  confirmed Frame says a read-only account must not block another account.
- Chosen: the developer chooses from accounts with write access; the watching
  account is preselected when it can write. Rejected: the watching account
  because a read-only account would block the action; a configured default
  because it can block a personal pull request; the gh active account because
  it breaks the per-account credential model.
- Consequence: the confirmation names the acting account and lists only writers.

### Q4 merge strategies

- Context: the request names squash and rebase; GitHub also offers a merge
  commit, and a repository can disable any method.
- Chosen: squash and rebase, filtered by the repository's allowed methods; if
  neither is allowed, the action is unavailable with a reason. Rejected:
  squash and rebase only because it can offer a disabled method; all three
  because it adds an unrequested strategy; only allowed methods because it adds
  merge commit; one configured default because it removes the choice.
- Consequence: the confirmation lists only allowed strategies; a
  merge-commit-only repository keeps the browser fallback.

### Q5 confirmation and result

- Context: a merge is not reversible by an unmerge; the head can change after
  approval; branch protection or a merge queue can defer or refuse.
- Chosen: confirm a dialog naming the pull request, acting account, strategy,
  and confirmed head; pin the head; report merged, enqueued, pending, refused,
  or failed. Rejected: typing the number because the friction is
  disproportionate; confirming without a head pin because it can merge unseen
  code; no confirmation because a mistyped key can merge.
- Consequence: a stacked merge confirmation also names the downstack members
  once Q6 closes.

### Q6 stacked merge

- Context: GitHub's asynchronous merge endpoint is required for stacks; a stack
  merge is atomic and includes every open downstack member.
- Chosen: merge the selected member and let GitHub apply the stack rule; the
  confirmation and result name the selected member and the downstack members.
  Rejected: a separate stack action because the single-member path is not a
  separate supported effect; refusing stacks because the project models them;
  the legacy endpoint because it does not support stacks.
- Consequence: one command may merge several pull requests, so the scope is
  shown before confirmation and reported after it.

### Q7 own-merge notification

- Context: R8 notifies on any merge; R9 treats only comments and reviews as own
  actions; the action result already reports a merge from the inbox.
- Chosen: suppress the notification and record the merge read when passuff
  requested it. A merge outside passuff still notifies. Rejected: suppress and
  do not record because it omits the state change; notify like any merge
  because it self-interrupts; record unread without a notification because the
  unread count grows for an action just taken.
- Consequence: `watch-pull-requests` R8 and R9 gain a narrow exception for a
  merge requested through the inbox.

### Q2 branch update meaning

- Context: "rebase the PR as a whole" fits a branch update, rebase-and-merge,
  or a local rebase; "if it is needed" points to a behind branch.
- Chosen: update the branch onto its base; the pull request stays open.
  Rejected: rebase-and-merge because it is already a Q4 merge strategy; local
  rebase because passuff has no checkout; both because two similar actions
  would need explanation.
- Consequence: `update-pull-request-branch` is a separate use case from
  `merge-pull-request`; it changes the head and produces no notification.
