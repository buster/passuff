# Use case: update-pull-request-branch

## Level

!

## Actors

- developer
- Supporting: GitHub updates the pull request branch.

## Goal

The developer brings a watched pull request branch up to date with its base
from the terminal inbox.

## Trigger

The developer confirms a branch update on a watched pull request.

## Preconditions

- A valid configuration exists, and at least one configured account can write to the pull request's repository.
- The pull request is watched and visible in the inbox: the watch scope allows its repository, and the focus includes one of its involvement relations.
- The pull request is open.
- The merge state is behind: the branch is out of date with its base.
- No pending action exists on the pull request.

## Main flow

1. The developer selects a watched pull request; passuff shows the merge state,
   the head commit, the acting accounts that can write, and the two update
   methods: rebase the branch onto its base, or merge the base into the branch.
2. The developer confirms the update with the acting account, the method, and
   the confirmed head; passuff pins the confirmed head and records a pending
   action.
3. passuff requests the branch update from GitHub through the acting account.
4. GitHub updates the branch; passuff records the result and reports it.
5. passuff refreshes the inbox; the next check cycle observes the new head; a
   head change is not activity and produces no notification.

## Extensions

- 1a. The pull request is not open: passuff refuses the action, reports the state, and sends no request; protects the minimal guarantee.
- 1b. The merge state is not behind: passuff refuses the action and reports the current state; protects R1.
- 1c. No configured account can write to the repository: passuff shows the action unavailable with the reason and keeps the browser fallback; protects R3.
- 2a. A pending action already exists on the pull request: passuff refuses the new request and shows the pending result; protects R5.
- 2b. The confirmed head no longer matches the observed head: passuff refuses before the GitHub request and asks the developer to refresh and confirm again; protects R4.
- 2c. The acting account loses write permission after the confirmation opens: passuff refuses with "no acting account", sends no request, and leaves no pending action; protects R3.
- 2d. The pull request closes or the merge state stops being behind after the confirmation opens: passuff refuses with the state, sends no request, and leaves no pending action; protects R1.
- 3a. GitHub fails the update because a conflict, a changed head, or missing permission blocks it: passuff records failed with the reason, clears the pending action, and keeps the browser fallback; protects the minimal guarantee.
- 3b. A pending update is left by a previous run: passuff records the failed result "branch update result unavailable", clears the pending action at startup, and reconciles from the next observation; protects R5 and the minimal guarantee.
- 4a. The next observation reports a new head: passuff updates the head and the merge state without producing activity or a notification; protects R8.
- 4b. The update produces a conflict: GitHub reports the failure; the developer resolves it outside passuff; protects the minimal guarantee.

## Rules

- R1: Branch update is available only on a watched, visible, open pull request whose merge state is behind; the action service rechecks the open state and the merge state from the watching account's observation before sending the request.
- R2: The update methods are rebase the branch onto its base and merge the base into the branch; the developer chooses.
- R3: The acting account is chosen from configured accounts that can write to the repository; the account that watches the pull request is preselected when it can write; the action service rechecks the acting account's write permission from the acting account's observations before sending the request.
- R4: The developer confirms the pull request, acting account, method, and confirmed head; the request carries the confirmed head.
- R5: A pending action blocks another action on the same pull request, regardless of which account watches the observation or which action created the pending action.
- R6: The result is updated or failed, with a reason for a failure.
- R7: The pull request stays open; the branch update does not merge, approve, comment on, close, reopen, or edit it.
- R8: A branch update head change is not activity and produces no notification.
- R9: The action never resolves conflicts, rewrites local history, or pushes from a local checkout.
- R10: A confirmed head that no longer matches the observed head is refused before the request; GitHub also refuses a head that changes before the update runs.
- R11: A pending action left by a previous run is reported failed when the action service starts; it does not block a new action.

## Examples

- `acme/api#42` is behind `main`; the developer confirms a rebase as work at head `1a2b3c`; the branch is replayed onto `main`; the inbox shows the new head and sends no notification.
- A pull request is not behind its base; the branch update action is unavailable and the detail names the current merge state.
- A personal pull request is watched by the personal account, which cannot write; the work account can. The confirmation offers the work account.
- A conflict blocks the update; GitHub fails it; the inbox reports the failure and the pull request stays unchanged.
- A push changes the head after the confirmation; the request fails; the developer refreshes and confirms again.
- passuff stops after recording a branch update as pending; on the next start the pending action clears, the result is "branch update result unavailable", and the developer can update the branch again.

## Minimal guarantee

No branch update is requested without a behind merge state and a confirmed
head; a failed request leaves the branch and pull request unchanged and reports
the reason; no pending action remains open after a final result.

## Success guarantee

The branch includes its base by the chosen method, the pull request stays open,
the inbox shows the new head, and no notification is produced.

## Personas

- multi-account-developer

## Capabilities

- pull-request-branch-update

## Interactions

| Capability | Consumer action | E2E scenario |
|---|---|---|
| pull-request-branch-update | update a behind watched pull request branch | Developer updates a behind pull request branch from the inbox |

## Includes

- none

## Extends

- none

## Out of scope

- Merging, approving, commenting on, closing, reopening, or editing the pull
  request.
- Local rebase, local checkout, conflict resolution, or push.
- Auto-merge scheduling and branch protection changes.
- A command-line branch update; the terminal inbox is the channel.
- A pull request outside the watch scope or focus.

## Diagram

```mermaid
flowchart LR
    select["Developer selects a behind pull request"] --> confirm["Confirm account, method, head"]
    confirm --> gate{"Watched, open, behind, no pending, head matches?"}
    gate -->|no| refused["Refused with reason"]
    gate -->|yes| request["Branch update requested"]
    request --> github["GitHub"]
    github --> result["Updated or failed"]
    result --> inbox["Inbox refreshed; head change is not activity"]
```
