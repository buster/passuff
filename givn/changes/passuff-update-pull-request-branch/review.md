Review kind: self-review
Author: maki (agent, operator-directed)
Reviewer context: maki (agent, operator-directed)

# Review: passuff-update-pull-request-branch

PERSONAS: multi-account-developer
README-IMPACT: updated - terminal keymap, branch update section, and reference.

## Visual review

VISUAL-REVIEW: PASS

The e2e transcript at
`evidence/visual/developer-updates-a-behind-pull-request-branch-from-the-inbox/transcript.txt`
shows the update key hint, the resulting `updated acme/api#42` status line, and
exit status 0. The overlay reuses the merge confirmation pattern and the
existing theme tokens; the 100x30 snapshot is legible. The rendered terminal
frame is the visual reference; no screenshot is used for a terminal interface.

## Overlap dispositions

| Finding pair | Decision | Reason |
|---|---|---|
| "The inbox reconciles open pull requests when the interval elapses" vs "A read-only watching account leaves the update to another writer" | boundary | Reconciliation is observation; the update scenario is the acting-account rule. |
| "The activity table shows when the activity happened" vs "A read-only watching account leaves the update to another writer" | boundary | Activity time versus the acting-account rule. |
| "A standalone pull request shows no stack symbol" vs "A read-only account with no writer leaves the update unavailable" | boundary | Stack presentation versus the no-writer refusal. |
| "The developer closes dialogs with q" vs "A read-only account with no writer leaves the update unavailable" | boundary | Dialog navigation versus the no-writer refusal. |
| "The developer mutes notifications from the settings dialog" vs "A read-only account with no writer leaves the update unavailable" | boundary | Settings versus the no-writer refusal. |
| "The developer opens the key reference" vs "A read-only account with no writer leaves the update unavailable" | boundary | Key reference versus the no-writer refusal. |
| "The focus cycles between watched pull requests and activity" vs "Developer updates a behind pull request branch from the inbox" | boundary | Focus navigation versus the real update action. |
| "A long pull request key keeps its number visible" vs "Developer updates a behind pull request branch from the inbox" | boundary | Presentation versus the real update action. |
| "The developer sorts the watched list" vs "Developer updates a behind pull request branch from the inbox" | boundary | Sorting versus the real update action. |
| "The developer ignores and restores a pull request" vs "Developer updates a behind pull request branch from the inbox" | boundary | Ignore view versus the real update action. |
| "A merged stack member remains in the group" vs "A behind pull request offers the two update methods" | boundary | Stack grouping versus the update gate. |
| "The activity keeps the stack label" vs "A behind pull request offers the two update methods" | boundary | Stack labels versus the update gate. |
| "A commit push stays silent" vs "A branch update changes the head without a notification" | boundary | A push is not activity; the branch update is a head change and is also silent. |
| "Activity on someone else's pull request stays silent" vs "A branch update changes the head without a notification" | boundary | Different event paths. |
| "A reopened pull request stays silent" vs "A branch update changes the head without a notification" | boundary | Reopen versus the own branch update. |
| "A pull request already merged at the baseline is not reported on the next cycle" vs "A branch update changes the head without a notification" | boundary | Baseline suppression versus the head change. |
| "A disabled event family suppresses its notification" vs "A branch update changes the head without a notification" | boundary | Event toggle versus the head change. |
| "A restart does not replay notified activity" vs "A branch update changes the head without a notification" | boundary | Notification replay versus the head change. |
| "A non-notified change stays silent" vs "A branch update changes the head without a notification" | boundary | A different silent event path. |
| "Activity on a merged or closed pull request does not notify" vs "A branch update changes the head without a notification" | boundary | Terminal state versus the open head change. |
| "A review on a merged pull request does not notify" vs "A branch update changes the head without a notification" | boundary | Review event versus the head change. |

## Split-or-keep

