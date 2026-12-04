# Design: passuff-update-pull-request-branch

## Architecture Impact

The change adds a second write action to the existing pull request action
component. The merge change already added the observation fields, the acting
account selection, the confirmation overlay pattern, the pending action slot,
and the result status line. The branch update reuses those boundaries and adds
one method, one result, one pending action variant, and one overlay.

Affected modules:

- `crates/passuff-core/src/domain.rs`: `BranchUpdateMethod`,
  `BranchUpdateResult`, the `UpdateBranch` pending action, and the persisted
  `branch_update_result` field.
- `crates/passuff-core/src/action_api.rs`: `BranchUpdateRequest` and the
  `update_branch` method on `PullRequestActions`.
- `crates/passuff-core/src/action.rs`: the update gate, request, result, and
  restart reconciliation.
- `crates/passuff-core/src/github.rs`: the GraphQL `updatePullRequestBranch`
  mutation behind `GitHubWriteGateway::update_branch`.
- `crates/passuff-core/src/classifier.rs`: preserve `branch_update_result` on
  the next observation.
- `crates/passuff-core/src/inbox.rs`: expose `branch_update_result` on the
  watched pull request view.
- `crates/passuff-cli/src/tui.rs`: the update overlay, the `u` key, the method
  cycle, and the result status text.
- `crates/passuff-cli/src/tui_main.rs`: the `update_branch` dispatch and the
  `--keys` parser.
- `crates/passuff-cli/tests/steps/branch_update.rs`: the new step definitions.
- `crates/passuff-cli/tests/support/mod.rs`: the fake write gateway record and
  the branch update fixture.
- `crates/passuff-cli/tests/features_runner.rs`: register the new step module.
- `docs/glossary.md`, `docs/domain-model.md`, `docs/reference.md`, `README.md`,
  and the affected `docs/arc42/*` chapters and ADR-0008.

No new dependency. The Rust toolchain is the one pinned by
`rust-toolchain.toml` (1.97.1, verified in the repository), and the existing
cucumber-rs runner is reused.

### Component interfaces and Components

| Component interface | Consumer use case | Consumers | Implementing Component today | Split trigger |
|---|---|---|---|---|
| `PullRequestActions` | update a pull request branch | `tui_main::apply_action`, the test support | `ActionService` in `crates/passuff-core/src/action.rs` | branch update policy diverges from merge enough to need separate services |
| `GitHubWriteGateway` | update a pull request branch | `ActionService` | `GitHubApiAdapter` in `crates/passuff-core/src/github.rs` | a second write channel is added for the same action |

## Data Model

- `BranchUpdateMethod` (`Rebase`, `MergeBase`), serialized for the pending
  action; labels are `rebase` and `merge base into branch`.
- `BranchUpdateResult` (`Updated`, `Failed { reason }`, `Refused { reason }`).
  Only `Updated` and `Failed` are persisted; `Refused` is the pre-request gate
  outcome returned to the interface.
- `PendingAction` gains `UpdateBranch { method: BranchUpdateMethod,
  confirmed_head: String }`. The existing `Merge` variant stays.
- `CurrentObservation` and `WatchedPullRequest` gain
  `branch_update_result: Option<BranchUpdateResult>`, both with
  `#[serde(default)]`. The classifier copies the previous current value to the
  next observation so an action result survives a refresh.
- `PullRequestView` gains `branch_update_result: Option<BranchUpdateResult>`.
- State version stays 3. Every new field is optional with a default, and the
  new pending variant appears only in states written after this change; a
  version-3 state written by the merge change still loads. No migration
  scenario is added, and the retained inbox rule that versions 1 and 2 migrate
  to 3 is unchanged.

## Decisions

### Decides D1 (Ise rebuild): rebuild the pull request action component in a fresh context

- Rebuild scope: component
- Rebuild access: working-tree
- Rebuild outcome: adopt
- Rebuild execution: fresh context
- Affected consumers: the terminal inbox (`tui_main::apply_action`) and the
  test support.
- Persisted state: the pending action, branch update result, merge result,
  review decision, merge state, and own-merge marker on the Watched Pull
  Request; state version 3.
- Rebuild boundary: `crates/passuff-core/src/action.rs`, the implementation
  behind the `PullRequestActions` interface declared in `action_api.rs`. The
  interface, the consumers, the gateway, and the observation code stay.
- The rebuild starts from the post-implementation base revision after the
  branch update works in the base. The fresh agent receives the change id, the
  Specification paths, the test commands, and `givn instructions ise`; it
  receives no deleted code, design notes, or producing conversation.

### Decides D2 (seed Q2): the two methods map to GitHub's update methods

