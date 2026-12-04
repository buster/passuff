# Change seed: passuff-update-pull-request-branch

Status: proposed by passuff-update-pull-request-branch

- Use-case IDs: update-pull-request-branch
- Topic: pull-request-actions
- Personas: multi-account-developer
- Suggested start: 2 of 2; depends on `passuff-merge-pull-request` for the
  shared merge-state observation, acting-account selection, confirmed head, and
  result view.
- Handoff: ready for `/givn-propose`

## Accepted decisions

Full option matrix, examples, gains, and costs: `questions.md` Q2, Q3, and Q5.

### "Rebase the PR as a whole" means update the branch onto its base

- Context: the phrase fits a branch update, rebase-and-merge, or a local
  rebase; "if it is needed" points to a behind branch.
- Options:
  1. **Update the branch onto its base**: the pull request stays open.
     In practice: a branch behind `main` is replayed onto `main`; the head
     changes and the pull request becomes mergeable.
     Gain: matches the request; no local checkout. Cost: rewrites the head and
     can fail on a conflict.
  2. **Rebase-and-merge**: the pull request closes.
     In practice: the merge strategy from the merge seed.
     Gain: no separate action. Cost: already covered by the merge strategy and
     does not unblock a behind branch.
  3. **Local rebase**: passuff rewrites a local clone.
     In practice: the developer needs a checkout.
     Gain: full commit control. Cost: no checkout, credentials, or conflict
     surface in passuff.
  4. **Both update and rebase-and-merge**: two similar actions.
     In practice: the developer rebases first, then merges.
     Gain: covers both readings. Cost: two names to explain; the outcomes are
     already covered by the merge strategy and the branch update.
- Chosen: **Update the branch onto its base** because "if it is needed" points
  to a behind branch and rebase-and-merge is already covered. Rejected: the
  others for the reasons above.

### The developer chooses the acting account from writers

- Context: shared with `passuff-merge-pull-request`; the branch update uses one
  credential, and a read-only account must not block another account.
- Chosen: **Choose from writers**, the same rule as the merge seed. Rejected:
  watching account, configured default, and gh active account for the same
  reasons recorded in the merge seed.

### Confirm the pull request, account, method, and confirmed head

- Context: a branch update changes the pull request head; a conflict or a
  changed head can make it fail.
- Options:
  1. **Confirm with a pinned head**: one dialog; a changed head is refused.
  2. **Type the pull request number**: strongest; slow.
  3. **Confirm without a pin**: can update a head the developer did not see.
  4. **No confirmation**: a mistyped key can update the branch.
- Chosen: **Confirm with a pinned head** because it is the same deliberate
  boundary as the merge. Rejected: the others for the reasons above.
- Result: updated or failed, with a reason for a failure.

### A branch update changes the head and does not notify

- Context: R10 says a commit or push produces no notification; the branch
  update is a head change.
- Options:
  1. **No notification; update the head**: the inbox shows the new head and
     merge state.
  2. **Record a state change**: the update becomes activity.
  3. **Notify**: the developer is interrupted by their own action.
- Chosen: **No notification; update the head** because the branch update is a
  code change, not an activity event. Rejected: a state-change record or a
  notification because they contradict R10.

## Open questions

None. The proposal decides the branch-update request shape, the head pin, the
result view, and whether the pending-action record is shared with the merge
seed.
