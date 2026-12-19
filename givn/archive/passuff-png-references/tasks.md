# Tasks: passuff-png-references

### Batch: `png-references`

- [x] Setup: confirm the PNG-only visual contract and runner.
  - `user-interfaces: [tui, cli]` remains declared; `docs/design/**` remains retained in `givn/ise.yaml`.
  - Durable contract: `docs/design/tokens.json`, `docs/design/design-system.md`, `docs/design/screens/inbox.md`, `docs/design/screens/scope-picker.md` now embed PNG references.
  - Runner unchanged: `./scripts/verify.sh` and `./scripts/verify.sh --e2e`; strict mode remains enabled in `features_runner.rs`.

- [x] PNG snapshot pipeline.
  - [x] Replace the SVG renderer with `crates/passuff-cli/src/snapshot_png.rs`, a deterministic stored-deflate PNG encoder.
  - [x] Add `snapshot_png` on `TuiApp` and `ScopePicker`.
  - [x] Write `inbox` and `scope-picker` `.png` snapshots at `80x24` and `120x40` from the hidden `--visual-snapshot-dir` snapshot output.
  - [x] Update the e2e harness to read `.png` snapshots and reject non-PNG visual reference targets.
  - [x] Remove the 24 old `.svg` canonical references and update screen descriptions to embed `.png`.

- [x] Scenario: `Developer toggles a repository in the watch scope` (e2e, modified)
  - [x] Record `inbox` `watching-nothing` as PNG at `80x24` and `120x40`.
  - [x] COMMIT: `4382848501151493072ac35a1d1db0e63203c405` -- Batch: `png-references`

- [x] Scenario: `Developer switches the watch scope mode` (e2e, modified)
  - [x] Record `scope-picker` `selected` as PNG at `80x24` and `120x40`.
  - [x] COMMIT: `4382848501151493072ac35a1d1db0e63203c405` -- Batch: `png-references`

- [x] Scenario: `Developer narrows the focus in the watch scope` (e2e, modified)
  - [x] Record `scope-picker` `focus` as PNG at `80x24` and `120x40`.
  - [x] COMMIT: `4382848501151493072ac35a1d1db0e63203c405` -- Batch: `png-references`

- [x] Scenario: `Developer opens the inbox TUI` (e2e, modified)
  - [x] Record `inbox` `observed` as PNG at `80x24` and `120x40`.
  - [x] COMMIT: `4382848501151493072ac35a1d1db0e63203c405` -- Batch: `png-references`

- [x] Scenario: `Developer opens an activity's details` (e2e, modified)
  - [x] Record `inbox` `activity-detail` as PNG at `80x24` and `120x40`.
  - [x] COMMIT: `4382848501151493072ac35a1d1db0e63203c405` -- Batch: `png-references`

- [x] Scenario: `Developer opens the pull request from an activity` (e2e, modified)
  - [x] Record `inbox` `pr-opened` as PNG at `80x24` and `120x40`.
  - [x] COMMIT: `4382848501151493072ac35a1d1db0e63203c405` -- Batch: `png-references`

- [x] Scenario: `Developer navigates the inbox panes` (e2e, modified)
  - [x] Record `inbox` `navigation` as PNG at `80x24` and `120x40`.
  - [x] COMMIT: `4382848501151493072ac35a1d1db0e63203c405` -- Batch: `png-references`

- [x] Scenario: `The inbox shows activity observed while it is open` (e2e, modified)
  - [x] Record `inbox` `live` as PNG at `80x24` and `120x40`.
  - [x] COMMIT: `4382848501151493072ac35a1d1db0e63203c405` -- Batch: `png-references`

- [x] Scenario: `Developer reviews a stacked inbox` (e2e, modified)
  - [x] Record `inbox` `stacked` as PNG at `80x24` and `120x40`.
  - [x] COMMIT: `4382848501151493072ac35a1d1db0e63203c405` -- Batch: `png-references`

- [x] Scenario: `Developer merges an approved pull request from the inbox` (e2e, modified)
  - [x] Record `inbox` `merged` as PNG at `80x24` and `120x40`.
  - [x] COMMIT: `4382848501151493072ac35a1d1db0e63203c405` -- Batch: `png-references`

- [x] Scenario: `Developer updates a behind pull request branch from the inbox` (e2e, modified)
  - [x] Record `inbox` `updated` as PNG at `80x24` and `120x40`.
  - [x] COMMIT: `4382848501151493072ac35a1d1db0e63203c405` -- Batch: `png-references`

- [x] Scenario: `Developer sets up passuff on first run` (e2e, modified)
  - [x] Record `inbox` `setup` as PNG at `80x24` and `120x40`.
  - [x] COMMIT: `4382848501151493072ac35a1d1db0e63203c405` -- Batch: `png-references`

**Done when:** every box checked with the commit; the delta e2e level executes 12/12 with zero failed or skipped; the permanent non-e2e corpus stays green; PNG evidence exists for every declared screen state at both capture sizes.

### Closeout

- [x] Every declared screen state is recorded as a valid PNG at `80x24` and `120x40` and embedded by its screen description.
- [x] Repeated e2e runs produce identical PNG bytes for all 24 evidence files.
- [x] Old SVG canonical references are removed; no SVG reference remains in the durable contract or permanent scenario steps.
- [x] The change records the ISE rebuild skip confirmation in design-review and review.