| Scenario | Decision | Keep reason |
|---|---|---|
| A behind pull request offers the two update methods | keep | The method list is the scenario's subject; splitting would duplicate the overlay setup. |
| A read-only watching account leaves the update to another writer | keep | The two-account setup is the scenario's subject; it is the only proof of the preselected writer. |
| A pending action that appears after the overlay opens refuses the update | keep | The race between the overlay and the request is the subject; splitting would lose the regression. |
| A merge state that changes after the overlay opens refuses the update | keep | The confirmation-time recheck is the subject. |
| A pull request that closes after the overlay opens refuses the update | keep | The confirmation-time open-state recheck is the subject. |
| A read-only acting account cannot update after the overlay opens | keep | The permission recheck at confirmation is the subject. |
| The chosen update method is sent | keep | The outline covers both methods; splitting would duplicate the setup. |
| An update failure reports the reason and clears the pending action | keep | The failure reason, cleanup, and unchanged head are one regression. |
| A pending update left by a previous run is reported failed | keep | The restart reconciliation is the subject. |
| A branch update changes the head without a notification | keep | The silent head change and the next observation are one regression. |
| Developer updates a behind pull request branch from the inbox | keep | The real TUI action is the subject; the setup is the e2e interaction. |

## Implementation evidence check

0. **`@e2e` tag integrity.** The delta has one `@e2e` scenario, "Developer
   updates a behind pull request branch from the inbox". No scenario lost an
   `@e2e` tag.
1. **Empty step bodies.** 0 empty or stub bodies in
   `crates/passuff-cli/tests/steps/branch_update.rs`; the strict-mode proof
   recorded an undefined step exiting non-zero.
2. **Commit cross-check.** Every scenario task and `COMMIT:` line is checked;
   `givn check tasks` passed for 16 change scenarios at `594625d`.
3. **Components.** `PullRequestActions` is declared in `action_api.rs` and
   implemented by `ActionService` in `action.rs`; `GitHubWriteGateway` is
   implemented by `GitHubApiAdapter`. The composition root `tui_main.rs`
   constructs the service; `tui.rs` returns `TuiAction::UpdateBranch`. No other
   consumer imports the implementation.
4. **Strict mode.** `features_runner.rs` uses `.fail_on_skipped()`; the setup
   task records the undefined-step proof.
5. **E2E assertions.** The e2e Then steps assert the real TUI transcript
   (`updated acme/api#42`) and exit status 0; the binary is the real
   `passuff-tui --snapshot --keys "tab,u,y"`.
6. **Browser UI.** Not applicable; the interface is terminal.
7. **E2E command.** `givn/commands.yaml` names `./scripts/verify.sh --e2e`; the
   e2e step definitions are in the existing test package.
8. **One e2e per action.** The interaction inventory has one normalized entry
   and one e2e scenario.
9. **Test levels.** `verification/tasks-verification.json` at `594625d` records
   the change `non_e2e` 15/15 and `e2e` 1/1, zero failed or skipped; the
   component corpus is 227/227. The e2e transcript is the committed visual
   evidence.
10. **Design diff.** The implementation follows the design; the technical
    adjustments are the existing project patterns (the `u` key, the overlay,
    the shared pending action, and the synchronous GraphQL mutation).
11. **Interaction coverage.**

| Capability | Consumer action | E2E scenario |
|---|---|---|
| `pull-request-branch-update` | update a behind watched pull request branch | Developer updates a behind pull request branch from the inbox |

## Ise rebuild

- The design records one `Ise rebuild decision`: `Rebuild scope: component`,
  `Rebuild access: working-tree`, `Rebuild outcome: adopt`,
  `Rebuild execution: fresh context`.
- The base revision is `68cb750`. The fresh context received the change id,
  Specification paths, test commands, and `givn instructions ise`, with no
  deleted code, design notes, or producing conversation. It rebuilt
  `crates/passuff-core/src/action.rs` only.
- Both levels executed after the rebuild: the delta is 15/15 and 1/1, the
  retained corpus is 227/227, zero failed or skipped. The rebuilt component is
  adopted at `db8b661`.
- `givn ise check --since 68cb750` reports `Specification: match`, `Retained
  files (keep): match`, `End-to-end tests (e2e): match`, and one outside-scope
  path (`tasks.md`), which is advisory.
