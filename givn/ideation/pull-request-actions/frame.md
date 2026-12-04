# Frame: pull-request-actions

Confirmed: 2026-12-04 by the operator (Lgtm). This confirmation covers the two
goals, the boundaries above, and the stakeholder list; it does not authorize
implementation, change creation, or delivery order.

## Problem in one sentence

passuff tells the developer when a pull request needs attention, but completing
it still means leaving the inbox for GitHub or another terminal, so the
developer context-switches and acts against a view that may be stale.

If the named solutions are the answer, the questions are:

- "How does the developer merge an approved pull request from the inbox with a
  chosen strategy?"
- "How does the developer bring a behind pull request branch up to date from
  the inbox?"
- "What makes a pull request ready to merge, observably?"

## Goal

Two outcomes, one topic, separate future changes:

1. The developer merges an approved pull request from the terminal inbox with a
   chosen merge strategy, after a confirmation, and sees the result.
2. The developer brings a behind pull request branch up to date from the
   terminal inbox, by rebasing the branch onto its base or by merging the base
   into it, and sees the result.

The two outcomes are separable: a developer may merge without ever updating a
branch, and may update a branch long before it is approved.

## Scope

Inside:

- Merge initiated from the terminal inbox for a watched pull request, with the
  merge strategy chosen by the developer (squash and rebase are named;
  merge commit is open: Q4).
- Branch update initiated from the terminal inbox, by rebase or merge, when the
  branch is behind its base.
- The observable approval condition that allows a merge. "Approved" is open:
  GitHub's review decision, the developer's own approving review, or branch
  protection readiness (Q1).
- The acting account and its write permission (Q3).
- A confirmation that names the pull request, the action, and the head commit
  the developer saw (Q5).
- The result: merged, enqueued, pending, refused, or failed, and the inbox state
  after it (Q5).
- Stacked pull requests: merging a member applies GitHub's stack rule, and the
  asynchronous merge endpoint is the supported channel (Q6).
- The developer's own merge in the inbox and in notification classification.
- Read-only behavior when the acting account cannot write: the action is
  unavailable with a reported reason, not a silent failure.

Outside:

- Approving, commenting on, closing, reopening, or editing a pull request.
- Reviewing code diffs.
- Local git operations: checkout, local rebase, cherry-pick, push.
- Scheduling an auto-merge as a separate action. Merge queue behavior is inside
  only as a result of a requested merge.
- Admin bypass of branch protection.
- Creating, extending, or dissolving stacks.
- Windows and non-GitHub forges.
- Notification rules for other people's actions, owned by
  `watch-pull-requests`.

## Stakeholders

| Stakeholder | Interest |
|---|---|
| Developer (operator) | Completes an approved pull request from the inbox without switching tools; sees the result; never merges state they did not review. |
| Maintainer (same person) | A small, testable Rust codebase; a UI-agnostic core; explicit confirmation before mutation; no hosted infrastructure; read-only fallback when credentials cannot write. |
| GitHub | Receives write requests; enforces review, branch protection, merge queue, and stack rules; may defer or refuse a merge. |
| Pull request participants (authors, reviewers) | Their approval makes the action available; they see the merge or branch update as a change on the pull request. |
| Other configured accounts | Their credentials do not act unless chosen; an account without write permission cannot block another account's action. |

## Research protocol

Commands and sources read before framing:

- `givn status`: no active change, 14 archived changes.
- `givn spec tree`: six use cases, 179 scenarios; `watch-pull-requests` (69),
  `inspect-watch-status` (11), `review-activity-inbox` (72),
  `review-pull-request-stacks` (7), `change-watch-scope` (18),
  `set-up-passuff` (8).
- `givn instructions start`, `ideation`, `dialog`, `domain-modeling`.
- `README.md`, `docs/reference.md`, `docs/glossary.md`,
  `docs/domain-model.md`, `docs/arc42/01` to `03`.
- `givn/ideation/inbox-scope-and-stacks/` (frame, questions, event storming,
  use cases) for topic shape and prior decisions.
- `givn/personas/multi-account-developer.md` and the sibling topic persona.
- Code: `crates/passuff-core/src/github.rs` (GraphQL operations; no
  `reviewDecision`, `mergeable`, or `mergeStateStatus`; no REST client),
  `crates/passuff-core/src/domain.rs` (`WatchedPullRequest` keeps seen review
  ids, not a decision; `node_id` is stored), `crates/passuff-core/src/inbox.rs`
  (`PullRequestView` flattens accounts; no acting account or node id),
  `crates/passuff-core/src/credential.rs` and
  `crates/passuff-config/src/lib.rs` (credential modes),
  `crates/passuff-cli/src/tui.rs` and `tui_main.rs` (`TuiAction` has no GitHub
  write action), `crates/passuff-cli/src/gh_login.rs` (gh used for auth, not
  API calls).
- GitHub GraphQL schema: `mergePullRequest` (recommends the asynchronous REST
  API; does not support stacked pull requests), `updatePullRequestBranch`
  (`MERGE` or `REBASE`), `PullRequestReviewDecision`, `MergeStateStatus`,
  `MergeableState`.
- GitHub REST documentation: `PUT /pulls/{number}/merge-async` (required for
  stacked pull requests; returns pending, merged, enqueued, or failed;
  202 with a UUID to poll), `PUT /pulls/{number}/update-branch`.

## What the project already owns

| Knowledge | Owner |
|---|---|
| Observation, eligibility, classification, notification rules | `watch-pull-requests` use case and `pr-activity-notification` capability |
| Inbox read model, read state, terminal UI navigation | `review-activity-inbox` use case and `activity-inbox`, `inbox-navigation` capabilities |
| Stack grouping and read-only stack metadata | `review-pull-request-stacks` use case and `stacked-inbox` capability |
| Watch scope and focus configuration | `change-watch-scope` use case, `watch-scope` capability |
| Account configuration and credential modes | `set-up-passuff` use case, `passuff-config`, `credential.rs` |
| Read-only posture toward GitHub | `docs/arc42/02`, `docs/arc42/03`, `docs/domain-model.md` |
| Domain vocabulary and structure | `docs/glossary.md`, `docs/domain-model.md` |
| Multi-account developer as review lens | `givn/personas/multi-account-developer.md` |

## Gaps

1. No mutation channel. `GitHubApiAdapter` posts GraphQL queries only. The
   asynchronous merge endpoint is REST and is required for stacked pull
   requests; no REST client exists.
2. No approval state. `NODES_QUERY` fetches `reviews` but not `reviewDecision`;
   `WatchedPullRequest` keeps seen review ids, not a current decision; the inbox
   view has no field for it.
3. No readiness state. `mergeable`, `mergeStateStatus`, and merge queue
   membership are not fetched or stored.
4. No acting account. `InboxView` flattens pull requests from every account;
   `PullRequestView` has no owning account or node id. `node_id` exists in the
   persisted observation but is not exposed to the UI.
5. No confirmation or result model for mutation. `TuiAction` has no GitHub
   write action, and every failure type is an observation failure.
6. No own-merge rule. A state change notifies regardless of the actor; own
   actions cover comments and reviews only.
7. No stacked merge semantics. Merging a member can merge every open downstack
   pull request atomically; the asynchronous result can be pending, merged,
   enqueued, or failed.
8. No write-credential requirement. Existing documentation asks for read
   access; a personal access token or gh session may lack write permission.
