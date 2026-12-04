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
