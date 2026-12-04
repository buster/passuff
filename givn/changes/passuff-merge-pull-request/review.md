Review kind: self-review
Author: maki (agent, operator-directed)
Reviewer context: maki (agent, operator-directed)

# Review: passuff-merge-pull-request

PERSONAS: multi-account-developer
README-IMPACT: updated - Prerequisites and Terminal inbox keymap

## Visual review

VISUAL-REVIEW: PASS

The e2e transcript at `evidence/visual/developer-merges-an-approved-pull-request-from-the-inbox/transcript.txt`
shows the merge confirmation and the result status. The overlay uses the
existing theme tokens and the terminal interface; the 100x30 snapshot is
legible. The rendered terminal frame is the visual reference; no screenshot is
used for a terminal interface.

## Overlap dispositions

| Finding pair | Decision | Reason |
|---|---|---|
| "The focus cycles between watched pull requests and activity" vs "Developer merges an approved pull request from the inbox" | boundary | The merge scenario asserts a mutation and a result; the focus scenario is navigation. |
| "A long pull request key keeps its number visible" vs "Developer merges an approved pull request from the inbox" | boundary | Different setup and different outcome. |
| "The developer sorts the watched list" vs "Developer merges an approved pull request from the inbox" | boundary | Sorting is a read-model view; the merge scenario is an action. |
| "The developer ignores and restores a pull request" vs "A read-only watching account leaves the merge to another writer" | boundary | Ignoring is a read-model view; the merge scenario is an acting-account rule. |
| "The inbox reconciles open pull requests when the interval elapses" vs "A merge requested through the inbox is recorded read and does not notify" | boundary | Reconciliation is observation; the merge scenario is a notification exception. |
| "A merged stack member remains in the group" vs "An approved, clean pull request offers merge" | boundary | The stack scenario asserts grouping; the merge scenario asserts the confirmation gate. |
| "The activity keeps the stack label" vs "An approved, clean pull request offers merge" | boundary | Stack labels versus the merge gate. |
| "A commit push stays silent" vs "A merge requested through the inbox is recorded read and does not notify" | boundary | A push is not activity; the own merge is a distinct read-record case. |
| "A review on a merged pull request does not notify" vs "A merge requested through the inbox is recorded read and does not notify" | boundary | The merged-review rule is a different event path. |
| "A standalone pull request shows no stack symbol" vs "A read-only account with no writer leaves merge unavailable" | boundary | Different presentations and outcomes. |

## Split-or-keep

| Scenario | Decision | Keep reason |
|---|---|---|
| A stacked merge names the downstack members | keep | The length is the stack setup; the scenario asserts the confirmation and result scope that the shorter stack scenarios do not. Splitting would duplicate the setup and lose the end-to-end assertion. |
| A writer account merges a pull request watched by another account | keep | The extra steps are the two-account setup; the scenario is the only proof that the acting account may differ from the watching account. |
| A failed merge clears the pending action and a later external merge notifies | keep | The steps prove the failure cleanup and the later notification together; splitting would lose the regression. |
| A write failure is reported as failed and does not suppress a later notification | keep | The steps prove the error mapping and the later notification together; splitting would lose the spec-gap regression. |
| A pending merge that outlives the poll window is reported unavailable | keep | The steps prove the five-second bound, the failed result, the cleanup, and the later notification together; splitting would lose the regression. |
| A read-only watching account leaves the merge to another writer | keep | The extra steps are the two-account setup; the scenario is the only proof that a read-only watching account defers to a writer and that the writer is preselected. |
| The merge checks the head observed by the watching account | keep | The two accounts observe different heads; the scenario is the only proof that the confirmed head comes from the watching account, not the acting account. |
| A merge as another writer does not notify any watching account | keep | The scenario is the only proof that the own-merge marker suppresses the state-change notification on every account that watches the pull request. |

## Implementation evidence check

0. **`@e2e` tag integrity.** The delta has one `@e2e` scenario, "Developer
   merges an approved pull request from the inbox". No scenario lost an `@e2e`
   tag.
1. **Empty step bodies.** 0 empty or stub bodies in
   `crates/passuff-cli/tests/steps/merge_pull_request.rs` and the other step
   files. The `{}` grep hits are format strings, not step bodies. The empty
   match arm found during the check was replaced with `continue`.
