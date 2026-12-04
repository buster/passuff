# Ideation: pull request actions

Status: handoff confirmed 2026-12-04. Two change seeds are ready; no change has
been proposed or implemented.

## Why this topic exists

passuff observes pull requests but never writes to GitHub. The developer sees an
approved pull request and still has to leave the inbox to merge it, and sees a
branch behind its base and still has to leave the inbox to update it. The
terminal inbox already shows the state the action depends on, so the action
belongs there.

This topic turns that request into two change-ready use cases: merge an
approved, clean pull request, and bring a behind pull request branch up to date.

## Decisions

| ID | Question | Chosen | Rejected and why |
|---|---|---|---|
| Q1 | What makes a merge available? | The review decision is approved and the merge state is clean. | Review decision alone: branch protection can refuse. Latest review: stale. No gate: contradicts the request. |
| Q2 | What does "rebase the PR as a whole" mean? | Update the branch onto its base; the pull request stays open. | Rebase-and-merge: already a merge strategy. Local rebase: no checkout. Both: two similar actions. |
| Q3 | Which account acts? | The developer chooses from accounts that can write; the watching account is preselected when it can write. | Watching account: a read-only account blocks. Default: can block a personal pull request. gh active: breaks per-account credentials. |
| Q4 | Which merge strategies are offered? | Squash and rebase, filtered by the repository's allowed methods; merge commit is not offered. | Squash and rebase only: can offer a disabled method. All three: adds an unrequested strategy. Allowed methods: adds merge commit. One default: removes the choice. |
| Q5 | What confirmation and result does a merge show? | Confirm the pull request, account, strategy, and confirmed head; pin the head; report merged, enqueued, pending, refused, or failed. | Type the number: friction. No pin: can merge unseen code. No confirmation: accidental merges. |
| Q6 | How are stacked pull requests merged? | Merge the selected member; GitHub applies the stack rule; the confirmation and result name every open downstack member. | Separate stack action: no separate supported effect. Refuse stacks: excludes the modeled case. Legacy endpoint: does not support stacks. |
| Q7 | Does the developer's own merge notify? | Record it read and do not notify when passuff requested it; a merge outside passuff still notifies. | Do not record: history hole. Notify: self-interruption. Unread without notification: the unread count grows. |

Full records with options, gains, costs, and examples:
[`questions.md`](../../givn/ideation/pull-request-actions/questions.md).

## Terms

Confirmed 2026-12-04 and promoted to the durable glossary:

| Term | Meaning |
|---|---|
| Merge strategy | The method that determines how a pull request's commits enter its base branch: a merge commit, a squash into one commit, or a rebase of each commit. |
| Review decision | GitHub's current aggregate review state for a pull request: approved, changes requested, or review required. |
| Merge state | GitHub's readiness classification: clean, blocked, behind, dirty, draft, unstable, unknown, or has hooks. |
| Acting account | The configured account whose credential performs a GitHub mutation. |
| Branch update | Bringing a pull request branch up to date with its base, leaving the pull request open. |
| Merge result | The outcome of a merge request: merged, enqueued, pending, refused, or failed. |
| Confirmed head | The head commit the developer saw and confirmed; GitHub refuses the action if the head changed. |
| Pending action | The recorded merge or branch update request whose result has not arrived. |
| Merge queue | GitHub's queue that defers a merge until required checks pass. |

No rejected terms. The definitions, contrast pairs, and collision checks are in
[`domain-terms.md`](../../givn/ideation/pull-request-actions/domain-terms.md).

## Domain model

Two chains share the existing observation cycle.

**Merge.** The developer selects an approved, clean watched pull request,
confirms the acting account, strategy, and confirmed head, and passuff records a
pending action. The acting account sends the request to GitHub; a stacked merge
includes every open downstack member. GitHub reports merged, enqueued, pending,
failed, or refused. Pending is polled to a final result. The next observation
records the state change read and does not notify.

**Branch update.** The developer selects a watched pull request behind its base,
confirms the acting account, method, and confirmed head, and passuff records a
pending action. The acting account requests the update; GitHub updates the
branch or fails it. The next observation updates the head and merge state; a
head change is not activity and does not notify.

