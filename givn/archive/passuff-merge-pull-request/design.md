# Design: passuff-merge-pull-request

## Architecture Impact

The change adds a write path to a read-only product without letting the write
path leak into observation, classification, or delivery.

### Component interfaces and Components

| Component interface | Consumer use case | Consumers | Implementing Component today | Split trigger |
|---|---|---|---|---|
| `PullRequestActions` | `merge-pull-request` | terminal inbox (`tui_main`); watcher check cycle | `ActionService` (new) | a second action family (branch update) reuses the interface; it does not split |
| `GitHubWriteGateway` | `merge-pull-request` | `ActionService` | `GitHubApiAdapter` (extended) | a second provider or write channel |
| `InboxService` | `review-activity-inbox`, `merge-pull-request` | terminal inbox | `Inbox` (existing) | unchanged |

`ActionService` is the component that owns the merge request lifecycle: the
approval and strategy gates, the acting account, the confirmed head, the
pending action, the result record, and the own-merge marker. The
`PullRequestActions` interface is declared in
`crates/passuff-core/src/action_api.rs`; the implementation lives in
`crates/passuff-core/src/action.rs`. The interface file is retained; the
implementation file is the Ise rebuild boundary.

```mermaid
flowchart LR
    developer["Developer"] --> tui["Terminal inbox<br/>TuiApp + tui_main"]
    tui -->|InboxService| inbox["Inbox read model"]
    tui -->|PullRequestActions| action["ActionService<br/>action.rs"]
    action -->|GitHubWriteGateway| github["GitHubApiAdapter<br/>github.rs"]
    github -->|write| remote["GitHub"]
    watcher["Watcher check cycle"] -->|observe| remote
    watcher -->|state| state["Watcher state<br/>version 3"]
    action -->|pending action, result, own merge| state
    inbox -->|view| state
```

## Data Model

New domain values in `crates/passuff-core/src/domain.rs`:

- `MergeStrategy` (`Squash`, `Rebase`).
- `ReviewDecision` (`Approved`, `ChangesRequested`, `ReviewRequired`).
- `MergeState` (`Clean`, `Blocked`, `Behind`, `Dirty`, `Draft`, `Unstable`,
  `Unknown`, `HasHooks`).
- `AllowedMergeMethods` (`squash: bool`, `rebase: bool`; merge commit is
  ignored).
- `PendingAction` (`Merge { strategy: MergeStrategy, confirmed_head: String }`).
- `MergeResult` (`Merged`, `Enqueued`, `Pending { uuid: String }`,
  `Failed { reason: String }`, `Refused { reason: String }`).

`AuthoredPullRequest` gains `review_decision`, `merge_state`,
`viewer_permission`, and `allowed_merge_methods`. `CurrentObservation` and
`WatchedPullRequest` gain `review_decision`, `merge_state`,
`allowed_merge_methods`, `viewer_permission`, `pending_action`, `merge_result`,
and `own_merge`.
All new persisted fields use `#[serde(default)]`.

`WatcherState.version` moves from 2 to 3. A version-1 or version-2 state loads
with empty new fields and is rewritten as version 3. A corrupt or unknown
version keeps the existing quarantine behavior.

`PullRequestView` gains `account: String` (the watching account),
`head_oid`, `review_decision`, `merge_state`, `allowed_strategies`,
`acting_accounts: Vec<String>`, `default_acting_account: Option<String>`,
`pending_action`, and `merge_result`. The `InboxView` builder collects
`acting_accounts` from every account whose observation recorded
`viewerPermission` of `WRITE`, `MAINTAIN`, or `ADMIN` for the pull request's
repository. The watching account is the default when it is a writer.

## Decisions

### Decides D1 (Ise rebuild): rebuild the new pull request action component in a fresh context

- Rebuild scope: component
- Rebuild access: working-tree
- Rebuild outcome: adopt
- Rebuild execution: fresh context
- Affected consumers: the terminal inbox (`tui_main::apply_action`) and the
  watcher check cycle.
- Persisted state: the pending action, merge result, review decision, merge
  state, and own-merge marker on the Watched Pull Request; state version 3.
- Rebuild boundary: `crates/passuff-core/src/action.rs`, the implementation
  behind the `PullRequestActions` interface declared in `action_api.rs`. The
  interface, the consumers, the gateway, and the observation code stay.

The user explicitly requested a fresh subagent. The fresh context receives the
change id, the Specification paths, the test commands, and the reference to
`givn instructions ise`; it receives no deleted code, no previous
implementation notes, and no producing conversation.

### Decides D2 (seed Q6): write path uses the supported channel per pull request

Standalone merges use the GraphQL `mergePullRequest` mutation; a stacked merge
uses the asynchronous REST merge endpoint because GitHub documents that the
GraphQL mutation does not support stacks. The action service chooses the
channel from the recorded stack membership and the same result model covers
both. A repository that cannot answer the REST route returns a failed result
with a reason.

