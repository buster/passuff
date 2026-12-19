# Design: passuff-tui-screenshots

## Overview

Replace the in-memory PNG encoder with a real terminal screenshot pipeline. The
e2e harness captures the real `passuff-tui` application rendered inside a `foot`
terminal on a headless `sway` Wayland compositor and records the compositor
output with `grim`. The durable visual contract keeps the same screens, states,
and canonical reference paths while declaring the cell-grid to pixel-size
mapping required by Givn 1.1.0.

## Visual Design Contract

- Interface: tui
- Screens: inbox (observed, watching-nothing, merged, activity-detail, pr-opened, navigation, live, stacked, updated, setup), scope-picker (selected, focus)

### Durable design system

`docs/design/tokens.json` keeps the palette roles, spacing, typography levels,
contrast pairs, and motion rule, and declares the TUI capture pairs:

- `{ "cells": "80x24", "pixels": "800x456" }`
- `{ "cells": "120x40", "pixels": "1200x760" }`

`docs/design/design-system.md` documents the terminal design system, the
component primitives and their states, the capture-grid and pixel behavior,
accessibility checks, and the real terminal screenshot mechanism.

`docs/design/screens/inbox.md` and `docs/design/screens/scope-picker.md` keep
the six required sections (`Hierarchy`, `Layout`, `Overlays`, `Focus and
keymap`, `Motion`, `References`) and embed every canonical PNG reference for
their screens:

- `inbox`: `observed`, `watching-nothing`, `merged`, `activity-detail`,
  `pr-opened`, `navigation`, `live`, `stacked`, `updated`, `setup` at `80x24`
  and `120x40` cell grids.
- `scope-picker`: `selected`, `focus` at `80x24` and `120x40` cell grids.

### Visual reference step and evidence path

Every affected `@e2e` scenario ends with the explicit steps:

```gherkin
Then record visual reference "docs/design/screens/<screen>/80x24--<state>.png"
And  record visual reference "docs/design/screens/<screen>/120x40--<state>.png"
```

The canonical path key is the terminal cell grid; the PNG image dimensions are
the declared pixel size mapped from that grid (`800x456` for `80x24`,
`1200x760` for `120x40`). During a change the capture writes to
`evidence/visual/screens/<screen>/<cells>--<state>.png`. It never writes
canonical references under `docs/design/` during a change; archive promotes the
evidence to the canonical path. Outside an active change, the step compares the
fresh screenshot bytes with the canonical reference and fails on a mismatch.

### Screenshot capture mechanism

`scripts/tui-screenshot.py` owns the virtual display session:

1. Start `sway` with `WLR_BACKENDS=headless`, `WLR_RENDERER=pixman`,
   `WLR_LIBINPUT_NO_DEVICES=1`, a private `XDG_RUNTIME_DIR`, and a headless
   output sized to the declared pixel dimensions. The config disables borders
   and floats the terminal at `0,0` with no border.
2. Start `foot` with `--app-id=passuff-shot`, `--window-size-chars` set to the
   declared cell grid, `DejaVu Sans Mono:size=12`, and `TERM=xterm-256color` in
   the terminal. Verify the sway window rect equals the declared pixel size.
3. Run the real `passuff-tui` binary with `--static-frame` so it enters the
   alternate screen and draws exactly one static TUI frame, matching the
   existing snapshot state path but through the real terminal renderer.
4. Wait for the frame, capture the compositor output with `grim`, verify the
   PNG IHDR dimensions against the declared pixel size, and terminate the
   compositor and terminal.

The e2e harness stores a `PendingVisualCapture` for each TUI step (config,
state backups, user CLI args, wait time) and only runs the screenshot script
when the `record visual reference` step requests a screen/size. Before each
capture it restores the pre-step config and state, and it caches the rendered
PNG per screen/size inside the scenario. The hidden `--static-frame` flag is
test infrastructure; it does not generate PNG output and does not change normal
interactive behavior.

### Component primitives, breakpoints, accessibility, and motion

The design system describes the bordered pane (default, focused), data table
(default, selected, empty, filtered), modal overlay (open, scrolled, confirming,
error), key hint footer (default, status), and checkbox list (checked,
unchecked, cursor). Overlay behavior is recorded per screen in the Overlays
section of each screen description.

