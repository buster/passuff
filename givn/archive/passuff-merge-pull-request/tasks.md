# Tasks: passuff-merge-pull-request

Owning use case: `givn/specs/merge-pull-request/usecase.md`.
Design: `design.md`.

## Setup

- [x] **Setup: runner, strict mode, and step skeleton.**
  - Design constraints: `./scripts/verify.sh` is the non-e2e command and `./scripts/verify.sh --e2e` is the e2e command; the runner is `crates/passuff-cli/tests/features_runner.rs` with `.fail_on_skipped()`; the new step file is `crates/passuff-cli/tests/steps/merge_pull_request.rs`, registered in `features_runner.rs`; a new step body starts as `unimplemented!()`.
  - Proof: run `GIVN_FEATURES=givn/changes GIVN_SCENARIO="An approved, clean pull request offers merge" cargo test -p passuff --features test-support --test features_runner`, confirm non-zero, then leave the `@wip` scenario failing until its batch.
  - Proof output:

      ```text
      FAILED: Strict probe :: Undefined merge step fails

        undefined Given  -> an undefined merge step
          Step doesn't match any function
      givn test-result: total 1, passed 0, failed 1, skipped 0
      ```

  - End state: the skeleton compiles; the strict-mode proof is recorded in the commit body.

## Batch 1: Merge availability and confirmation

- [x] **Scenario: An approved, clean pull request offers merge**
  - Owning use case: `givn/specs/merge-pull-request/usecase.md`.
  - Design constraints: add `MergeStrategy`, `ReviewDecision`, `MergeState`, and `AllowedMergeMethods`; fetch `reviewDecision`, `mergeable`, `mergeStateStatus`, `viewerPermission`, and repository merge settings; `PullRequestView` carries the fields; `TuiApp` opens the merge overlay on `m`; `y` returns `TuiAction::Merge`; the overlay shows `Merge acme/api#42`, `squash`, `rebase`, and `head <oid>`; the component interface is `PullRequestActions`.
  - [x] COMMIT: 3dce94b182c80cb8deb54e49ed30dfd44dd147f7 -- Batch: merge-availability

- [x] **Scenario: A pull request without an approving review does not offer merge**
  - Owning use case: `givn/specs/merge-pull-request/usecase.md`.
  - Design constraints: the status line renders `merge unavailable: review decision <decision>`; the overlay does not open.
  - [x] COMMIT: 3dce94b182c80cb8deb54e49ed30dfd44dd147f7 -- Batch: merge-availability

- [x] **Scenario: A blocked merge state does not offer merge**
  - Owning use case: `givn/specs/merge-pull-request/usecase.md`.
  - Design constraints: the status line renders `merge unavailable: merge state <state>`; the overlay does not open.
  - [x] COMMIT: 3dce94b182c80cb8deb54e49ed30dfd44dd147f7 -- Batch: merge-availability

- [x] **Scenario Outline: The repository's allowed methods filter the merge strategies**
  - Owning use case: `givn/specs/merge-pull-request/usecase.md`.
  - Design constraints: `AllowedMergeMethods` holds squash and rebase; the overlay lists only the allowed strategies; merge commit is not offered; `s` cycles the available strategies.
  - [x] COMMIT: 3dce94b182c80cb8deb54e49ed30dfd44dd147f7 -- Batch: merge-availability

- [x] **Scenario: A repository that allows neither squash nor rebase does not offer merge**
  - Owning use case: `givn/specs/merge-pull-request/usecase.md`.
  - Design constraints: the status line renders `merge unavailable: no allowed strategy`; the browser fallback stays.
  - [x] COMMIT: 3dce94b182c80cb8deb54e49ed30dfd44dd147f7 -- Batch: merge-availability

- [x] **Scenario: A read-only watching account leaves the merge to another writer**
  - Owning use case: `givn/specs/merge-pull-request/usecase.md`.
  - Design constraints: `viewerPermission` `WRITE`, `MAINTAIN`, and `ADMIN` are writers; `acting_accounts` collects writers from every account's observation; the watching account is the default only when it is a writer; the overlay shows `acting account: work`.
  - [x] COMMIT: 3dce94b182c80cb8deb54e49ed30dfd44dd147f7 -- Batch: merge-availability