The aggregates stay `Watched Pull Request` and `Activity Record`. Pending action
and Merge result are records on the Watched Pull Request; Merge queue is a
GitHub mechanism; Watch scope and Focus are configuration. The rendered legend
and three focused diagrams are in
[`eventstorming.md`](../../givn/ideation/pull-request-actions/eventstorming.md).

The read-only posture in `docs/arc42/02`, `docs/arc42/03`, and
`docs/domain-model.md` changes with the two changes. The durable model update
belongs to their design.

## Use cases

### Merge a watched pull request

`merge-pull-request`, level `!`, primary actor Developer; supporting GitHub.

- Merge is available only on a watched, visible, open pull request whose review
  decision is approved and whose merge state is clean.
- The offered strategies are squash and rebase, filtered by the repository's
  allowed methods; merge commit is not offered.
- The developer confirms the pull request, acting account, strategy, and
  confirmed head; the head is pinned.
- A stacked merge includes every open downstack member; the confirmation and
  result name them.
- The result is merged, enqueued, pending, refused, or failed, with a reason.
- A merge requested through the inbox is recorded read and does not notify.
- Minimal guarantee: no request without an approved and clean condition and a
  confirmed head; a refusal leaves the pull request unchanged and reports the
  reason. Success: GitHub merged or queued the pull request, and the inbox shows
  the result and every affected stack member.

Full contract:
[`use-cases/merge-pull-request.md`](../../givn/ideation/pull-request-actions/use-cases/merge-pull-request.md).

### Bring a pull request branch up to date

`update-pull-request-branch`, level `!`, primary actor Developer; supporting
GitHub.

- Branch update is available only on a watched, visible, open pull request whose
  merge state is behind.
- The developer chooses rebase the branch onto its base or merge the base into
  the branch.
- The developer confirms the pull request, acting account, method, and confirmed
  head; the head is pinned.
- The result is updated or failed, with a reason.
- The pull request stays open; a head change is not activity and does not
  notify.
- Minimal guarantee: no request without a behind merge state and a confirmed
  head; a failure leaves the branch unchanged and reports the reason. Success:
  the branch includes its base, the pull request stays open, and the inbox shows
  the new head.

Full contract:
[`use-cases/update-pull-request-branch.md`](../../givn/ideation/pull-request-actions/use-cases/update-pull-request-branch.md).

## Change seeds

| Seed | Use case | Start | Dependencies |
|---|---|---|---|
| [`passuff-merge-pull-request`](../../givn/ideation/pull-request-actions/changes/passuff-merge-pull-request.md) | `merge-pull-request` | 1 | None. Adds the review-decision and merge-state observation, the acting account, the strategy filtering, the asynchronous and stacked merge path, the result view, and the own-merge rule. |
| [`passuff-update-pull-request-branch`](../../givn/ideation/pull-request-actions/changes/passuff-update-pull-request-branch.md) | `update-pull-request-branch` | 2 | Depends on the first seed for the shared merge-state observation, acting-account selection, confirmed head, and result view. |

Each seed carries its accepted decisions; the proposal decides the observation
fields, state migration, permission check, asynchronous polling and retention,
confirmation and result views, and the branch request shape.

## Permanent use-case mapping

| Use case | Permanent document |
|---|---|
| `merge-pull-request` | `givn/specs/merge-pull-request/usecase.md` (new) |
| `update-pull-request-branch` | `givn/specs/update-pull-request-branch/usecase.md` (new) |

Capabilities are routed by each proposal. No capability is claimed here.

## Persona

The developer lens is the existing `multi-account-developer`, with a 2026-12-04
running-record entry appended to the project persona. The proposed
`passuff-maintainer` persona was rejected because the user chose reuse-only; the
maintainer interests are cited from `docs/arc42/02`. GitHub, pull request
participants, and other configured accounts have no persona: they are an
external system, affected parties without a review role, and credential
identities.

## What this topic does not do

It does not propose or implement a change. It does not add approving,
commenting, closing, local git operations, auto-merge scheduling, admin bypass,
or stack creation. The user runs `/givn-propose` per seed when ready.