### Decides D3 (seed Q1, Q3, Q5): the gate and the acting account are observed facts

The observation stores GitHub's `reviewDecision`, `mergeStateStatus`,
`viewerPermission`, and repository merge settings. The action service validates
the approved-and-clean condition, the confirmed head, the allowed strategy, the
pending action, and the write permission from the persisted observation before
sending a request. The acting account may differ from the account that watches
the pull request: the service finds the owner of the watched pull request (the
acting account first, otherwise any account whose observation holds it) and
checks the acting account's write permission across that account's observations
for the repository. The service rechecks that permission at confirmation time;
if it was revoked after the overlay opened, the request is refused. A missing
observation field is a refusal, never a silent pass.

### Decides D4 (seed Q7): the own-merge marker suppresses one notification

The action service sets `own_merge = true` on the Watched Pull Request when it
requests a merge and records the result. The classifier treats a state change
to merged with `own_merge = true` as silent: it records the activity read and
produces no notification. A merge performed outside passuff leaves the marker
false and still notifies. The marker clears when the state change is recorded,
and a failed result, including a credential, write, or poll error, clears it. A
reopen clears it with the existing reopen rule.

### Decides D5 (seed Q4, Q5): the terminal confirmation is one overlay

The watched pane gains `m`. Opening the merge action reads the selected
`PullRequestView`; an unavailable action writes a reason to the status line. A
available action opens an overlay naming the pull request, acting account,
strategy, confirmed head, and any downstack members. `y` confirms; `n`, `esc`,
or `q` cancels. `s` cycles the available strategies; the first allowed strategy
is the default. The request carries the confirmed head. The result replaces the
overlay with a status line and refreshes the inbox.

### Decides D6 (seed Q5): the result set is finite

The status line renders `merged`, `enqueued`, `pending`, `failed: <reason>`,
`merge refused: <reason>`, or `merge unavailable: <reason>`. A credential,
write, or poll error is a `failed` result with the reason. A pending
asynchronous merge is polled for five attempts of one second. A result that is
still pending after the window becomes a failed result "merge result
unavailable"; the pending action and own-merge marker clear, and the next
observation reconciles it.

## GitHub Observation

`NODES_QUERY` adds:

- `reviewDecision`
- `mergeable`
- `mergeStateStatus`
- `viewerPermission` on the repository (through `repository { viewerPermission }`)
- `mergeCommitAllowed`, `squashMergeAllowed`, `rebaseMergeAllowed` on the
  repository

`GqlPr` and `GqlRepo` map the values. The permission value is stored per
account observation. The merge settings are stored per pull request; a
repository with no settings returns `allowed_merge_methods` with both false,
and the action is unavailable.

## Action Service

`PullRequestActions`:

```text
merge(account: &str, key: &PullRequestKey, strategy: MergeStrategy, confirmed_head: &str)
    -> Result<MergeResult, ActionError>
```

The implementation:

1. Load the state and find the owner of the watched pull request (the acting
   account first, otherwise any account whose observation holds it). Check the
   acting account's write permission across its observations for the repository.
2. Refuse when the pull request is not open, the review decision is not
   approved, the merge state is not clean, the strategy is not allowed, a
   pending action exists, the confirmed head differs from the observed head, or
   the acting account cannot write.
3. Resolve the acting account's credential. A credential error records a
   `failed` result on the owner and returns it.
4. Save `pending_action = Merge { strategy, confirmed_head }` and
   `own_merge = true`.
5. Call `GitHubWriteGateway::merge`; a gateway or poll error becomes a `failed`
   result with the reason.
6. Record the result on the owner; clear `pending_action` on merged, enqueued,
   or failed; a failed result also clears `own_merge`. Poll at most five times,
   one second apart; a still-pending result becomes a failed result with
   "merge result unavailable". Return the result.

`GitHubWriteGateway`:

```text
merge(token, graphql_url, key, strategy, expected_head, stack)
    -> Result<MergeResult, GitHubError>
```

Standalone: GraphQL `mergePullRequest` with `pullRequestId`, `mergeMethod`
(`SQUASH` or `REBASE`), and `expectedHeadOid`; the gateway receives the pull
request node id because the GraphQL mutation requires it. GraphQL errors map
to `Failed`.

Stacked: `PUT {rest_base}/repos/{repository}/pulls/{number}/merge-async` with
`{ "sha": expected_head, "merge_method": "squash"|"rebase",
"merge_action": "direct_merge" }`. `200` merged or enqueued, `202` pending with
a UUID, `409` pending duplicate, `400`/`403`/`422` failed. The action service
polls `GET .../merge-async/{uuid}` while pending.

The REST base is the GraphQL URL with a trailing `/graphql` removed. The
existing fake GitHub servers use a loopback root, so the same rule reaches the
test twin.