- [x] **Scenario: A read-only account with no writer leaves merge unavailable**
  - Owning use case: `givn/specs/merge-pull-request/usecase.md`.
  - Design constraints: the status line renders `merge unavailable: no acting account`; no request is sent.
  - [x] COMMIT: 3dce94b182c80cb8deb54e49ed30dfd44dd147f7 -- Batch: merge-availability

- [x] **Scenario: A version-1 state loads with empty history (modified)**
  - Owning use case: `givn/specs/review-activity-inbox/usecase.md`.
  - Design constraints: the state schema moves to version 3; versions 1 and 2 migrate additively; the delta `@givn.modified` scenario replaces the permanent version-2 expectation.
  - [x] COMMIT: 3c40684 -- Batch: state-version-3

## Batch 2: Merge execution and result

- [x] **Scenario: A changed head refuses the merge before the request**
  - Owning use case: `givn/specs/merge-pull-request/usecase.md`.
  - Design constraints: `MergeConfirm` carries the confirmed head; `ActionService` compares it with the observed head; the status line renders `merge refused: head changed`; the gateway is not called.
  - [x] COMMIT: 5b9e5c9235f08dd9ec7bd3c637a678f93917ac0e -- Batch: merge-execution

- [x] **Scenario Outline: The merge result is reported**
  - Owning use case: `givn/specs/merge-pull-request/usecase.md`.
  - Design constraints: `MergeResult` is `Merged`, `Enqueued`, `Pending`, `Failed`, or `Refused`; the status line renders `merged acme/api#42`, `enqueued acme/api#42`, `pending acme/api#42`, or `failed acme/api#42: <reason>`; the pending action clears on a final result.
  - [x] COMMIT: 5b9e5c9235f08dd9ec7bd3c637a678f93917ac0e -- Batch: merge-execution

- [x] **Scenario: A pending merge is polled to a final result**
  - Owning use case: `givn/specs/merge-pull-request/usecase.md`.
  - Design constraints: a pending async result is polled with a bounded interval; the final result replaces the pending status; the fake gateway returns pending then merged.
  - [x] COMMIT: 5b9e5c9235f08dd9ec7bd3c637a678f93917ac0e -- Batch: merge-execution

- [x] **Scenario: A pending action blocks another merge**
  - Owning use case: `givn/specs/merge-pull-request/usecase.md`.
  - Design constraints: `pending_action` is persisted before the request; the status line renders `merge unavailable: a merge is pending`; the overlay does not open.
  - [x] COMMIT: 5b9e5c9235f08dd9ec7bd3c637a678f93917ac0e -- Batch: merge-execution

## Batch 3: Stacked merge

- [x] **Scenario: A stacked merge names the downstack members**
  - Owning use case: `givn/specs/merge-pull-request/usecase.md`.
  - Design constraints: the overlay lists the selected member and every open downstack member; the action service uses the asynchronous REST merge endpoint for a stacked pull request; the request carries the selected pull request; the status line reports the selected member and the result names the affected members.
  - [x] COMMIT: 83bcab69b9f21939184bef59d31875485bc2fbbd -- Batch: stacked-merge

## Batch 4: Own-merge notification

- [x] **Scenario: A merge requested through the inbox is recorded read and does not notify**
  - Owning use case: `givn/specs/merge-pull-request/usecase.md`.
  - Design constraints: `ActionService` sets `own_merge = true` before the request; the classifier records the state change read and suppresses the notification; the marker clears when the state change is recorded; the activity summary is `Merged`.
  - [x] COMMIT: f4bbbe7fae5ca69d6fcb073a1690db6c308ca5e7 -- Batch: own-merge

- [x] **Scenario: A merge performed outside passuff still notifies**
  - Owning use case: `givn/specs/merge-pull-request/usecase.md`.
  - Design constraints: a merge without `own_merge` follows the existing R8 state-change notification; the digest and transcript report it.
  - [x] COMMIT: f4bbbe7fae5ca69d6fcb073a1690db6c308ca5e7 -- Batch: own-merge

## Batch 5: E2E

