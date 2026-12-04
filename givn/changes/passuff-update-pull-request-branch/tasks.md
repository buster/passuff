# Tasks: passuff-update-pull-request-branch

Owning use case: `givn/specs/update-pull-request-branch/usecase.md`.
Design: `design.md`.

## Setup

- [x] **Setup: runner, strict mode, and step skeleton.**
  - Design constraints: `./scripts/verify.sh` is the non-e2e command and `./scripts/verify.sh --e2e` is the e2e command; the runner is `crates/passuff-cli/tests/features_runner.rs` with `.fail_on_skipped()`; the new step file is `crates/passuff-cli/tests/steps/branch_update.rs`, registered in `features_runner.rs`; a new step body starts as `unimplemented!()`.
  - Proof: run `GIVN_FEATURES=givn/changes GIVN_SCENARIO="A behind pull request offers the two update methods" PASSUFF_TEST_LEVEL=non_e2e cargo test -p passuff --features test-support --test features_runner`, confirm non-zero, and record the output here during setup.
  - Proof output:

      ```text
      FAILED: Pull request branch update :: A behind pull request offers the two update methods
        failed When  -> the developer opens the branch update action for "acme/api#42"
          Step panicked. Captured output: not implemented
      givn test-result: total 1, passed 0, failed 1, skipped 0
      ```

      An undefined step in a temporary probe feature reports `undefined ... Step doesn't match any function` and the same non-zero exit, so `.fail_on_skipped()` rejects missing bindings.
  - End state: the skeleton compiles; the strict-mode proof is recorded in the commit body.

## Batch 1: Update availability and confirmation

- [x] **Scenario: A behind pull request offers the two update methods**
  - Owning use case: `givn/specs/update-pull-request-branch/usecase.md`.
  - Design constraints: add `BranchUpdateMethod`; `PullRequestView` carries the merge state and acting accounts; `TuiApp` opens the update overlay on `u`; `s` cycles the methods; `y` returns `TuiAction::UpdateBranch`; the overlay shows `Update acme/api#42`, `acting account: personal`, `rebase`, `merge base into branch`, and `head 1a2b3c`.
  - [x] COMMIT: 55c128aba2c5f8cd5ebfb380175b73bd041eb949 -- Batch: branch-update-availability

- [x] **Scenario: A pull request that is not behind does not offer the update**
  - Owning use case: `givn/specs/update-pull-request-branch/usecase.md`.
  - Design constraints: the status line renders `update unavailable: merge state <state>`; the overlay does not open.
  - [x] COMMIT: 55c128aba2c5f8cd5ebfb380175b73bd041eb949 -- Batch: branch-update-availability

- [x] **Scenario: A read-only watching account leaves the update to another writer**
  - Owning use case: `givn/specs/update-pull-request-branch/usecase.md`.
  - Design constraints: `viewerPermission` `WRITE`, `MAINTAIN`, and `ADMIN` are writers; `acting_accounts` collects writers from every account's observation; the watching account is the default only when it is a writer; the overlay shows `acting account: work`.
  - [x] COMMIT: 55c128aba2c5f8cd5ebfb380175b73bd041eb949 -- Batch: branch-update-availability

- [x] **Scenario: A read-only account with no writer leaves the update unavailable**
  - Owning use case: `givn/specs/update-pull-request-branch/usecase.md`.
  - Design constraints: the status line renders `update unavailable: no acting account`; no request is sent.
  - [x] COMMIT: 55c128aba2c5f8cd5ebfb380175b73bd041eb949 -- Batch: branch-update-availability

- [x] **Scenario: A pending action blocks another update**
  - Owning use case: `givn/specs/update-pull-request-branch/usecase.md`.
  - Design constraints: `pending_action` is read from the watched observation; the status line renders `update unavailable: a merge is pending`; the overlay does not open.
  - [x] COMMIT: 55c128aba2c5f8cd5ebfb380175b73bd041eb949 -- Batch: branch-update-availability

## Batch 2: Update execution, gate, and result

- [x] **Scenario: A changed head refuses the update before the request**
  - Owning use case: `givn/specs/update-pull-request-branch/usecase.md`.
  - Design constraints: `UpdateConfirm` carries the confirmed head; `ActionService::update_branch` compares it with the watching observation; the status line renders `update refused: head changed`; the gateway is not called.
  - [x] COMMIT: 4bc59e1440c9ff13065b15139bbca300ae26c87f -- Batch: branch-update-execution

- [x] **Scenario: A pending action that appears after the overlay opens refuses the update**
  - Owning use case: `givn/specs/update-pull-request-branch/usecase.md`.
  - Design constraints: the service rechecks the pending action on confirmation; the status line renders `update refused: a merge is pending`; the request is not sent and the pending action stays.
  - [x] COMMIT: 4bc59e1440c9ff13065b15139bbca300ae26c87f -- Batch: branch-update-execution