2. **Commit cross-check.** Every scenario task has a checked `COMMIT:` line.
   The `givn check tasks` scenario commit check passed for all 27 scenarios.
3. **Components.** `PullRequestActions` is declared in `action_api.rs` and
   implemented by `ActionService` in `action.rs`; `GitHubWriteGateway` is
   implemented by `GitHubApiAdapter`. The composition root `tui_main.rs`
   constructs the service; `tui.rs` returns `TuiAction::Merge`. No other
   consumer imports the implementation.
4. **Strict mode.** The setup task in `tasks.md` records the non-zero output:
   `total 1, passed 0, failed 1, skipped 0` for an undefined step.
5. **E2E assertions.** The e2e Then steps assert the real TUI transcript
   (`the TUI shows "merged acme/api#42"`) and `the exit status is 0`; the binary
   is the real `passuff-tui --snapshot --keys "tab,m,y"`.
6. **Browser UI.** Not applicable; the interface is terminal.
7. **E2E command.** `givn/commands.yaml` names `./scripts/verify.sh --e2e`; the
   e2e step definitions are in the existing test package; no parallel
   implementation exists.
8. **One e2e per action.** The interaction inventory has one normalized entry
   and one e2e scenario.
9. **Test levels.** `verification/tasks-verification.json` at `9c86f2b` records
   `non_e2e` 31/31 and `e2e` 1/1, zero failed or skipped; the component corpus
   is 197/197 and the change receipt is 32 scenarios. The e2e transcript is the
   committed visual evidence.
10. **Design diff.** Four small adjustments are recorded in `design.md`:
    `PullRequestView.head_oid`, `CurrentObservation.viewer_permission`, the
    gateway `node_id` argument, and the `--keys` parser location in
    `tui_main.rs`. No substantive deviation.
11. **Interaction coverage.**

| Capability | Consumer action | E2E scenario |
|---|---|---|
| `pull-request-merge` | merge an approved, clean watched pull request | Developer merges an approved pull request from the inbox |

## Ise rebuild

- The design records one `Ise rebuild decision`: `Rebuild scope: component`,
  `Rebuild access: working-tree`, `Rebuild outcome: adopt`,
  `Rebuild execution: fresh context`.
- The start task is in `tasks.md`; the base revision is `e1890b6`. The fresh
  context received the change id, Specification paths, test commands, and the
  `givn instructions ise` reference, with no deleted code, design notes, or
  producing conversation. It rebuilt `crates/passuff-core/src/action.rs` only.
- Working-tree limitation: green verification proves the tested behavior, not
  that the Specification alone was sufficient. The previous implementation
  remains in history; this is not a clean-room claim.
- Both levels executed after the sixth rebuild: the component corpus is
  197/197 and the change corpus 31/31, zero failed or skipped; the e2e level is
  1/1. The sixth fresh rebuild is adopted at `c232d65`.
- `givn ise check --since 24789bb` reports `Specification: match`, `Retained
  files (keep): match`, `End-to-end tests (e2e): match`, and one outside-scope
  path (`tasks.md`), which is advisory.
- **Rebuild finding:** `spec gap` (recorded in `proposal.md`). The third
  rebuild found the missing restart reconciliation and watching-account request;
  the fourth found the multi-account notification lifecycle; the fifth found the
  confirmation-time open/review/merge rechecks and the stacked result naming.
  Use case R1, R9, R13, R14, extensions 2d and 3c, and the new scenarios correct
  them. The sixth rebuild found no gap and is adopted.

## Architecture conformance

- `ActionService` owns the merge lifecycle; `GitHubApiAdapter` owns the external
  write channel; `Inbox` owns the read model; `TuiApp`/`tui_main` own the
  terminal presentation and the composition root.
- Dependency direction is `tui_main` -> `ActionService` -> `GitHubWriteGateway`
  -> `GitHubApiAdapter`. The core remains UI-agnostic; the new action types use
  no terminal or CLI crate.
- No consumer imports the `ActionService` implementation except the composition
  root. `tui.rs` uses the intent type, not the service.