- [x] **Scenario: Developer merges an approved pull request from the inbox**
  - Owning use case: `givn/specs/merge-pull-request/usecase.md`.
  - Design constraints: the real `passuff-tui --snapshot --keys "tab,m,y"` against the loopback fake GitHub; the fake server answers the merge mutation or the REST merge request; the Then step asserts the TUI transcript `merged acme/api#42` and exit 0.
  - [x] COMMIT: 6f97f8125773451ec948ecf04f6b8f3d628a559a -- Batch: e2e-merge

## Rebuild batch

- [x] **Rebuild start: commit the base and clean the action component.**
  - Design constraints: `Rebuild scope: component`, `Rebuild access: working-tree`, `Rebuild outcome: adopt`, `Rebuild execution: fresh context`; the boundary is `crates/passuff-core/src/action.rs`; the interface is `action_api.rs`; run `givn ise clean crates/passuff-core/src/action.rs` after committing the base revision.
  - [x] COMMIT: e1890b6 -- Batch: rebuild-base

- [x] **Rebuild verification: adopt the fresh rebuild.**
  - Design constraints: start the fresh subagent with the change id, the Specification paths (`givn/specs/merge-pull-request/usecase.md`, the delta feature, the retained `givn/specs/**`), the test commands (`./scripts/verify.sh` and `./scripts/verify.sh --e2e`), and the reference to `givn instructions ise`; run `givn ise check --since <base-revision>`; adopt the replacement.
  - [x] COMMIT: 746c0f9 -- Batch: rebuild-adopt

## Batch 6: Spec gap and component conversion

- [x] **Scenario: A writer account merges a pull request watched by another account**
  - Owning use case: `givn/specs/merge-pull-request/usecase.md`.
  - Design constraints: the acting account may differ from the watching account; the service finds the owner and checks the acting account's repository write permission.
  - [x] COMMIT: 9fc9d72 -- Batch: spec-gap-and-component-conversion

- [x] **Scenario: The merge request carries the confirmed strategy and head**
  - Owning use case: `givn/specs/merge-pull-request/usecase.md`.
  - Design constraints: the gateway request records `strategy`, `expected_head`, and `stacked`; the pending action clears on a final result.
  - [x] COMMIT: 9fc9d72 -- Batch: spec-gap-and-component-conversion

- [x] **Scenario: A pending action that appears after the overlay opens refuses the merge**
  - Owning use case: `givn/specs/merge-pull-request/usecase.md`.
  - Design constraints: the service rechecks the pending action on confirmation, not only the TUI pre-check; the request is not sent.
  - [x] COMMIT: 9fc9d72 -- Batch: spec-gap-and-component-conversion

- [x] **Scenario: A failed merge clears the pending action and a later external merge notifies**
  - Owning use case: `givn/specs/merge-pull-request/usecase.md`.
  - Design constraints: `record_result` clears `pending_action` and `own_merge` on `Failed`; a later external merge notifies.
  - [x] COMMIT: 9fc9d72 -- Batch: spec-gap-and-component-conversion

- [x] **Scenario: A write failure is reported as failed and does not suppress a later notification**
  - Owning use case: `givn/specs/merge-pull-request/usecase.md`.
  - Design constraints: a credential, gateway, or poll error becomes `MergeResult::Failed`; it is recorded, clears the pending action and own-merge marker, and a later external merge notifies.
  - [x] COMMIT: 9fc9d72 -- Batch: spec-gap-and-component-conversion

- [x] **Assertion: the stacked merge uses the async channel**
  - Owning use case: `givn/specs/merge-pull-request/usecase.md`.
  - Design constraints: the fake gateway records `stacked`; the stack scenario asserts the async channel.
  - [x] COMMIT: 9fc9d72 -- Batch: spec-gap-and-component-conversion

- [x] **Conversion: remove the six action.rs unit tests and cover their contracts in the component scenarios**
  - Owning use case: `givn/specs/merge-pull-request/usecase.md`.
  - Design constraints: the component scenarios cover the gate, pending race, request shape, stack channel, failed cleanup, and poll result; `action.rs` has no `#[cfg(test)]` module.
  - [x] COMMIT: 9fc9d72 -- Batch: spec-gap-and-component-conversion