The terminal UI has no CSS breakpoints. `80x24` and `120x40` remain the required
terminal grids and map to the declared screenshot pixel sizes; both are
recorded for every declared state. Contrast pairs cover the text roles on the
background; focus is shown by the `Focus:` label and accent border/title, and
key hints stay visible. There is no animation; `motion.reduced_motion` records
the static behavior, and interaction and keymap rules are asserted by the
existing `@e2e` scenarios and documented in the screen descriptions. The static
frame path skips the observation/spinner loop, so captured frames contain no
animation or countdown.

## Use-Case Traceability

Owning use-case ID: none for the capture migration itself; the delta extends
seven existing use cases. Ideation source: none. Confirmed Persona IDs:
`multi-account-developer`.

| Use-case contract element | Technical decision | Capability / E2E evidence |
|---|---|---|
| Watch scope changes are visible in the picker and inbox | Capture real `foot` screenshots for picker states `selected`/`focus` and inbox `watching-nothing` | `watch-scope`: Developer toggles a repository in the watch scope; Developer switches the watch scope mode; Developer narrows the focus in the watch scope |
| Activity review states in the TUI | Capture real screenshots for inbox `observed`, `activity-detail`, and `pr-opened` | `activity-inbox`: Developer opens the inbox TUI; Developer opens an activity's details; Developer opens the pull request from an activity |
| TUI navigation and live observation | Capture real screenshots for inbox `navigation` and `live` | `inbox-navigation`: Developer navigates the inbox panes; The inbox shows activity observed while it is open |
| Stacked pull request presentation | Capture real screenshot for inbox `stacked` | `stacked-inbox`: Developer reviews a stacked inbox |
| Merge action result | Capture real screenshot for inbox `merged` | `pull-request-merge`: Developer merges an approved pull request from the inbox |
| Branch update action result | Capture real screenshot for inbox `updated` | `pull-request-branch-update`: Developer updates a behind pull request branch from the inbox |
| First-run setup opens the inbox | Capture real screenshot for inbox `setup` | `initial-setup`: Developer sets up passuff on first run |

## Technology Decisions

| Technology | Version | Resolution |
|---|---|---|
| Rust toolchain | `rust-toolchain.toml` (`1.97.1`) | Existing pinned project toolchain |
| ratatui | `0.30` (`0.30.2` in `Cargo.lock`) | Existing TUI library; normal interactive renderer used for the static frame |
| cucumber-rs | `0.23` | Existing Gherkin runner (`features_runner`) with `.fail_on_skipped()` |
| headless Wayland compositor | `sway` 1.10.1 | Installed test environment; `WLR_BACKENDS=headless`, pixman renderer |
| terminal emulator | `foot` 1.21.0 | Installed; renders the real TUI at the requested cell grid with `DejaVu Sans Mono:size=12` |
| screenshot tool | `grim` 1.4.0 | Installed; captures the headless compositor output as PNG |
| capture harness | Python 3 standard library | `scripts/tui-screenshot.py`; no new Rust dependency |

The existing `PASSUFF_CHECKED_AT` test-support clock remains, so observed
activity timestamps are fixed and screenshots are reproducible. No production
PNG encoder remains.

## Decisions

- Rebuild decision: skip
- Rebuild skip reason: The change replaces the visual evidence capture harness and its test-only static frame flag; no replaceable source root is rebuilt.
- **Cell and pixel sizes:** `80x24` cells map to `800x456` pixels and `120x40` cells map to `1200x760` pixels, measured from `foot` with `DejaVu Sans Mono:size=12`.
- **Real terminal capture:** The screenshot is taken by `grim` from a headless `sway` output containing the real `foot` terminal running the real `passuff-tui` binary, not by encoding the in-memory buffer.
- **Static frame:** The hidden `--static-frame` flag applies the same CLI keys/observe/scope setup as `--snapshot`, enters the alternate screen, draws one frame through `CrosstermBackend`/`ratatui`, and waits without the observation/spinner loop.
- **State isolation:** Each capture restores the pre-step config and state backups before launching the terminal session, so merge/update/observe actions replay from the same state as the text snapshot run.
- **Determinism:** Fixed clock, static frame, fixed font/size, fixed headless output size, and fixed sway/foot configuration produce byte-identical PNGs across runs.

## Step Definitions

| Capability | Step definition file | Permanent merge target |
|---|---|---|
| watch-scope | `crates/passuff-cli/tests/steps/watch_scope.rs` | same |
| pull-request-merge | `crates/passuff-cli/tests/steps/merge_pull_request.rs` | same |
| activity-inbox | `crates/passuff-cli/tests/steps/activity_inbox_tui.rs` | same |
| inbox-navigation | `crates/passuff-cli/tests/steps/inbox_navigation.rs` | same |
| stacked-inbox | `crates/passuff-cli/tests/steps/stacked_inbox.rs` | same |
| initial-setup | `crates/passuff-cli/tests/steps/setup.rs` | same |
| pull-request-branch-update | `crates/passuff-cli/tests/steps/branch_update.rs` | same |
| visual-reference | `crates/passuff-cli/tests/steps/visual_reference.rs` | same |

