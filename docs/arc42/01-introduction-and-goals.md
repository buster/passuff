# 1. Introduction and Goals

## Requirements overview

passuff is a local watcher for GitHub pull requests, built as a reusable core
library with a command-line adapter. A developer with one or more GitHub
accounts configures those accounts and receives a desktop notification with
sound only when something they care about changes on a pull request they
authored. A terminal UI consumes the same core and read model.

The essential requirements are:

- Observe every pull request authored by any configured account, across all
  readable repositories.
- Notify on another person's comment or review, a review submission, a CI
  failure or recovery, and a merge or close.
- Stay silent for the developer's own actions, code pushes, bot comments by
  default, and every pull request the developer did not author.
- Group all new activity for one pull request into one notification, with one
  sound.
- Persist observations so a restart never replays notified activity.
- Show which accounts, watch scope, and pull requests are watched, and how much
  recorded activity is unread.
- Retain a bounded activity history and let the developer mark it read.
- Provide a full-screen terminal UI over the same inbox for browsing and acknowledging activity.
- Show stacked pull requests together with their stack position, size, base, and grouped activity.
- Merge an approved, clean watched pull request from the terminal inbox with squash or rebase, including every open downstack member, and report the result.
- Update a behind watched pull request branch from the terminal inbox by rebasing it onto its base or merging the base into it, using a chosen acting account and a confirmed head, and report the result.
- Change the watch scope from the terminal inbox, hiding and restoring records and catching up silently on reselect.
- Set up the first account and watch scope interactively when no configuration exists.
- Navigate the watched pull requests and activity in the terminal inbox, with automatic refresh.
- Run on macOS and Linux with desktop notifications and configurable sound.
- Keep credentials out of configuration and persisted state.

The authoritative behaviour is in five use cases:
[`watch-pull-requests`](../../givn/specs/watch-pull-requests/usecase.md),
[`inspect-watch-status`](../../givn/specs/inspect-watch-status/usecase.md),
[`review-activity-inbox`](../../givn/specs/review-activity-inbox/usecase.md), and
[`review-pull-request-stacks`](../../givn/specs/review-pull-request-stacks/usecase.md), and
[`change-watch-scope`](../../givn/specs/change-watch-scope/usecase.md),
with their feature files under `givn/specs/`.

## Quality goals

| Priority | Quality attribute | Motivation |
|---|---|---|
| 1 | Accuracy | A notification must mean eligible activity on an authored pull request. False positives destroy trust faster than missed edge cases. |
| 3 | Inspectability | The developer can see the watched accounts, scope, and pull requests and can review retained activity without contacting GitHub. |
| 2 | No replay | A restart must not repeat activity the developer already saw. The core persists observations before returning the report; the CLI delivers afterwards. |
| 3 | Reliability | One failed account, malformed response, or corrupt state must not stop the other accounts or crash the watcher. |
| 4 | Timeliness | A change should be visible within one configured observation interval plus a small processing margin. |
| 5 | Security | Tokens come from a gh session, an environment variable, a helper command, or a permission-checked token file, and never appear in config, state, logs, or transcripts. |
| 6 | Portability | The same binary runs on Linux and macOS, with platform notification and sound adapters. |
| 7 | Reusability | Observation, classification, configuration, and state live in a UI-agnostic core library so the CLI and the TUI share one implementation. |

## Stakeholders

| Role | Expectation |
|---|---|
| Developer (operator) | Sees only relevant activity on their own pull requests, with a clear notification and sound, without checking multiple GitHub accounts manually. |
| Maintainer (same person) | A small, testable Rust codebase with an executable specification, no hosted infrastructure, and a clear path to extend or debug. |
| GitHub | Receives GraphQL queries and the confirmed merge or branch update requested from the inbox; no other write. |
| Desktop environment | Receives standard notifications and an audio-player invocation; no privileged integration. |