## Batch 7: Spec gaps from the second rebuild

- [x] **Scenario: A read-only acting account cannot merge after the overlay opens**
  - Owning use case: `givn/specs/merge-pull-request/usecase.md`.
  - Design constraints: the service rechecks the acting account's write permission from its observations at confirmation; a revoked permission refuses with `no acting account` and sends no request.
  - [x] COMMIT: a95e3b0 -- Batch: spec-gaps-second-rebuild

- [x] **Scenario: A pending merge that outlives the poll window is reported unavailable**
  - Owning use case: `givn/specs/merge-pull-request/usecase.md`.
  - Design constraints: five attempts one second apart; exhaustion returns `Failed "merge result unavailable"`; the pending action and own-merge marker clear; the next observation reconciles.
  - [x] COMMIT: a95e3b0 -- Batch: spec-gaps-second-rebuild

- [x] **Fixture and assertions: force the cross-account owner, time the confirmation, and cover the service permission and poll bound**
  - Owning use case: `givn/specs/merge-pull-request/usecase.md`.
  - Design constraints: remove the acting account's observation of `#42`, assert the merge request and result through the personal owner, record the confirmation duration, and assert the five-second bound.
  - [x] COMMIT: a95e3b0 -- Batch: spec-gaps-second-rebuild

## Batch 8: Third fresh rebuild

- [x] **Rebuild start: commit the base and clean the action component.**
  - Design constraints: `Rebuild scope: component`, `Rebuild access: working-tree`, `Rebuild outcome: adopt`, `Rebuild execution: fresh context`; the boundary is `crates/passuff-core/src/action.rs`; the interface is `action_api.rs`; `givn ise clean crates/passuff-core/src/action.rs` after the base revision.
  - [x] COMMIT: cfdb23c -- Batch: third-rebuild-base

- [x] **Rebuild verification: the third fresh rebuild was not adopted.**
  - Design constraints: the rebuild passed every test but left the restart reconciliation unimplemented and the watching account ambiguous when several accounts watch the pull request; the gaps move to Batch 9 and the replacement waits for the fourth fresh rebuild.
  - [x] COMMIT: cfdb23c -- Batch: third-rebuild-not-adopted

## Batch 9: Spec gaps from the third rebuild

- [x] **Scenario: A pending merge left by a previous run is reported unavailable**
  - Owning use case: `givn/specs/merge-pull-request/usecase.md`.
  - Design constraints: `reconcile_pending` settles every pending action at startup as `Failed "merge result unavailable"` and clears the pending action and the own-merge marker; a restart has no live poll to resume.
  - [x] COMMIT: 8cd8107 -- Batch: third-rebuild-spec-gaps

- [x] **Scenario: The merge checks the head observed by the watching account**
  - Owning use case: `givn/specs/merge-pull-request/usecase.md`.
  - Design constraints: `MergeRequest` carries the watching account and the acting account; the service reads the confirmed head and pending action from the watching account's observation and the write permission from the acting account's observations.
  - [x] COMMIT: 8cd8107 -- Batch: third-rebuild-spec-gaps

- [x] **Fixture and wiring: per-account observation head, restart startup, and the watching account**
  - Owning use case: `givn/specs/merge-pull-request/usecase.md`.
  - Design constraints: the fixture patches one account's observed head; `run_tui_start` mirrors the binary startup reconciliation; the TUI confirmation carries the watching account; the persisted merge result is asserted.
  - [x] COMMIT: 8cd8107 -- Batch: third-rebuild-spec-gaps

## Batch 10: Fourth fresh rebuild

- [x] **Rebuild start: commit the corrected Specification and clean the action component**
  - Design constraints: the base is the Batch 9 task record; `givn ise clean crates/passuff-core/src/action.rs`; fresh context.
  - [x] COMMIT: 06a4ef5 -- Batch: fourth-rebuild-base

- [x] **Rebuild verification: the fourth fresh rebuild was not adopted.**
  - Design constraints: both scenario levels were green, but the result settled only the watching account's observation; the multi-account notification gap moves to Batch 11 and the replacement waits for the fifth fresh rebuild.
  - [x] COMMIT: 06a4ef5 -- Batch: fourth-rebuild-not-adopted