- The confirmed `multi-account-developer` persona is the review lens; no new or
  invented persona was added.

## Arc42 conformance

| Arc42 chapter or fact | Durable-doc source | `arc42.md` claim | `design.md` | `tasks.md` | Implementation evidence | Match? |
|---|---|---|---|---|---|---|
| Merge goal | `docs/arc42/01` | Yes | Goal and scope | Batches 1-2 | TUI overlay and scenarios | yes |
| Write constraints | `docs/arc42/02` | Yes | D2 write channel | Batch 2 | `github.rs` GraphQL/REST merge | yes |
| Write context | `docs/arc42/03` | Yes | Architecture Impact | Batch 2 | `action_api.rs`, `action.rs` | yes |
| Narrow write strategy | `docs/arc42/04` | Yes | D2 | Batch 2 | `action.rs` gate and gateway | yes |
| ActionService component | `docs/arc42/05` | Yes | Component table | Batches 1-2 | `action_api.rs`, `action.rs` | yes |
| Merge runtime flow | `docs/arc42/06` | Yes | Action Service section | Batch 2 | `tui_main.rs`, `action.rs` | yes |
| Write path, permissions, own merge, error path | `docs/arc42/08` | Yes | D3-D6 | Batches 2-4, spec-gap batch | `classifier.rs`, `action.rs` | yes |
| ADR-0008 | `docs/arc42/09` | Yes | D2 | Batch 2 | `docs/arc42/adr/ADR-0008-pull-request-write-path.md` | yes |
| QS-034, QS-035 | `docs/arc42/10` | Yes | Result and permission rules | Batches 1-2 | The 31 component scenarios and the e2e | yes |
| R-037 to R-043 | `docs/arc42/11` | Yes | D2, D3, D4, D6 | Batches 2-4, spec-gap batches | `action.rs`, `github.rs` | yes |
| Nine terms | `docs/arc42/12` → `docs/glossary.md` | Yes | Vocabulary | Glossary rows | `docs/glossary.md` and the code symbols | yes |
| Deployment | `docs/arc42/07` | No | Same binaries and local files | No task | No deployment change | yes |

The 12-row assessment is complete, the affected chapters are current, and no
chapter marked No carries an architecture fact from this change.

ARC42 CONFORMANCE: CLEAN

## Ubiquitous language and structural model

- The nine terms are in `docs/glossary.md` and are used in the specs, design,
  and code: Merge strategy (`MergeStrategy`), Review decision
  (`ReviewDecision`), Merge state (`MergeState`), Acting account
  (`acting_account`), Branch update (the next change), Merge result
  (`MergeResult`), Confirmed head (`expected_head_oid`), Pending action
  (`PendingAction`), and Merge queue (GitHub mechanism).
- `docs/domain-model.md` adds the Pull Request Action responsibility, the merge
  relationships, and the new Watched Pull Request fields. The updated Mermaid
  structural overview was rendered and inspected: the new
  "confirms a merge on", "requests a merge through the acting account", and
  "reports the merge result on" edges are legible and the boundaries table
  matches the implementation.
- The user documentation sweep updated `README.md` (write access prerequisite,
  `m` key, confirmation keys) and `docs/reference.md` (`m`/`y`/`n`/`s`,
  overlays, merge behavior, the GraphQL `mergePullRequest` operation, the
  asynchronous REST route, and the shared node selection). No old read-only
  statement remains in the product docs.

## Coverage

No dead code was found; `cargo clippy --all-targets -- -D warnings` passes. The
new production paths are exercised by the 31 component scenarios and the e2e
scenario; the earlier `action.rs` unit tests were converted to component
scenarios. The asynchronous result expiry
after GitHub's 24-hour retention is legitimately hard to test locally; the
bounded poll and the next-observation reconciliation are the local behavior,
and the pending cleanup regression at `0f1809a` covers the terminal
observation. The review did not run the coverage command; the archive's
Cobertura receipts are the authoritative measurement and the classification
above is from inspection.

## Classification

1. Dead code: none.
2. Missing test coverage: none found.
3. Legitimately hard to test: the external 24-hour retention expiry, as noted
   above.

REVIEW: PASS