GitHub's `updatePullRequestBranch` mutation accepts `REBASE` and `MERGE`.
`Rebase` maps to `REBASE`; `MergeBase` maps to `MERGE`. The mutation carries
`pullRequestId` (the watched observation's node id) and `expectedHeadOid` (the
confirmed head). No asynchronous poll, REST route, or stack handling is
involved; a branch update is one synchronous GraphQL mutation. A success is
`Updated`; a GraphQL error is `Failed` with the reason.

### Decides D3 (seed Q3): the acting account is a writer, the watching account supplies the observation

The confirmation lists configured accounts that can write to the repository;
the watching account is preselected when it can write. The request carries both
accounts. The gate reads the open state, merge state, head, and pending action
from the watching account's observation, and the write permission from the
acting account's observations. The service rechecks both at confirmation.

### Decides D4 (seed Q5): one terminal overlay confirms the method and the head

The `u` key on the watched pane opens an overlay showing
`Update acme/api#42`, `acting account: <label>`, `method: <label>`, and
`head <sha>`. `s` cycles the two methods; `y` confirms; `n`, `esc`, and `q`
cancel. The confirmed head is pinned in the request. The merge overlay and the
update overlay are mutually exclusive.

### Decides D5 (seed Q5, R5, R11): the pending action is shared and restart-safe

The pending action is stored in the existing per-pull-request slot on every
account that watches the pull request. A merge pending blocks an update and an
update pending blocks a merge. A pending action left by a previous run is
settled at startup: a pending `UpdateBranch` becomes `Failed` with
"branch update result unavailable" and clears; a pending `Merge` keeps
"merge result unavailable". The branch update does not touch the own-merge
marker.

### Decides D6 (seed Q5): the result is finite and reported in the status line

The status line renders:

- `updated acme/api#42`
- `failed acme/api#42: <reason>`
- `update refused: <reason>`
- `update unavailable: <reason>`

`Updated` and `Failed` are persisted as the branch update result; `Refused`
and `Unavailable` are transient. The failure reason is the GitHub or transport
reason; the refusal reasons are `pull request closed`, `merge state <state>`,
`a merge is pending`, `head changed`, and `no acting account`.

### Decides D7: the branch update head change stays silent

The classifier's existing commit and push rule already produces no activity and
no notification for a head change. The branch update adds no classifier event
and no own-merge marker. The new scenario runs the next check and asserts no
notification and the new observed head.

## GitHub Observation

No observation fields change. The merge state, head commit, node id, merge
settings, and `viewerPermission` are already observed. The branch update uses
the same observation and the same node id as the watch path; a pull request
outside the watch scope or focus is refused as not watched.

## Action Service

`PullRequestActions`:

```text
update_branch(request: &BranchUpdateRequest) -> Result<BranchUpdateResult, ActionError>
```

`BranchUpdateRequest` carries `watching_account`, `acting_account`, `key`,
`method`, and `confirmed_head`.

The implementation:

1. Load the state and find the watched pull request in the watching account's
   observation. Refuse as not watched when the account, watch scope, focus, or
   observation is missing.
2. Refuse with `pull request <state>` when the pull request is not open, with
   `merge state <state>` when the merge state is not behind, with
   `a merge is pending` when any pending action exists, with `head changed`
   when the confirmed head differs from the observed head, and with
   `no acting account` when the acting account has no repository observation
   with write permission.
3. Resolve the acting account's credential. A credential error records
   `Failed` with the reason on every account that watches the key and returns
   it.
4. Record `PendingAction::UpdateBranch { method, confirmed_head }` on every
   account that watches the key and save.
5. Call `GitHubWriteGateway::update_branch(token, graphql_url, key, node_id,
   method, expected_head)`. A gateway error becomes `Failed` with the reason.
6. Record the final result on every account that watches the key: clear the
   pending action, set `branch_update_result`, and leave the own-merge marker
   unchanged. Save and return.
7. `reconcile_pending` settles a stale `UpdateBranch` with `Failed
   "branch update result unavailable"` and clears the pending action; a stale
   `Merge` keeps the merge result path.

`GitHubWriteGateway`:

```text
update_branch(token, graphql_url, key, node_id, method, expected_head)
    -> Result<BranchUpdateResult, GitHubError>
```

The adapter sends the GraphQL mutation with `pullRequestId`, `expectedHeadOid`,
and `updateMethod` (`REBASE` or `MERGE`). Success maps to `Updated`; a GraphQL
or transport error maps to `Failed` with the reason. The mutation has no
asynchronous result and no stack scope.

## Terminal UI

- `TuiAction` gains `UpdateBranch(BranchUpdateRequest)`.
- `TuiApp` gains `update_confirm: Option<UpdateConfirm>`.
- `UpdateConfirm` carries the watching account, acting account, key, confirmed
  head, methods, and selected index.
