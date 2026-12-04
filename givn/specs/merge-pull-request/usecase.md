# Use case: merge-pull-request

## Level

!

## Actors

- developer
- Supporting: GitHub performs the merge and enforces review, branch protection, merge queue, and stack rules.

## Goal

The developer merges a watched pull request from the terminal inbox with a
chosen strategy.

## Trigger

The developer confirms a merge on a watched pull request.

## Preconditions

- A valid configuration exists, and at least one configured account can write to the pull request's repository.
- The pull request is watched and visible in the inbox: the watch scope allows its repository, and the focus includes one of its involvement relations.
- The pull request is open.
- The review decision is approved and the merge state is clean.
- The repository allows squash or rebase.
- No pending action exists on the pull request.
- For a stacked pull request, GitHub reports stack membership.

## Main flow

1. The developer selects a watched pull request; passuff shows the review
   decision, the merge state, the head commit, the acting accounts that can
   write, and the allowed merge strategies.
2. The developer confirms the merge with the acting account, the strategy, and
   the confirmed head; the confirmation carries the account that watches the
   pull request, and passuff pins the confirmed head against that account's
   observation and records a pending action.
3. passuff sends the merge request to GitHub through the acting account; for a
   stacked pull request, the request includes every open downstack member.
4. GitHub merges the pull request or adds it to the merge queue; passuff records
   the result and reports it.
5. passuff refreshes the inbox; the next check cycle observes the merged state,
   records the state change read, and produces no notification for the merge it
   requested.

## Extensions

- 1a. The pull request is not open: passuff refuses the action, reports the state, and sends no request; protects the minimal guarantee.
- 1b. The review decision is not approved or the merge state is not clean: passuff shows the blocking condition and does not offer merge; protects R1.
- 1c. No configured account can write to the repository: passuff shows the action unavailable with the reason and keeps the browser fallback; protects R3.
- 1d. The repository allows neither squash nor rebase: passuff shows merge unavailable with the reason and keeps the browser fallback; protects R2.
- 2a. A pending action already exists on the pull request: passuff refuses the new request and shows the pending result; protects R6.
- 2b. The confirmed head no longer matches the observed head: passuff refuses before the GitHub request and asks the developer to refresh and confirm again; protects R5.
- 2c. The acting account loses write permission after the confirmation opens: passuff refuses with "no acting account", sends no request, and leaves no pending action; protects R3 and R11.
- 2d. The pull request closes, loses approval, or stops being clean after the confirmation opens: passuff refuses with the state, sends no request, and leaves no pending action; protects R1.
- 3a. GitHub refuses the merge because branch protection, a changed head, a disabled method, or missing permission blocks it: passuff records failed with the reason, clears the pending action, and refreshes; protects the minimal guarantee.
- 3b. GitHub accepts an asynchronous merge: passuff records pending, polls the result, and reports merged, enqueued, or failed; protects R8.
- 3c. The asynchronous result is still pending after five attempts one second apart, or a pending action is left by a previous run: passuff records the failed result "merge result unavailable", clears the pending action and the own-merge marker at startup, and reconciles from the next observation; protects R8, R12, and R13.
- 3d. A downstack member cannot merge: GitHub reports the group failure; passuff reports the failure and the affected members; protects R7.
- 3e. The write request or the result poll fails: passuff records failed with the reason, clears the pending action and the own-merge marker, and reports the failure; protects R8 and R9.
- 4a. The next observation reports the merge: passuff records the state change read and suppresses the notification; protects R9.
- 4b. The developer merges the pull request outside passuff: the existing state-change notification applies; protects R9.

## Rules