## Terminal UI

- `TuiAction` gains `Merge(MergeRequest)`.
- `TuiApp` gains `merge_confirm: Option<MergeConfirm>`.
- `m` on the watched pane checks `merge_unavailable(view)`; an available action
  opens the overlay. The overlay renders:
  `Merge acme/api#42`, `acting account: <label>`, `strategy: squash`,
  `head 1a2b3c`, and one line per stack member below the selected member.
- `y` returns `TuiAction::Merge`; `n`, `esc`, and `q` close the overlay.
- `s` cycles the allowed strategies and updates the overlay.
- `tui_main::apply_action` calls `ActionService::merge`, reloads the inbox, and
  writes the result to the status line. A failure writes the reason; the
  overlay closes only on a request that reached the service.
- The `--keys` parser in `tui_main.rs` adds `m`, `y`, `n`, and `s`.

The result status text is:
- `merged acme/api#42`
- `enqueued acme/api#42`
- `pending acme/api#42`
- `failed acme/api#42: <reason>`
- `merge refused: <reason>`
- `merge unavailable: <reason>`

The confirmation is a terminal overlay; the visual contract follows
`crates/passuff-cli/src/theme.rs`.

## Test Runner and Step Definitions

| Item | Value |
|---|---|
| Component runner | `./scripts/verify.sh` |
| E2E runner | `./scripts/verify.sh --e2e` |
| Single scenario | `GIVN_SCENARIO="<title>" cargo test -p passuff --features test-support --test features_runner` |
| Feature path | `GIVN_FEATURES` points at `givn/changes` while the change exists |
| Strict mode | `features_runner.rs` uses `.fail_on_skipped()`; an undefined or pending step fails the run |
| Delta step file | `crates/passuff-cli/tests/steps/merge_pull_request.rs` |
| Permanent merge target | `crates/passuff-cli/tests/steps/merge_pull_request.rs` |
| Reused steps | `activity_inbox_tui.rs` (`the TUI shows/reports`), `inbox_navigation.rs` (`the developer opens the inbox TUI with keys`) |

The new step file is registered in `crates/passuff-cli/tests/features_runner.rs`.
The `@e2e` scenario uses the existing `the developer opens the inbox TUI with
keys` step; the new given steps write both the in-process fake and the e2e fake
server. New step bodies start as `unimplemented!()` to produce RED; the
implementation replaces each with the assertion.

## External Boundary Cases

The merge boundary must cover:

- wrong account or missing write permission (`403`/`404`);
- a credential failure, a write-gateway timeout or transport failure, and a
  result-poll failure: each becomes a `failed` result, clears the pending
  action and the own-merge marker, and preserves a later external notification;
- the acting account's write permission is revoked after the overlay opens: the
  service refuses with "no acting account" and sends no request;
- the asynchronous result is still pending after five one-second polls: the
  result is `failed` with "merge result unavailable" and both records clear;
- a head that changes between confirmation and request (`409`/`422`);
- branch protection or required checks (`405`/`422`);
- a disabled merge method;
- a malformed response and a timeout;
- an asynchronous pending result, a duplicate pending request, and a failed
  asynchronous result;
- a stack member failure;
- a corrupt or version-2 state file.

The fake gateway and the e2e fake server answer each of these; the component
scenarios drive the local refusal and the result mapping.

## E2E Smoke Test Infrastructure

- E2E command: `./scripts/verify.sh --e2e`; the runner selects `@e2e`.
- E2E package: `crates/passuff-cli/tests/**` (declared in `givn/ise.yaml`).
- Local infrastructure: the loopback fake GitHub server in
  `crates/passuff-cli/tests/support/e2e.rs` and the real `passuff-tui` binary
  through `--snapshot --keys "tab,m,y"`.
- Framework: cucumber-rs with the existing custom runner; the TUI process is
  the real interface.
- Strict mode: `.fail_on_skipped()` and non-empty step bodies; an undefined
  step fails the run.
- Evidence: the e2e harness writes the snapshot transcript under
  `givn/changes/passuff-merge-pull-request/evidence/visual/developer-merges-an-approved-pull-request-from-the-inbox/transcript.txt`.

## Visual Design Contract

- Interface: terminal
- Viewports: terminal cells at 100x30 for the snapshot and the live terminal
  size; the existing `TestBackend` dimensions are the test viewport.
- Design system: `crates/passuff-cli/src/theme.rs`
- Design tokens: dim borders; cyan labels and key hints; bold key hints; gold
  selected rows and attention text; green focus borders and headings; muted
  metadata values; bright-gray body text.
- Component primitives: the confirmation overlay (default, unavailable,
  confirmed), the status line (merged, enqueued, pending, failed, refused,
  unavailable), and the existing inbox table.