- `u` on the watched pane checks `update_unavailable(view)`. An available
  action opens the overlay; an unavailable one writes
  `update unavailable: <reason>` to the status line.
- The overlay renders `Update acme/api#42`, `acting account: <label>`,
  `method: <label>`, and `head <sha>`.
- `s` cycles the methods; `y` returns `TuiAction::UpdateBranch`; `n`, `esc`,
  and `q` close the overlay.
- `tui_main::apply_action` calls `ActionService::update_branch`, reloads the
  inbox, and writes the result to the status line. The `--keys` parser adds
  `u`.
- The status text follows D6.

## Test Runner and Step Definitions

| Item | Value |
|---|---|
| Component runner | `./scripts/verify.sh` |
| E2E runner | `./scripts/verify.sh --e2e` |
| Single scenario | `GIVN_FEATURES=$PWD/givn/changes GIVN_SCENARIO="<title>" PASSUFF_TEST_LEVEL=non_e2e cargo test -p passuff --features test-support --test features_runner` |
| Feature path | `GIVN_FEATURES` points at `givn/changes` while the change exists |
| Strict mode | `features_runner.rs` uses `.fail_on_skipped()`; an undefined or pending step fails the run |
| Step definition file | `crates/passuff-cli/tests/steps/branch_update.rs` |
| Permanent merge target | `crates/passuff-cli/tests/steps/branch_update.rs` |
| Reused steps | `activity_inbox_tui.rs` (`the TUI shows/reports`), `inbox_navigation.rs` (`the developer opens the inbox TUI with keys`), `merge_pull_request.rs` (account, head, merge state, pending action, restart) |
| E2E step file | `crates/passuff-cli/tests/steps/pr_activity_notification_e2e.rs` and the shared TUI steps |

The new step module is registered in `features_runner.rs`. The `@e2e` scenario
uses the existing real binary with `--snapshot --keys "tab,u,y"`. New fixtures
add a branch update result and a branch update pending action to the fake write
gateway. The branch update scenario assertions use the real TUI transcript and
the persisted state.

## External Boundary Cases

The branch update boundary must cover:

- a wrong account or missing write permission (`403`/`404`);
- a credential failure, a transport failure, a malformed response, and a
  timeout: each becomes `Failed`, clears the pending action, and leaves the
  branch unchanged;
- a head that changes between confirmation and request (`409`/`422`);
- a conflict or a branch protection refusal (`405`/`422`, `409`);
- the acting account's write permission revoked after the overlay opens: the
  service refuses with `no acting account` and sends no request;
- the pull request closes or the merge state stops being behind after the
  overlay opens: the service refuses with the current state;
- a pending action left by a previous run: startup reconciliation records
  `Failed "branch update result unavailable"` and clears it;
- a state file written before the branch update fields existed: it loads with
  empty new fields and version 3.

The fake gateway and the e2e fake server answer each case; the component
scenarios drive the local refusals and the result mapping.

## E2E Smoke Test Infrastructure

- E2E command: `./scripts/verify.sh --e2e`; the runner selects `@e2e`.
- E2E package: `crates/passuff-cli/tests/**` (declared in `givn/ise.yaml`).
- Local infrastructure: the loopback fake GitHub server in
  `crates/passuff-cli/tests/support/e2e.rs` and the real `passuff-tui` binary
  through `--snapshot --keys "tab,u,y"`.
- Framework: cucumber-rs with the existing custom runner; the TUI process is
  the real interface.
- Strict mode: `.fail_on_skipped()` and non-empty step bodies; an undefined
  step fails the run.
- Evidence: the e2e harness writes the snapshot transcript under
  `givn/changes/passuff-update-pull-request-branch/evidence/visual/developer-updates-a-behind-pull-request-branch-from-the-inbox/transcript.txt`.

## Visual Design Contract

- Interface: terminal
- Viewports: terminal cells at 100x30 for the snapshot and the live terminal
  size; the existing `TestBackend` dimensions are the test viewport.
- Design system: `crates/passuff-cli/src/theme.rs`
- Design tokens: dim borders; cyan labels and key hints; bold key hints; gold
  selected rows and attention text; green focus borders and headings; muted
  metadata values; bright-gray body text.
- Component primitives: the update confirmation overlay (default, unavailable,
  confirmed), the status line (updated, failed, refused, unavailable), and the
  existing inbox table.
- Accessibility: keyboard only; `u` opens, `s` cycles, `y` confirms, `n`/`esc`
  cancels; the overlay labels every value in text.
- Screens covered: the branch update confirmation overlay and the inbox status
  line.
