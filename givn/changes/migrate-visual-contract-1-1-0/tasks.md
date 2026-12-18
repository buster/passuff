# Tasks: migrate-visual-contract-1-1-0

### Batch: `visual-contract-migration`

- [x] Setup: confirm the declared visual contract and runner.
  - `user-interfaces: [tui, cli]` in `givn/config.yaml`; `docs/design/**` retained in `givn/ise.yaml`.
  - Durable contract: `docs/design/tokens.json`, `docs/design/design-system.md`, `docs/design/screens/inbox.md`, `docs/design/screens/scope-picker.md`.
  - Runner unchanged: `./scripts/verify.sh` and `./scripts/verify.sh --e2e`; strict mode remains enabled in `features_runner.rs`.

- [x] Snapshot evidence pipeline.
  - [x] Add deterministic SVG rendering for a ratatui buffer in `crates/passuff-cli/src/snapshot_svg.rs`.
  - [x] Add `snapshot_svg` on `TuiApp` and `ScopePicker`.
  - [x] Add hidden `--visual-snapshot-dir` output for `passuff-tui --snapshot`, writing `inbox`/`scope-picker` SVGs at `80x24` and `120x40`.
  - [x] Pass the hidden snapshot directory from the e2e harness and add `crates/passuff-cli/tests/steps/visual_reference.rs`.
  - [x] Record change evidence under `evidence/visual/screens/` during a change; compare bytes with the canonical reference outside a change.

- [x] Scenario: `Developer toggles a repository in the watch scope` (e2e, modified)
  - [x] Record `inbox` `watching-nothing` at `80x24` and `120x40`.
  - [x] COMMIT: `1f4ff6f7d9f9f4c0b912335714a33d66fd368471` -- Batch: `visual-contract-migration`

- [x] Scenario: `Developer switches the watch scope mode` (e2e, modified)
  - [x] Record `scope-picker` `selected` at `80x24` and `120x40`.
  - [x] COMMIT: `1f4ff6f7d9f9f4c0b912335714a33d66fd368471` -- Batch: `visual-contract-migration`

- [x] Scenario: `Developer narrows the focus in the watch scope` (e2e, modified)
  - [x] Record `scope-picker` `focus` at `80x24` and `120x40`.
  - [x] COMMIT: `1f4ff6f7d9f9f4c0b912335714a33d66fd368471` -- Batch: `visual-contract-migration`

- [x] Scenario: `Developer opens the inbox TUI` (e2e, modified)
  - [x] Record `inbox` `observed` at `80x24` and `120x40`.
  - [x] COMMIT: `1f4ff6f7d9f9f4c0b912335714a33d66fd368471` -- Batch: `visual-contract-migration`

- [x] Scenario: `Developer opens an activity's details` (e2e, modified)
  - [x] Record `inbox` `activity-detail` at `80x24` and `120x40`.
  - [x] COMMIT: `1f4ff6f7d9f9f4c0b912335714a33d66fd368471` -- Batch: `visual-contract-migration`

- [x] Scenario: `Developer opens the pull request from an activity` (e2e, modified)
  - [x] Record `inbox` `pr-opened` at `80x24` and `120x40`.
  - [x] COMMIT: `1f4ff6f7d9f9f4c0b912335714a33d66fd368471` -- Batch: `visual-contract-migration`

- [x] Scenario: `Developer navigates the inbox panes` (e2e, modified)
  - [x] Record `inbox` `navigation` at `80x24` and `120x40`.
  - [x] COMMIT: `1f4ff6f7d9f9f4c0b912335714a33d66fd368471` -- Batch: `visual-contract-migration`

- [x] Scenario: `The inbox shows activity observed while it is open` (e2e, modified)
  - [x] Record `inbox` `live` at `80x24` and `120x40`.
  - [x] COMMIT: `1f4ff6f7d9f9f4c0b912335714a33d66fd368471` -- Batch: `visual-contract-migration`

- [x] Scenario: `Developer reviews a stacked inbox` (e2e, modified)
  - [x] Record `inbox` `stacked` at `80x24` and `120x40`.
  - [x] COMMIT: `1f4ff6f7d9f9f4c0b912335714a33d66fd368471` -- Batch: `visual-contract-migration`

- [x] Scenario: `Developer merges an approved pull request from the inbox` (e2e, modified)
  - [x] Record `inbox` `merged` at `80x24` and `120x40`.
  - [x] COMMIT: `1f4ff6f7d9f9f4c0b912335714a33d66fd368471` -- Batch: `visual-contract-migration`

- [x] Scenario: `Developer updates a behind pull request branch from the inbox` (e2e, modified)
  - [x] Record `inbox` `updated` at `80x24` and `120x40`.
  - [x] COMMIT: `1f4ff6f7d9f9f4c0b912335714a33d66fd368471` -- Batch: `visual-contract-migration`

- [x] Scenario: `Developer sets up passuff on first run` (e2e, modified)
  - [x] Record `inbox` `setup` at `80x24` and `120x40`.
  - [x] COMMIT: `1f4ff6f7d9f9f4c0b912335714a33d66fd368471` -- Batch: `visual-contract-migration`

**Done when:** every box checked with the commit; the delta e2e level executes 12/12 with zero failed or skipped; the permanent non-e2e corpus stays green; evidence files exist for every declared screen state at both capture sizes.

### Closeout

- [x] Every declared screen state is recorded at `80x24` and `120x40` and embedded by its screen description.
- [x] The rendered evidence is deterministic across repeated e2e runs and matches its declared dimensions.
- [x] The migration change records the ISE rebuild skip confirmation in design-review and review.
