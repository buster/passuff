# Change seed: passuff-merge-pull-request

Status: proposed by passuff-merge-pull-request

- Use-case IDs: merge-pull-request
- Topic: pull-request-actions
- Personas: multi-account-developer
- Suggested start: 1 of 2; no functional dependency.
- Handoff: ready for `/givn-propose`

## Accepted decisions

Full option matrix, examples, gains, and costs: `questions.md` Q1, Q3, Q4, Q5,
Q6, and Q7.

### Merge requires an approved review decision and a clean merge state

- Context: the request names "when a PR was approved"; GitHub exposes both a
  review decision and a merge state, and passuff stores neither today.
- Options:
  1. **Review decision approved**: offer on `APPROVED`.
     In practice: one approval with a failing required check still offers merge.
     Gain: one field. Cost: refusals from branch protection.
  2. **Latest approving review**: derive from observed reviews.
     In practice: an approval followed by changes requested still offers merge.
     Gain: no new field. Cost: stale and ignores dismissed reviews.
  3. **Approved and clean**: require `APPROVED` and `CLEAN`.
     In practice: a failing required check keeps merge unavailable with the
     reason shown.
     Gain: fewer refused merges. Cost: more fields and states.
  4. **No client gate**: offer on every open pull request.
     In practice: merge is offered before approval.
     Gain: no approval model. Cost: contradicts the request.
- Chosen: **Approved and clean** because it matches the request and the
  accuracy goal. Rejected: review decision alone because it can offer a refused
  merge; latest review because it is stale; no gate because it contradicts the
  request. A repository with no required reviews and no approval has no
  approved decision, so merge stays unavailable and the browser is the fallback.

### The developer chooses the acting account from writers

- Context: the inbox flattens accounts, a mutation uses one credential, and the
  confirmed Frame says a read-only account must not block another account.
- Options:
  1. **Watching account**: the selected row's account acts.
     In practice: a review-requested pull request acts as the account that
     received the request.
     Gain: no extra choice. Cost: a read-only account blocks the action.
  2. **Choose from writers**: the confirmation lists accounts that can write;
     the watching account is preselected when it can write.
     In practice: the personal account cannot write, so the work account is
     offered.
     Gain: matches the Frame. Cost: an extra choice and a permission check.
  3. **Configured default**: one account acts for every action.
     In practice: every merge uses the work account.
     Gain: one rule. Cost: a personal pull request may be blocked.
  4. **gh active account**: delegate to gh.
     In practice: the active gh login may differ from the watching account.
     Gain: no token handling. Cost: breaks the per-account credential model.
- Chosen: **Choose from writers** because it matches the Frame and the
  multi-account case. Rejected: watching account because a read-only account
  would block; default because it can block a personal pull request; gh active
  because it breaks the per-account credential model.

### Offer squash and rebase, filtered by the repository

- Context: the request names squash and rebase; GitHub also offers a merge
  commit, and a repository can disable any method.
- Options:
  1. **Squash and rebase only**: can offer a disabled method.
  2. **All three**: adds a strategy the request did not name.
  3. **Only allowed methods**: adds merge commit when allowed.
  4. **One configured default**: removes the per-request choice.
  5. **Squash and rebase, filtered**: the named strategies, only when allowed;
     a repository that allows neither keeps the browser fallback.
- Chosen: **Squash and rebase, filtered** because it matches the request and
  avoids a disabled method. Rejected: the others for the reasons above.

### Confirm the pull request, account, strategy, and confirmed head

- Context: a merge is not reversible by an unmerge; the head can change; branch
  protection or a merge queue can defer or refuse.
- Options:
  1. **Confirm with a pinned head**: one dialog; a changed head is refused.
  2. **Type the pull request number**: strongest; slow.
  3. **Confirm without a pin**: can merge unseen code.
  4. **No confirmation**: a mistyped key can merge.
- Chosen: **Confirm with a pinned head** because it is the deliberate boundary
  the request implies. Rejected: typing the number for friction; no pin for
  unseen code; no confirmation for accidental merges.
- Result: merged, enqueued, pending, refused, or failed, with a reason for a
  refusal or failure.

### A stacked merge includes every open downstack member

- Context: GitHub's asynchronous merge is required for stacks; a stack merge is
  atomic and includes every open downstack member.
- Options:
  1. **Merge the selected member and apply the stack rule**: the confirmation
     and result name the downstack members.
  2. **Separate stack action**: two merge paths; the single-member path is not
     a separate supported effect.
  3. **Refuse stacks**: excludes the case the project models.
  4. **Legacy endpoint**: does not support stacks.
- Chosen: **Merge the selected member and apply the stack rule** because it is
  the supported path and makes the scope visible. Rejected: the others for the
  reasons above.

### A merge requested through the inbox is recorded read and does not notify

- Context: R8 notifies on any merge; R9 treats only comments and reviews as own
  actions; the action result already reports the merge.
- Options:
  1. **Suppress and record read**: no notification; one read record.
  2. **Suppress and do not record**: history omits the merge.
  3. **Notify like any merge**: self-interruption.
  4. **Record unread without notification**: the unread count grows.
- Chosen: **Suppress and record read** because the result is already reported
  and the history stays complete. Rejected: the others for the reasons above.
  A merge performed outside passuff still notifies.

## Open questions

None. The proposal decides the observation fields, the state migration, the
permission check, asynchronous polling and retention, and the terminal
confirmation and result views.