- Accessibility: keyboard only; `m` opens, `s` cycles, `y` confirms, `n`/`esc`
  cancels; the overlay labels every value in text.
- Screens covered: the merge confirmation overlay and the inbox status line.
- Rendered reference: the e2e transcript above.
- Capture mechanism: the e2e snapshot transcript; no screenshots for a terminal
  interface.
- Motion: none.

## Use-Case Traceability

| Use-case rule | Technical decision | E2E evidence |
|---|---|---|
| R1 approved and clean | observation fields + action gate | "Developer merges an approved pull request from the inbox" |
| R2 squash and rebase filtered | allowed merge methods + `s` cycle | strategy outline (component) |
| R3 acting account from writers | `viewerPermission` + `acting_accounts`; the acting account may differ from the watching account; the service rechecks at confirmation | read-only account scenarios; "A writer account merges a pull request watched by another account"; "A read-only acting account cannot merge after the overlay opens" |
| R4 confirmed head | `MergeConfirm` + request head | e2e scenario |
| R5 changed head refused | action gate before the request | "A changed head refuses the merge before the request" |
| R6 pending action | state `pending_action` | "A pending action blocks another merge"; "A pending action that appears after the overlay opens refuses the merge" |
| R7 stacked merge | stack members + REST merge-async | "A stacked merge names the downstack members" |
| R8 five-state result | `MergeResult` + status line | result outline; e2e scenario; "A failed merge clears the pending action and a later external merge notifies" |
| R9 own merge read, outside merge notifies | `own_merge` marker + classifier | "A merge requested through the inbox is recorded read and does not notify"; "A merge performed outside passuff still notifies" |
| R10 no other mutation | only the merge method on the interface | design boundary |
| R11 read-only account unavailable | permission gate + reason | "A read-only account with no writer leaves merge unavailable" |
| R12 credential, write, or poll failure | errors become `failed`; pending and own-merge marker cleared | "A write failure is reported as failed and does not suppress a later notification" |
| R13 poll bound | five attempts, one second apart; exhaustion becomes `failed` | "A pending merge that outlives the poll window is reported unavailable" |

## Interaction Coverage Matrix

The owning use case's `## Interactions` table has one normalized entry.

| Capability | Consumer action | Design decision | E2E evidence |
|---|---|---|---|
| `pull-request-merge` | merge an approved, clean watched pull request | `PullRequestActions::merge` behind the TUI confirmation overlay; the result updates the status line and the inbox | "Developer merges an approved pull request from the inbox" |

## Persona Review

- `multi-account-developer`: relevant to the visible terminal action and the
  multi-account acting-account choice. Evidence: the e2e merge scenario, the
  read-only-account scenarios, and the writer-preselection rule. The 2026-12-04
  running record records the deliberate-confirmation and visible-result
  interests. No new persona is introduced.

## Structural Model

`docs/domain-model.md` gains the Pull Request Action responsibility: the
developer confirms a merge on a Watched Pull Request, the acting account
performs it, and GitHub reports the result. The Watched Pull Request aggregate
keeps the pending action, merge result, review decision, merge state, and
own-merge marker. Pending action and Merge result are records, not new
aggregates. The read-only exclusion is narrowed to "mutations other than the
confirmed merge". The full update is part of this change.

## Implementation Risk

The most likely failure is the e2e fake GitHub route and the TUI action wiring
diverging from the component fake. Mitigation: implement the in-process fake
first, then the e2e route, and run the component and e2e levels separately
before the Ise rebuild.

## Coverage Process Boundaries

| Process | Started by | Instrumented artifact | Profile output | Merge step | Non-zero production probe |
|---|---|---|---|---|---|
| Gherkin test runner | `cargo test -p passuff --features test-support --test features_runner` | `passuff` library and binaries | `LLVM_PROFILE_FILE` per run | `./merge-coverages.sh` | a merge action path in `action.rs` |
| TUI subprocess | the `@e2e` scenarios | `passuff-tui` | the e2e profile | `./merge-coverages.sh` | a merge action path in `tui_main.rs` |

The existing `measure-coverage.sh` and `merge-coverages.sh` scripts remain the
entry points.

## Tasks and Rebuild Order

1. Commit the change proposal, use case, delta feature, and design.
2. Implement the observation fields, state version 3, inbox view, and TUI
   surface; add the fake gateway and the e2e server routes.
3. Implement a first version of `action_api.rs` and `action.rs` so the
   component exists in the base revision.
4. Commit the base revision.
5. `givn ise clean crates/passuff-core/src/action.rs`.
6. Run the fresh subagent with the change id, Specification paths, test
   commands, and `givn instructions ise`.
7. Run `./scripts/verify.sh` and `./scripts/verify.sh --e2e`.
8. Run `givn ise check --since <base-revision>`.
9. Adopt, run `givn check tasks`, `givn check review`, and archive.