Test runner command (from `verify.command` in `givn/commands.yaml`):
`./scripts/verify.sh`

Single-scenario run command:
`GIVN_FEATURES=$PWD/givn/changes/passuff-tui-screenshots/specs GIVN_SCENARIO="<title>" PASSUFF_TEST_LEVEL=e2e cargo test -p passuff --features test-support --test features_runner`

## Internal Primitives

| Primitive | Type | Purpose |
|---|---|---|
| `PendingVisualCapture` | `struct` | Stores the pre-step config/state backups, screen name, replay CLI args, and screenshot wait time for a TUI step. |
| `World::begin_visual_capture` | method | Capture the pre-step backups and reset the per-scenario screenshot cache when a TUI e2e step runs. |
| `World::record_visual_reference` | method | Resolve the cell grid to its declared pixel size, restore backups, run the screenshot script, cache the result, and write evidence or compare canonical bytes. |
| `scripts/tui-screenshot.py` | script | Start headless `sway`, run `foot` with the real `passuff-tui --static-frame`, verify window/pixel dimensions, and capture with `grim`. |
| `--static-frame` | hidden CLI flag | Render one real terminal frame through the normal ratatui/crossterm path and hold it for the screenshot; no PNG encoding. |
| `checked_at_now` | `fn() -> String` | Return `PASSUFF_CHECKED_AT` when the `test-support` feature is enabled and the value is RFC 3339, otherwise the wall clock. |

## Strict Mode (mandatory)

- **Mechanism:** `crates/passuff-cli/tests/features_runner.rs` calls
  `.fail_on_skipped()`, and the runner writes a result file that must report
  total > 0 with zero failed and zero skipped.
- **Not-implemented stub for Rust:** `unimplemented!()` or `todo!()`. No step
  body is empty; `record visual reference` invokes the capture script and
  asserts success and canonical byte equality outside a change.
- **Single-scenario command:** as recorded above; focused runs set
  `GIVN_FEATURES` to the delta directory and `PASSUFF_TEST_LEVEL=e2e`.

## Local Runnability & Digital Twins (mandatory)

- **Local run command:** `./scripts/verify.sh` for the non-e2e level and
  `./scripts/verify.sh --e2e` for the e2e level.
- **Isolated network:** the e2e harness uses an in-process `wiremock` server on
  loopback; no external service is assumed.
- **Digital twin per external dependency:**

| External dependency | Digital twin (fake/stub/emulator) | Runs where |
|---|---|---|
| GitHub GraphQL API | `wiremock` server in `crates/passuff-cli/tests/support/e2e.rs` | test process loopback |
| Desktop notifications | fake D-Bus service / `RecordingDelivery` | test process |
| Sound player | fake `paplay` script on `PATH` | test temp dir |
| Browser opener | fake `xdg-open` script on `PATH` | test temp dir |
| Wayland display and terminal | headless `sway` + `foot` in a private runtime dir | `scripts/tui-screenshot.py` per capture |

- **Anticipated interface obstacles and their fix:** `foot` computes its window
  size from the font cell metrics. The script verifies the sway window rect
  equals the declared pixel size before capturing, so a font or terminal change
  fails loudly instead of producing wrong-sized evidence. The static frame flag
  avoids observation/spinner timing nondeterminism.

## E2E Smoke Test Infrastructure

- **Interface type:** TUI plus CLI subprocess; TUI scenarios invoke the real
  `passuff-tui` binary, and screenshot capture displays it in the real `foot`
  terminal on headless Wayland.
- **E2E runner command:** `./scripts/verify.sh --e2e`
  (`verify.e2e_command` in `givn/commands.yaml`).
- **E2E step location:** `crates/passuff-cli/tests/steps/`; the generic
  `visual_reference.rs` holds the single `record visual reference` step, and
  each capability keeps its existing step file.
- **Local test infrastructure:** loopback `wiremock`, fake notification/sound/
  browser executables, temporary config and state directories, headless sway,
  foot, grim.
- **E2E framework choice and justification:** cucumber-rs is the existing
  Gherkin runner; it drives the real binaries and enforces strict failure on
  undefined/skipped steps.