- **Rebuild finding:** none. The sixth fresh rebuild found no missing
  requirement; the earlier merge rebuilds' lessons (restart reconciliation,
  all-account pending state, confirmation-time rechecks) are already in this
  Specification.

## Architecture conformance

- `ActionService` owns the merge and branch update lifecycle;
  `GitHubApiAdapter` owns the external write channel; `Inbox` owns the read
  model; `TuiApp`/`tui_main` own the terminal presentation and the composition
  root.
- Dependency direction is `tui_main` -> `ActionService` -> `GitHubWriteGateway`
  -> `GitHubApiAdapter`. The core remains UI-agnostic.
- No consumer imports the `ActionService` implementation except the composition
  root and the test support. `tui.rs` uses the intent type.

## Arc42 conformance

| Arc42 chapter or fact | Durable-doc source | `arc42.md` claim | `design.md` | `tasks.md` | Implementation evidence | Match? |
|---|---|---|---|---|---|---|
| Branch update goal | `docs/arc42/01` | Yes | Goal and scope | Batch 1 | TUI overlay and scenarios | yes |
| Write constraints | `docs/arc42/02` | Yes | GraphQL mutation | Batch 1 | `github.rs` update mutation | yes |
| Write context | `docs/arc42/03` | Yes | Architecture Impact | Batch 1 | `action_api.rs`, `action.rs` | yes |
| Narrow write strategy | `docs/arc42/04` | Yes | D2 | Batch 1 | `action.rs` gate and gateway | yes |
| ActionService component | `docs/arc42/05` | Yes | Component table | Batch 1 | `action_api.rs`, `action.rs` | yes |
| Branch update runtime flow | `docs/arc42/06` | Yes | Action Service section | Batch 2 | `tui_main.rs`, `action.rs` | yes |
| Write path, permissions, restart, silent head | `docs/arc42/08` | Yes | D3-D5 | Batch 2 | `action.rs`, `classifier.rs` | yes |
| ADR-0008 amendment | `docs/arc42/09` | Yes | D1, D2 | Batch 4 | `ADR-0008-pull-request-write-path.md` | yes |
| QS-036, QS-037 | `docs/arc42/10` | Yes | Result and permission rules | Batches 1-2 | 15 component scenarios and the e2e | yes |
| R-044 to R-047 | `docs/arc42/11` | Yes | D2-D5 | Batches 1-2 | `action.rs`, `github.rs` | yes |
| Eleven terms | `docs/arc42/12` → `docs/glossary.md` | Yes | Vocabulary | Glossary rows | `docs/glossary.md` and code symbols | yes |
| Deployment | `docs/arc42/07` | No | Same binaries and local files | No task | No deployment change | yes |

The 12-row assessment is complete, the affected chapters are current, and no
chapter marked No carries an architecture fact from this change.

ARC42 CONFORMANCE: CLEAN

## Ubiquitous language and structural model

- `Branch update`, `Branch update method`, and `Branch update result` are in
  `docs/glossary.md` and are used consistently in the specs, design, and code:
  `BranchUpdateMethod`, `BranchUpdateResult`, `BranchUpdateRequest`, and
  `update_branch`.
- `docs/domain-model.md` adds the branch update relationship, the pending
  action, and the branch update result to the Watched Pull Request aggregate.
  The updated Mermaid structural overview was rendered and inspected; the
  branch update edge labels are legible.
- `README.md` documents the `u` key, the overlay, the methods, and the result;
  `docs/reference.md` documents the GraphQL `updatePullRequestBranch`
  operation and the result states.

## Coverage

No dead code was found; `cargo clippy --all-targets -- -D warnings` passes. The
new production paths are exercised by the 15 component scenarios, the e2e
scenario, and the retained 227-scenario corpus. Conflict resolution and local
git operations are outside the product by R9 and are not test targets. The
archive's Cobertura receipts are the authoritative coverage measurement.

## Classification

1. Dead code: none.
2. Missing test coverage: none found.
3. Legitimately hard to test: conflict resolution outside passuff, as specified
   out of scope.

REVIEW: PASS