- R1: Merge is available only on a watched, visible, open pull request whose review decision is approved and whose merge state is clean. The action service rechecks the open state, the review decision, and the merge state from the watching account's observation before sending the request.
- R2: The offered strategies are squash and rebase, filtered by the repository's allowed methods; merge commit is not offered; if neither squash nor rebase is allowed, merge is unavailable.
- R3: The acting account is chosen from configured accounts that can write to the repository; the account that watches the pull request is preselected when it can write. The acting account may differ from the account that watches the pull request; the request uses the acting account's credential and the watched pull request's observation. The action service rechecks the acting account's write permission from the acting account's observations before sending the request.
- R4: The developer confirms the pull request, acting account, strategy, and confirmed head; the request carries the confirmed head.
- R5: A confirmed head that no longer matches the observed head is refused before the request; GitHub also refuses a head that changes before the merge runs.
- R6: A pending action blocks another action on the same pull request.
- R7: A stacked merge follows GitHub's stack rule and includes every open downstack member; the confirmation and result name the selected member and the downstack members.
- R8: The result is merged, enqueued, pending, refused, or failed, with a reason for a refusal or failure; pending is polled until a final result.
- R9: A merge requested through the inbox is recorded read on every account that watches the pull request and does not notify; a merge performed outside passuff remains a state change that notifies.
- R10: The action never approves, comments on, closes, reopens, or edits the pull request, and never bypasses branch protection.
- R11: A read-only acting account leaves the action unavailable with a reported reason; it does not fail silently.
- R12: A failure to resolve the acting account's credential, to send the write request, or to read a pending result is a failed result with the reason; it clears the pending action and the own-merge marker, and a later external merge notifies.
- R13: A pending asynchronous result is polled for at most five attempts one second apart; if it is still pending, the result is the failed result "merge result unavailable", the pending action and the own-merge marker clear, and a later external merge notifies. A pending action left by a previous run is reported the same way when the action service starts.
- R14: The confirmation carries the account that watches the pull request and the acting account. The action service checks the confirmed head, the pending action, and the allowed strategy against the watching account's observation, and checks write permission against the acting account's observations. A request whose watching account does not observe the pull request is refused as not watched.

## Examples

- `acme/api#42` is approved, clean, authored by the work account, and allows squash and rebase; the developer confirms squash as work at head `1a2b3c`, the result says merged, the inbox records a read merge, and no notification is sent.
- A personal pull request is watched by the personal account, which cannot write; the work account can write, so the confirmation offers the work account and the developer merges as work.
- A pull request is behind `main`; its merge state is behind, so merge is unavailable and the branch update action is offered.
- A stacked pull request at position 2 is merged; the confirmation names positions 1 and 2, GitHub merges both atomically, and the result names both.
- A required check fails after the approval; the merge action stays unavailable and the detail names the failing check.
- A push changes the head after the confirmation; the request fails, the inbox reports the changed head, and the developer refreshes and confirms again.
- A repository allows only merge commits; merge is unavailable with the reason, and the browser opens the pull request.
- A read-only acting account loses write access after the confirmation opens; the confirmation is refused with "no acting account" and no request is sent.
- A required approval is dismissed after the overlay opens; the confirmation is refused with "review decision changes requested" and no request is sent.
- A pending result outlives five one-second polls; the inbox records "merge result unavailable" and a later external merge notifies.
- A merge is left pending when passuff stops; on the next start the pending action and own-merge marker clear, the merge result is "merge result unavailable", and the pull request can be merged again.
- The personal and work accounts both watch `acme/api#42` with different observed heads; the developer merges the row the personal account sees as work, and the confirmed head comes from the personal observation.
- The personal and work accounts both watch `acme/api#42`; the developer merges it as work, and neither observation notifies on the next check.

## Minimal guarantee

No merge is requested without an approved and clean condition and a confirmed
head; a refused or failed request leaves the pull request unchanged, reports the
reason, and leaves no pending action or own-merge marker; no pending action
remains open after a final result.

## Success guarantee

GitHub has merged the pull request with the chosen strategy or added it to the
merge queue; the developer sees the result and every affected stack member; the
inbox refreshes.

## Personas

- multi-account-developer

## Capabilities

- pull-request-merge

## Interactions

| Capability | Consumer action | E2E scenario |
|---|---|---|
| pull-request-merge | merge an approved, clean watched pull request | Developer merges an approved pull request from the inbox |

## Includes

- none

## Extends

- none

## Out of scope

- Approving, commenting on, closing, reopening, or editing the pull request.
- Reviewing code diffs.
- Merge commit as a strategy, and a repository that allows neither squash nor
  rebase.
- Auto-merge scheduling, admin bypass, and branch protection changes.
- Local git operations.
- A command-line merge action; the terminal inbox is the channel.
- Merging a pull request outside the watch scope or focus.

## Diagram

```mermaid
flowchart LR
    select["Developer selects an approved, clean pull request"] --> confirm["Confirm account, strategy, head"]
    confirm --> gate{"Watched, open, no pending, head matches?"}
    gate -->|no| refused["Refused with reason"]
    gate -->|yes| request["Merge requested"]
    request --> github["GitHub"]
    github --> result["Merged, enqueued, pending, failed"]
    result --> inbox["Inbox refreshed; own merge read"]
```
