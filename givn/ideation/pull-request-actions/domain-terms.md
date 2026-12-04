# Domain terms: pull-request-actions

Confirmed: 2026-12-04 by the operator (Lgtm). Every row records a
genus-and-differentia definition, a contrast pair, a collision check, and a
concrete domain sentence below the table.
Promoted to `docs/glossary.md` 2026-12-04.

| Term | Status | Definition | Contrast | First use | Collision check |
|---|---|---|---|---|---|
| Merge strategy | confirmed | The method that determines how a pull request's commits enter its base branch: a merge commit, a squash into one commit, or a rebase of each commit. | Merge strategy, not branch update method: a branch update method changes the pull request branch, not the base branch. | frame.md | `rg -in "merge strategy\|merge method\|merge mode" docs/glossary.md docs/domain-model.md givn/specs crates givn/ideation/inbox-scope-and-stacks -g '*.md' -g '*.rs' -g '*.feature'` -> 0 hits |
| Review decision | confirmed | GitHub's current aggregate review state for a pull request: approved, changes requested, or review required. | Review decision, not review: a review is one submitted assessment; the review decision is the current aggregate state. | frame.md | `rg -in "review decision\|approval decision" docs/glossary.md docs/domain-model.md givn/specs crates givn/ideation/inbox-scope-and-stacks -g '*.md' -g '*.rs' -g '*.feature'` -> 0 hits; `review state` -> 1 hit in `watch-pull-requests` R5, used generically for one review's state |
| Merge state | confirmed | GitHub's readiness classification for a pull request: clean, blocked, behind, dirty, draft, unstable, unknown, or has hooks. | Merge state, not merge result: the merge state says whether a merge can be requested now; the merge result says what happened after a request. | frame.md | `rg -in "merge state\|merge status\|mergeable\|merge readiness" docs/glossary.md docs/domain-model.md givn/specs crates givn/ideation/inbox-scope-and-stacks -g '*.md' -g '*.rs' -g '*.feature'` -> 0 hits |
| Acting account | confirmed | The configured account whose credential performs a GitHub mutation. | Acting account, not author: the author created the pull request; the acting account is the credential used to merge or update it. | frame.md | `rg -in "acting account\|active account\|actor account" docs/glossary.md docs/domain-model.md givn/specs crates givn/ideation/inbox-scope-and-stacks -g '*.md' -g '*.rs' -g '*.feature'` -> 0 hits |
| Branch update | confirmed | Bringing a pull request branch up to date with its base by rebasing onto it or merging it in, leaving the pull request open. | Branch update, not merge: a branch update changes the pull request branch and leaves the pull request open; a merge changes the base branch and closes the pull request. | frame.md | `rg -in "branch update\|update branch\|rebase branch" docs/glossary.md docs/domain-model.md givn/specs crates givn/ideation/inbox-scope-and-stacks -g '*.md' -g '*.rs' -g '*.feature'` -> 0 hits |
| Merge result | confirmed | The outcome of a merge request: merged, enqueued, pending, refused, or failed. | Merge result, not merge state: the merge result is the outcome of a request; the merge state is readiness before the request. | frame.md | `rg -in "merge result\|merge outcome\|merge response" docs/glossary.md docs/domain-model.md givn/specs crates givn/ideation/inbox-scope-and-stacks -g '*.md' -g '*.rs' -g '*.feature'` -> 0 hits |
| Confirmed head | confirmed | The head commit the developer saw and confirmed for an action; GitHub refuses the action if the head changed. | Confirmed head, not observed head: the observed head is the current GitHub value; the confirmed head is the value the developer accepted. | frame.md | `rg -in "confirmed head\|expected head\|head pin\|expected head oid" docs/glossary.md docs/domain-model.md givn/specs crates givn/ideation/inbox-scope-and-stacks -g '*.md' -g '*.rs' -g '*.feature'` -> 0 hits |
| Pending action | confirmed | The recorded merge or branch update request on a watched pull request whose result has not arrived. | Pending action, not activity record: a pending action is an outstanding request; an activity record is a retained event. | frame.md | `rg -in "pending action\|pending merge\|in-flight action" docs/glossary.md docs/domain-model.md givn/specs crates givn/ideation/inbox-scope-and-stacks -g '*.md' -g '*.rs' -g '*.feature'` -> 0 hits |
| Merge queue | confirmed | GitHub's queue that defers a merge until required checks pass instead of merging immediately. | Merge queue, not async merge: the merge queue is GitHub's scheduling mechanism; an async merge is passuff's request that GitHub process the merge in the background. | frame.md | `rg -in "merge queue" docs/glossary.md docs/domain-model.md givn/specs crates givn/ideation/inbox-scope-and-stacks -g '*.md' -g '*.rs' -g '*.feature'` -> 0 hits |

## Concrete domain sentences

- Merge strategy: "The developer merges `acme/api#42` with the squash strategy; the
  pull request lands as one commit on `main`."
- Review decision: "The review decision is approved, so the approval gate offers
  merge; a later changes-requested review changes the decision and closes the
  gate."
- Merge state: "The merge state is behind, so the branch update action is
  offered; after the update the merge state becomes clean."
- Acting account: "The work account is the acting account for `acme/api#42`; the
  personal account observes the same pull request without writing."
- Branch update: "The branch update replays the pull request's commits onto
  `main`; the pull request stays open."
- Merge result: "The merge result is enqueued; the pull request waits in the
  merge queue instead of merging immediately."
- Confirmed head: "The developer confirms head `1a2b3c`; a push to `9d8e7f`
  makes GitHub refuse the merge instead of merging unseen code."
- Pending action: "The merge request is a pending action until GitHub reports
  merged, enqueued, or failed."
- Merge queue: "The merge queue holds the pull request until required checks
  pass; the merge result is enqueued, not merged."