- **Interaction Coverage Matrix:** the existing `@e2e` inventory entries are
  unchanged; every modified scenario is an existing entry:

| Inventory entry (capability) | @e2e scenario title | Real interface | Driving mechanism |
|---|---|---|---|
| watch-scope / toggle a repository | Developer toggles a repository in the watch scope | `passuff-tui --snapshot --picker` / `--snapshot` | real binary subprocess, real terminal screenshot |
| watch-scope / switch the watch scope mode | Developer switches the watch scope mode | `passuff-tui --snapshot --picker` | real binary subprocess, real terminal screenshot |
| watch-scope / narrow the focus | Developer narrows the focus in the watch scope | `passuff-tui --snapshot --picker --focus-set` | real binary subprocess, real terminal screenshot |
| activity-inbox / open the inbox in the terminal UI | Developer opens the inbox TUI | `passuff-tui --snapshot --observe` | real binary subprocess, real terminal screenshot |
| activity-inbox / open an activity's detail | Developer opens an activity's details | `passuff-tui --snapshot --keys "enter"` | real binary subprocess, real terminal screenshot |
| activity-inbox / open the pull request from an activity | Developer opens the pull request from an activity | `passuff-tui --snapshot --keys "enter,enter"` | real binary subprocess, real terminal screenshot |
| inbox-navigation / navigate the watched pull requests and activity | Developer navigates the inbox panes | `passuff-tui --snapshot --keys` | real binary subprocess, real terminal screenshot |
| inbox-navigation / leave the inbox open while activity arrives | The inbox shows activity observed while it is open | `passuff-tui --snapshot --observe-for` | real binary subprocess, real terminal screenshot |
| stacked-inbox / review stacked pull requests | Developer reviews a stacked inbox | `passuff-tui --snapshot` | real binary subprocess, real terminal screenshot |
| pull-request-merge / merge from the inbox | Developer merges an approved pull request from the inbox | `passuff-tui --snapshot --keys "tab,m,y"` | real binary subprocess, real terminal screenshot |
| pull-request-branch-update / update from the inbox | Developer updates a behind pull request branch from the inbox | `passuff-tui --snapshot --keys "tab,u,y"` | real binary subprocess, real terminal screenshot |
| initial-setup / set up passuff on first run | Developer sets up passuff on first run | `passuff setup` + `passuff-tui --snapshot` | real binary subprocesses, real terminal screenshot |

- **Real-interface assertion rule:** existing Then-steps assert the snapshot
  text and process exit status; the visual reference step captures the real
  terminal output and verifies PNG dimensions and canonical byte equality
  outside a change.
- **Real-interface driving rule:** TUI scenarios run the real `passuff-tui`
  binary inside the real terminal emulator; no internal TUI stubbing is
  substituted for the e2e level.
- **E2E test level:** `./scripts/verify.sh --e2e`; the delta contains only
  `@e2e` modified scenarios and executes 12/12.

## Architecture Impact

The change removes the internal buffer-to-PNG module (`snapshot_png.rs`) and
the hidden `--visual-snapshot-dir` output, adds the hidden `--static-frame`
terminal render path to `tui_main.rs`, adds the screenshot harness script, and
replaces the e2e snapshot-buffer plumbing with real screenshot capture. It
updates the TUI token declaration and design-system text. No domain aggregate,
persisted state schema, or external adapter changes.

### Component interfaces and Components

| Component interface | Consumer use case | Consumers | Implementing Component today | Split trigger |
|---|---|---|---|---|
| `TuiScreenshot` | record visual references for rendered TUI states | `World::record_visual_reference` | `scripts/tui-screenshot.py` | a second display backend or capture format is added |
| `TuiApp` | browse the inbox and render terminal frames | `tui_main`, tests | `crates/passuff-cli/src/tui.rs` | inbox view and overlay rendering split into separate components |
| `ScopePicker` | edit watch scope in the terminal | `tui_main`, tests | `crates/passuff-cli/src/scope.rs` | scope persistence or picker interaction gains another consumer |

## Data Model Changes

No product state or configuration schema changes. `docs/design/tokens.json`
changes the TUI `screen_capture_sizes` entries from strings to cell/pixel
objects: `{ "cells": "80x24", "pixels": "800x456" }` and
`{ "cells": "120x40", "pixels": "1200x760" }`.

## Open Technical Questions

None. Givn 1.1.0 prescribes PNG-only pixel screenshots and the cell-grid to
pixel-size mapping; the existing screens, states, and capture grids remain
fixed.