- [x] **Scenario: A merge state that changes after the overlay opens refuses the update**
  - Owning use case: `givn/specs/update-pull-request-branch/usecase.md`.
  - Design constraints: the service rechecks the merge state from the watching observation; the status line renders `update refused: merge state clean`; the request is not sent.
  - [x] COMMIT: 4bc59e1440c9ff13065b15139bbca300ae26c87f -- Batch: branch-update-execution

- [x] **Scenario: A pull request that closes after the overlay opens refuses the update**
  - Owning use case: `givn/specs/update-pull-request-branch/usecase.md`.
  - Design constraints: the service rechecks the open state from the watching observation; the status line renders `update refused: pull request closed`; the request is not sent.
  - [x] COMMIT: 4bc59e1440c9ff13065b15139bbca300ae26c87f -- Batch: branch-update-execution

- [x] **Scenario: A read-only acting account cannot update after the overlay opens**
  - Owning use case: `givn/specs/update-pull-request-branch/usecase.md`.
  - Design constraints: the service rechecks the acting account's write permission from its observations; the status line renders `update refused: no acting account`; the request is not sent; no pending action remains.
  - [x] COMMIT: 4bc59e1440c9ff13065b15139bbca300ae26c87f -- Batch: branch-update-execution

- [x] **Scenario Outline: The chosen update method is sent**
  - Owning use case: `givn/specs/update-pull-request-branch/usecase.md`.
  - Design constraints: `BranchUpdateRequest` carries the method and head; `s` selects `rebase` or `merge base into branch`; the fake gateway records the method and expected head; the status line renders `updated acme/api#42`.
  - [x] COMMIT: 4bc59e1440c9ff13065b15139bbca300ae26c87f -- Batch: branch-update-execution

- [x] **Scenario: An update failure reports the reason and clears the pending action**
  - Owning use case: `givn/specs/update-pull-request-branch/usecase.md`.
  - Design constraints: `BranchUpdateResult::Failed` carries the reason; the status line renders `failed acme/api#42: merge conflict`; the pending action clears; the observed head stays `1a2b3c`.
  - [x] COMMIT: 4bc59e1440c9ff13065b15139bbca300ae26c87f -- Batch: branch-update-execution

- [x] **Scenario: A pending update left by a previous run is reported failed**
  - Owning use case: `givn/specs/update-pull-request-branch/usecase.md`.
  - Design constraints: `reconcile_pending` recognizes `PendingAction::UpdateBranch`, records `Failed "branch update result unavailable"`, and clears the pending action; the merge pending path keeps `merge result unavailable`.
  - [x] COMMIT: 4bc59e1440c9ff13065b15139bbca300ae26c87f -- Batch: branch-update-execution

- [x] **Scenario: A branch update changes the head without a notification**
  - Owning use case: `givn/specs/update-pull-request-branch/usecase.md`.
  - Design constraints: the classifier copies `branch_update_result` and keeps the existing commit/push silence; the next check observes the new head and records no notification.
  - [x] COMMIT: 4bc59e1440c9ff13065b15139bbca300ae26c87f -- Batch: branch-update-execution

## Batch 3: E2E

- [x] **Scenario: Developer updates a behind pull request branch from the inbox**
  - Owning use case: `givn/specs/update-pull-request-branch/usecase.md`.
  - Design constraints: the real `passuff-tui --snapshot --keys "tab,u,y"` against the loopback fake GitHub; the fake server answers the `updatePullRequestBranch` mutation; the Then step asserts `updated acme/api#42` and exit 0.
  - [x] COMMIT: 2638a68a58c44937c18bf8b9341f4d1d75492b49 -- Batch: branch-update-e2e

## Batch 4: Documentation

- [x] **Documentation: glossary, domain model, arc42, README, and reference**
  - Owning use case: `givn/specs/update-pull-request-branch/usecase.md`.
  - Design constraints: `docs/glossary.md` gains `Branch update method` and `Branch update result`; `docs/domain-model.md` gains the branch update relationship and fields; `docs/arc42/*` and ADR-0008 record the second write operation; `README.md` and `docs/reference.md` document the `u` key, the overlay, and the result; the Mermaid diagram is rendered and inspected.
  - [x] COMMIT: 5efd72c949a9d145f67fabeddad8011f3ced33f9 -- Batch: branch-update-docs

## Rebuild batch

- [x] **Rebuild start: commit the base and clean the action component**
  - Design constraints: the base is the last implementation batch; `givn ise clean crates/passuff-core/src/action.rs`; `Rebuild execution: fresh context`.
  - [x] COMMIT: 7864f2e -- Batch: branch-update-rebuild-base

- [x] **Rebuild verification: adopt the fresh rebuild**
  - Design constraints: the fresh subagent receives the change id, the updated Specification paths, the test commands, and `givn instructions ise`; no deleted code or design notes; `givn ise check --since <base>`; both levels.
  - [x] COMMIT: db8b661 -- Batch: branch-update-rebuild-adopt
