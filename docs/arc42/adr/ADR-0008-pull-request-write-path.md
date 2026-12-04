---
status: accepted
date: 2026-12-04
decision-makers: passuff maintainer (operator)
consulted: none
informed: none
---

# Use a narrow write path with the channel GitHub supports per merge

## Context and Problem Statement

passuff is a read-only observer. The pull request merge action is the first
GitHub mutation: the terminal inbox offers it, the developer confirms the
acting account, strategy, and head, and the product reports the result. GitHub
supports the GraphQL `mergePullRequest` mutation for standalone pull requests,
but documents that it does not support stacked pull requests; the asynchronous
REST merge endpoint is required for a stack, and it also supports standalone
pull requests. The product must keep the per-account credential model, the
read-only fallback, and the existing state compatibility.

## Decision Drivers

- Merge must work for standalone and stacked pull requests.
- The acting account must be explicit and must have write permission.
- A read-only account must leave the action unavailable, not fail silently.
- The write surface stays narrow: no approve, comment, close, edit, or admin
  bypass.
- The persisted state must stay compatible and inspectable.

## Considered Options

- GraphQL merge mutation only.
- Asynchronous REST merge endpoint only.
- GraphQL for standalone, asynchronous REST for stacks.
- Delegate the mutation to the gh CLI.

## Decision Outcome

Chosen option: "GraphQL for standalone, asynchronous REST for stacks", because
it uses the supported channel for every shape while keeping the standalone
path small and the stack path correct.

### Consequences

- Good, because stacked merges use the endpoint GitHub documents as required.
- Good, because the result model covers merged, enqueued, pending, failed, and
  refused for both channels.
- Bad, because the adapter gains a REST client, a second response mapping, and
  an asynchronous poll path.
- Bad, because a write-capable credential is now required for the action; a
  read-only account leaves the action unavailable.

### Confirmation

The Gherkin scenarios "An approved, clean pull request offers merge", "A
stacked merge names the downstack members", and "Developer merges an approved
pull request from the inbox" exercise the gate, the stack scope, and the real
TUI path; the action component tests cover the standalone and stack channels
and the failure mapping.

## Pros and Cons of the Options

### GraphQL merge mutation only

- Good, because the existing GraphQL client and error mapping are reused.
- Bad, because GitHub documents that it does not support stacked pull requests,
  which the product already models.

### Asynchronous REST merge endpoint only

- Good, because one channel supports both shapes.
- Bad, because the standalone case gains the asynchronous poll path and a REST
  client it does not need.

### GraphQL for standalone, asynchronous REST for stacks

- Good, because each shape uses the supported channel.
- Neutral, because the adapter carries two mappings.
- Bad, because the result model must normalize two response shapes.

### Delegate to the gh CLI

- Good, because passuff would not handle the token.
- Bad, because the gh active login may differ from the watching account and the
  per-account expected-login model would no longer govern the action.

## More Information

- Design: `givn/changes/passuff-merge-pull-request/design.md`.
- Use case: `givn/specs/merge-pull-request/usecase.md`.
- Context: chapter 03 and the pull request write path in chapter 08.

## Amendment (2026-12-04): branch update

The `passuff-update-pull-request-branch` change adds a second operation to the
same write path. The decision stays narrow:

- The inbox offers a branch update only for a watched, visible, open pull
  request whose merge state is behind. The two methods are rebase the branch
  onto its base and merge the base into the branch.
- The acting account is chosen from configured accounts that can write; the
  watching account supplies the observation. The service rechecks the open
  state, the behind merge state, the pending action, the observed head, and the
  acting account's write permission at confirmation.
- The update is one synchronous GraphQL `updatePullRequestBranch` mutation with
  `pullRequestId`, `expectedHeadOid`, and `updateMethod` set to `REBASE` or
  `MERGE`. There is no asynchronous poll, no REST merge request, and no stack
  scope.
- The pending action is shared with merge and blocks either operation. A
  pending branch update left by a previous run settles as failed "branch update
  result unavailable" at startup.
- The result is updated or failed with a reason. The pull request stays open and
  no other mutation is sent. The branch update does not resolve conflicts,
  rewrite local history, or push from a checkout.
- The head change follows the existing commit and push rule, so it produces no
  activity and no notification.

Alternatives considered: rebase-and-merge (an existing merge strategy that does
not unblock a behind branch), a local rebase (no checkout, credentials, or
conflict surface), and the REST update-branch route (no expected-head pin in the
chosen contract). The GraphQL mutation carries the expected head.

Consequences of the amendment:

- Good, because a behind branch is updated from the inbox with the confirmed
  method and head.
- Good, because the branch update reuses the existing observation, acting
  account, pending action, and result surfaces.
- Bad, because the write gateway and the pending action carry a second
  operation and a second result.
- Bad, because state compatibility depends on the optional
  `branch_update_result` field and the new pending action variant; the state
  version stays 3.

Confirmation: the Gherkin scenarios "The chosen update method is sent", "A
changed head refuses the update before the request", "An update failure reports
the reason and clears the pending action", "A pending update left by a previous
run is reported failed", and "Developer updates a behind pull request branch
from the inbox" exercise the gate, the mutation mapping, the shared pending
action, restart reconciliation, and the real TUI path.