- Rendered reference: the e2e transcript above.
- Capture mechanism: the e2e snapshot transcript; no screenshots for a
  terminal interface.
- Motion: none.

## Use-Case Traceability

| Use-case rule | Technical decision | E2E evidence |
|---|---|---|
| R1 open and behind | watching observation + update gate | "A pull request that is not behind does not offer the update"; "A merge state that changes after the overlay opens refuses the update"; "A pull request that closes after the overlay opens refuses the update"; e2e scenario |
| R2 two methods | `BranchUpdateMethod` + `s` cycle | "A behind pull request offers the two update methods"; "The chosen update method is sent" |
| R3 acting account from writers | `acting_accounts` + service recheck | "A read-only watching account leaves the update to another writer"; "A read-only account with no writer leaves the update unavailable"; "A read-only acting account cannot update after the overlay opens" |
| R4 confirmed head | `BranchUpdateRequest.confirmed_head` | e2e scenario; "The chosen update method is sent" |
| R5 pending action | `PendingAction::UpdateBranch` + shared slot | "A pending action blocks another update"; "A pending action that appears after the overlay opens refuses the update" |
| R6 updated or failed | `BranchUpdateResult` + status line | method outline; "An update failure reports the reason and clears the pending action" |
| R7 no other mutation | one `update_branch` interface method | design boundary |
| R8 head change is silent | existing classifier rule; no new event | "A branch update changes the head without a notification" |
| R9 no local operation | GitHub mutation only | design boundary |
| R10 changed head refused | gate before the request | "A changed head refuses the update before the request" |
| R11 restart reconciliation | `reconcile_pending` + new pending variant | "A pending update left by a previous run is reported failed" |

## Interaction Coverage Matrix

The owning use case's `## Interactions` table has one normalized entry.

| Capability | Consumer action | Design decision | E2E evidence |
|---|---|---|---|
| `pull-request-branch-update` | update a behind watched pull request branch | `PullRequestActions::update_branch` behind the TUI confirmation overlay; the result updates the status line and the inbox | "Developer updates a behind pull request branch from the inbox" |

## Persona Review

- `multi-account-developer`: relevant to the visible terminal action and the
  multi-account acting-account choice. Evidence: the e2e branch update
  scenario, the read-only-account scenarios, and the writer-preselection rule.
  The 2026-12-04 running record records the deliberate-confirmation and
  visible-result interests. No new persona is introduced.

## Structural Model

`docs/domain-model.md` gains the branch update relationship: the developer
confirms a branch update on a Watched Pull Request, the acting account requests
it, and GitHub reports updated or failed. The Watched Pull Request aggregate
keeps the pending action, branch update result, review decision, merge state,
head, and own-merge marker. Pending action and branch update result are
records, not new aggregates. The read-only exclusion is narrowed to "mutations
other than the confirmed merge or branch update". `docs/glossary.md` gains
`Branch update method` and `Branch update result`; the existing `Branch update`
term is updated to name the two methods and the result.

## Implementation Risk

The most likely failures are the GraphQL mutation shape, the overlay key
handling when a merge overlay is also available, and the classifier dropping
the persisted branch update result on the next observation. Mitigation:
implement the in-process fake and the gateway mutation first, then the overlay,
then the classifier carry-forward, and run the component and e2e levels
separately before the Ise rebuild.

## Coverage Process Boundaries

| Process | Started by | Instrumented artifact | Profile output | Merge step | Non-zero production probe |
|---|---|---|---|---|---|
| Gherkin test runner | `cargo test -p passuff --features test-support --test features_runner` | `passuff` library and binaries | `LLVM_PROFILE_FILE` per run | `./merge-coverages.sh` | a branch update path in `action.rs` |
| TUI subprocess | the `@e2e` scenarios | `passuff-tui` | the e2e profile | `./merge-coverages.sh` | a branch update path in `tui_main.rs` |

The existing `measure-coverage.sh` and `merge-coverages.sh` scripts remain the
entry points.

## Tasks and Rebuild Order

1. Commit the change proposal, use case, delta feature, and design.
2. Implement the domain types, the persisted field, the classifier carry, the
   inbox view, and the fake gateway record.
3. Implement the GraphQL mutation, the action service update path, and the TUI
   overlay and status line.
4. Add the step definitions and fixtures; remove `@wip`; run
   `./scripts/verify.sh` and `./scripts/verify.sh --e2e`.
5. Commit the base revision.
6. `givn ise clean crates/passuff-core/src/action.rs`.
7. Run the fresh subagent with the change id, Specification paths, test
   commands, and `givn instructions ise`.
8. Run both levels and `givn ise check --since <base-revision>`.
9. Adopt, run `givn check tasks`, `givn check review`, and archive.