## Batch 11: Spec gap from the fourth rebuild

- [x] **Scenario: A merge as another writer does not notify any watching account**
  - Owning use case: `givn/specs/merge-pull-request/usecase.md`.
  - Design constraints: the pending action and own-merge marker are recorded and settled on every account that watches the pull request, so a merge requested from one account's row suppresses the state-change notification on the other observations.
  - [x] COMMIT: 3d0eb1c -- Batch: fourth-rebuild-spec-gap

- [x] **Fix: record and settle the pending action on every observation of the pull request**
  - Owning use case: `givn/specs/merge-pull-request/usecase.md`.
  - Design constraints: R6 and R9 apply to the pull request, not to the selected account; `record_pending` and `finish` iterate every account.
  - [x] COMMIT: 3d0eb1c -- Batch: fourth-rebuild-spec-gap

## Batch 12: Fifth fresh rebuild

- [x] **Rebuild start: commit the corrected Specification and clean the action component**
  - Design constraints: the base is the Batch 11 task record; `givn ise clean crates/passuff-core/src/action.rs`; fresh context.
  - [x] COMMIT: 2841d99 -- Batch: fifth-rebuild-base

- [x] **Rebuild verification: the fifth fresh rebuild was not adopted.**
  - Design constraints: both scenario levels were green, but the confirmation gate dropped the open, review, and merge-state rechecks, and the stacked result named only the selected member; the gaps move to Batch 13 and the replacement waits for the sixth fresh rebuild.
  - [x] COMMIT: 2841d99 -- Batch: fifth-rebuild-not-adopted

## Batch 13: Spec gaps from the fifth rebuild

- [x] **Scenario: A review decision that changes after the overlay opens refuses the merge**
  - Owning use case: `givn/specs/merge-pull-request/usecase.md`.
  - Design constraints: the service rechecks the watching account's review decision at confirmation; a change to changes requested refuses before the request.
  - [x] COMMIT: 684c143 -- Batch: fifth-rebuild-spec-gaps

- [x] **Scenario: A merge state that changes after the overlay opens refuses the merge**
  - Owning use case: `givn/specs/merge-pull-request/usecase.md`.
  - Design constraints: the service rechecks the watching account's merge state at confirmation; a change to blocked refuses before the request.
  - [x] COMMIT: 684c143 -- Batch: fifth-rebuild-spec-gaps

- [x] **Scenario: A pull request that closes after the overlay opens refuses the merge**
  - Owning use case: `givn/specs/merge-pull-request/usecase.md`.
  - Design constraints: the service rechecks the watching account's open state at confirmation; a closed pull request refuses before the request.
  - [x] COMMIT: 684c143 -- Batch: fifth-rebuild-spec-gaps

- [x] **Assertion: the stacked result names the downstack member**
  - Owning use case: `givn/specs/merge-pull-request/usecase.md`.
  - Design constraints: R7 requires the confirmation and result to name the selected member and the downstack members; the result status renders `merged <selected> (with <downstack>)`.
  - [x] COMMIT: 684c143 -- Batch: fifth-rebuild-spec-gaps

- [x] **Fixture: observed state change and post-overlay review, merge-state, and close steps**
  - Owning use case: `givn/specs/merge-pull-request/usecase.md`.
  - Design constraints: the fixture patches `current.state` without a check, and the step definitions change the persisted observation after the overlay opens.
  - [x] COMMIT: 684c143 -- Batch: fifth-rebuild-spec-gaps

## Batch 14: Sixth fresh rebuild

- [x] **Rebuild start: commit the corrected Specification and clean the action component**
  - Design constraints: the base is the Batch 13 task record; `givn ise clean crates/passuff-core/src/action.rs`; fresh context.
  - [x] COMMIT: 24789bb -- Batch: sixth-rebuild-base

- [x] **Rebuild verification: adopt the sixth fresh rebuild**
  - Design constraints: the fresh subagent receives the change id, the updated Specification paths, the test commands, and `givn instructions ise`; no deleted code or design notes; `givn ise check --since <base>`; both levels.
  - [x] COMMIT: c232d65 -- Batch: sixth-rebuild-adopt
