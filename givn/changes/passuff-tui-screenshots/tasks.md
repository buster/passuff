# Tasks: passuff-tui-screenshots

### Batch: `tui-screenshots`

- [x] Setup: confirm the cell/pixel token mapping and capture environment.
  - `docs/design/tokens.json` declares `80x24` cells -> `800x456` pixels and `120x40` cells -> `1200x760` pixels.
  - Capture environment installed and verified: headless `sway`, `foot`, `grim`, `DejaVu Sans Mono:size=12`.
  - `features_runner`-based verify commands unchanged: `./scripts/verify.sh` and `./scripts/verify.sh --e2e`.

- [x] Screenshot capture pipeline.
  - [x] Add `scripts/tui-screenshot.py`: headless sway with pixman renderer, private `XDG_RUNTIME_DIR`, foot at the requested cell grid, real `passuff-tui` in the alternate screen, window-rect and PNG-dimension checks, `grim` capture, and cleanup.
  - [x] Add hidden `--static-frame` to `passuff-tui`: apply the existing keys/observe/scope setup, enter the alternate screen, render one real ratatui frame through the terminal backend, and hold it for the screenshot.
  - [x] Remove the internal `snapshot_png` module, hidden `--visual-snapshot-dir` output, and buffer-to-PNG methods.
  - [x] Update `World` with `PendingVisualCapture`, config/state backups, per-scenario screenshot cache, cell-to-pixel token resolution, and `scripts/tui-screenshot.py` invocation.

- [x] Scenario: `Developer toggles a repository in the watch scope` (e2e, modified)
  - [x] Capture real `inbox` `watching-nothing` screenshots at `800x456` and `1200x760` pixels.
  - [x] COMMIT: `b12ba82330c66ea7c734e42e28ce7b228cc87368` -- Batch: `tui-screenshots`

- [x] Scenario: `Developer switches the watch scope mode` (e2e, modified)
  - [x] Capture real `scope-picker` `selected` screenshots at `800x456` and `1200x760` pixels.
  - [x] COMMIT: `b12ba82330c66ea7c734e42e28ce7b228cc87368` -- Batch: `tui-screenshots`

- [x] Scenario: `Developer narrows the focus in the watch scope` (e2e, modified)
  - [x] Capture real `scope-picker` `focus` screenshots at `800x456` and `1200x760` pixels.
  - [x] COMMIT: `b12ba82330c66ea7c734e42e28ce7b228cc87368` -- Batch: `tui-screenshots`

- [x] Scenario: `Developer opens the inbox TUI` (e2e, modified)
  - [x] Capture real `inbox` `observed` screenshots at `800x456` and `1200x760` pixels.
  - [x] COMMIT: `b12ba82330c66ea7c734e42e28ce7b228cc87368` -- Batch: `tui-screenshots`

- [x] Scenario: `Developer opens an activity's details` (e2e, modified)
  - [x] Capture real `inbox` `activity-detail` screenshots at `800x456` and `1200x760` pixels.
  - [x] COMMIT: `b12ba82330c66ea7c734e42e28ce7b228cc87368` -- Batch: `tui-screenshots`

- [x] Scenario: `Developer opens the pull request from an activity` (e2e, modified)
  - [x] Capture real `inbox` `pr-opened` screenshots at `800x456` and `1200x760` pixels.
  - [x] COMMIT: `b12ba82330c66ea7c734e42e28ce7b228cc87368` -- Batch: `tui-screenshots`

- [x] Scenario: `Developer navigates the inbox panes` (e2e, modified)
  - [x] Capture real `inbox` `navigation` screenshots at `800x456` and `1200x760` pixels.
  - [x] COMMIT: `b12ba82330c66ea7c734e42e28ce7b228cc87368` -- Batch: `tui-screenshots`

- [x] Scenario: `The inbox shows activity observed while it is open` (e2e, modified)
  - [x] Capture real `inbox` `live` screenshots at `800x456` and `1200x760` pixels.
  - [x] COMMIT: `b12ba82330c66ea7c734e42e28ce7b228cc87368` -- Batch: `tui-screenshots`

- [x] Scenario: `Developer reviews a stacked inbox` (e2e, modified)
  - [x] Capture real `inbox` `stacked` screenshots at `800x456` and `1200x760` pixels.
  - [x] COMMIT: `b12ba82330c66ea7c734e42e28ce7b228cc87368` -- Batch: `tui-screenshots`

- [x] Scenario: `Developer merges an approved pull request from the inbox` (e2e, modified)
  - [x] Capture real `inbox` `merged` screenshots at `800x456` and `1200x760` pixels.
  - [x] COMMIT: `b12ba82330c66ea7c734e42e28ce7b228cc87368` -- Batch: `tui-screenshots`

- [x] Scenario: `Developer updates a behind pull request branch from the inbox` (e2e, modified)
  - [x] Capture real `inbox` `updated` screenshots at `800x456` and `1200x760` pixels.
  - [x] COMMIT: `b12ba82330c66ea7c734e42e28ce7b228cc87368` -- Batch: `tui-screenshots`

- [x] Scenario: `Developer sets up passuff on first run` (e2e, modified)
  - [x] Capture real `inbox` `setup` screenshots at `800x456` and `1200x760` pixels.
  - [x] COMMIT: `b12ba82330c66ea7c734e42e28ce7b228cc87368` -- Batch: `tui-screenshots`

**Done when:** every box checked with the commit; the delta e2e level executes 12/12 with zero failed or skipped; the permanent non-e2e corpus stays green; every declared screen state has real terminal screenshots at both declared pixel sizes.

### Closeout

- [x] Every declared screen state is captured as a real `foot`/`sway`/`grim` screenshot at `800x456` and `1200x760` pixels.
- [x] Repeated e2e runs produce identical PNG bytes for all 24 evidence files.
- [x] No internal PNG encoder remains; `scripts/tui-screenshot.py` is the only capture path.
- [x] The change records the ISE rebuild skip confirmation in design-review and review.
