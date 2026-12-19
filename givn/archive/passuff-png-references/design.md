# Design: passuff-png-references

## Overview

Convert the durable TUI visual references and their evidence pipeline from SVG
to PNG, matching the Givn 1.1.0 rule that screen references are PNG images for
every declared interface. The change modifies documentation, delta
specifications, and the e2e snapshot harness only; product behavior, layout,
colors, and CLI transcript contracts are unchanged.

## Visual Design Contract

- Interface: tui
- Screens: inbox (observed, watching-nothing, merged, activity-detail, pr-opened, navigation, live, stacked, updated, setup), scope-picker (selected, focus)

### Durable design system

`docs/design/tokens.json` keeps the palette roles, spacing, typography levels,
contrast pairs, motion rule, and required TUI capture sizes `80x24` and
`120x40`. `docs/design/design-system.md` documents the terminal design system,
the component primitives and their states, the capture-size behavior,
accessibility checks, and the PNG visual reference mechanism.

`docs/design/screens/inbox.md` and `docs/design/screens/scope-picker.md` keep
the six required sections (`Hierarchy`, `Layout`, `Overlays`, `Focus and
keymap`, `Motion`, `References`) and embed every canonical PNG reference for
their screens:

- `inbox`: `observed`, `watching-nothing`, `merged`, `activity-detail`,
  `pr-opened`, `navigation`, `live`, `stacked`, `updated`, `setup` at `80x24`
  and `120x40`.
- `scope-picker`: `selected`, `focus` at `80x24` and `120x40`.

The former SVG canonical references are removed from `docs/design/screens/`.

### Visual reference step and evidence path

Every affected `@e2e` scenario ends with:

```gherkin
Then record visual reference "docs/design/screens/<screen>/<screen-capture-size>--<state>.png"
And  record visual reference "docs/design/screens/<screen>/<screen-capture-size>--<state>.png"
```

The step renders the current terminal frame as a PNG image at the declared
capture size and writes it to
`evidence/visual/screens/<screen>/<screen-capture-size>--<state>.png` under the
active change directory. It never writes canonical references under
`docs/design/` during a change; archive promotes the evidence to the canonical
path. Outside an active change, the step compares the rendered PNG bytes with
the canonical reference and fails on a mismatch.

The renderer maps one terminal cell to one pixel of the declared image
dimensions (`80x24` or `120x40`): painted cells use the cell foreground color
(with `DIM` applied), blank cells use their background color or black. The PNG
encoder is deterministic and uses stored deflate blocks with deterministic
CRC32 and Adler32 values, so repeated runs produce identical bytes.

### Component primitives and states

The design system describes the bordered pane (default, focused), data table
(default, selected, empty, filtered), modal overlay (open, scrolled, confirming,
error), key hint footer (default, status), and checkbox list (checked,
unchecked, cursor). Overlay behavior is recorded per screen in the Overlays
section of each screen description.

### Breakpoints, accessibility, and motion

The terminal UI has no CSS breakpoints. `tokens.json` declares the required TUI
capture sizes `80x24` and `120x40`; both are recorded for every declared state.
Contrast pairs cover the text roles on the background; focus is shown by the
`Focus:` label and accent border/title, and key hints stay visible. There is no
animation; `motion.reduced_motion` records the static behavior, and interaction
and keymap rules are asserted by the existing `@e2e` scenarios and documented in
the screen descriptions.

## Use-Case Traceability

Owning use-case ID: none for the format migration itself; the delta extends
seven existing use cases. Ideation source: none. Confirmed Persona IDs:
`multi-account-developer`.

| Use-case contract element | Technical decision | Capability / E2E evidence |
|---|---|---|
| Watch scope changes are visible in the picker and inbox | Record picker states `selected` and `focus`; record inbox `watching-nothing` as PNG | `watch-scope`: Developer toggles a repository in the watch scope; Developer switches the watch scope mode; Developer narrows the focus in the watch scope |
| Activity review states in the TUI | Record inbox `observed`, `activity-detail`, and `pr-opened` as PNG | `activity-inbox`: Developer opens the inbox TUI; Developer opens an activity's details; Developer opens the pull request from an activity |
| TUI navigation and live observation | Record inbox `navigation` and `live` as PNG | `inbox-navigation`: Developer navigates the inbox panes; The inbox shows activity observed while it is open |
| Stacked pull request presentation | Record inbox `stacked` as PNG | `stacked-inbox`: Developer reviews a stacked inbox |
| Merge action result | Record inbox `merged` as PNG | `pull-request-merge`: Developer merges an approved pull request from the inbox |
| Branch update action result | Record inbox `updated` as PNG | `pull-request-branch-update`: Developer updates a behind pull request branch from the inbox |
| First-run setup opens the inbox | Record inbox `setup` as PNG | `initial-setup`: Developer sets up passuff on first run |

## Technology Decisions

| Technology | Version | Resolution |
|---|---|---|
| Rust toolchain | `rust-toolchain.toml` (`1.97.1`) | Existing pinned project toolchain |
| ratatui | `0.30` (`0.30.2` in `Cargo.lock`) | Existing TUI library; `TestBackend` renders the snapshot buffers |
| cucumber-rs | `0.23` | Existing Gherkin runner (`features_runner`) with `.fail_on_skipped()` |
| PNG encoder | internal | Deterministic stored-deflate PNG writer with CRC32 and Adler32; no new dependency |
| Visual references | PNG only | Required by Givn 1.1.0 for every declared visual interface |

No new dependency is added. The snapshot renderer is a small internal module in
`crates/passuff-cli/src/snapshot_png.rs`; the CLI binary writes hidden
`--visual-snapshot-dir` outputs during `--snapshot`, and the e2e harness copies
the requested screen/size file into the change evidence. The hidden flag is
test infrastructure and is not part of the user-facing keymap or command
documentation. The `test-support` feature gates a `PASSUFF_CHECKED_AT` clock
override in `passuff-core`, and e2e children receive a fixed timestamp so the
activity detail evidence is deterministic across runs.

## Decisions

- Rebuild decision: skip
- Rebuild skip reason: The migration changes documentation, delta specifications, and the e2e snapshot harness only; no replaceable source root is rebuilt.
- **PNG only:** Every canonical screen reference, screen description embed, and `record visual reference` target uses `.png`; the former `.svg` files are removed.
- **Capture sizes:** The required TUI sizes remain `80x24` and `120x40`; each declared screen state records both.
- **Pixel mapping:** Each terminal cell maps to one pixel of the declared PNG dimensions, preserving foreground/background color roles at the required image size.
- **Determinism:** The PNG encoder writes fixed chunks and stored deflate blocks; repeated e2e runs produce identical bytes.
- **No behavior change:** The delta modifies only existing `@e2e` scenarios by replacing visual reference steps; assertions and product behavior are unchanged.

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
`GIVN_FEATURES=$PWD/givn/changes/passuff-png-references/specs GIVN_SCENARIO="<title>" PASSUFF_TEST_LEVEL=e2e cargo test -p passuff --features test-support --test features_runner`

## Internal Primitives

| Primitive | Type | Purpose |
|---|---|---|
| `snapshot_png::render` | `fn(&Buffer, u16, u16) -> Vec<u8>` | Convert a rendered ratatui buffer into a deterministic PNG at the declared capture size. |
| `TuiApp::snapshot_png` | method | Render the inbox app into the snapshot buffer at a requested size. |
| `ScopePicker::snapshot_png` | method | Render the scope picker into the snapshot buffer at a requested size. |
| `write_visual_snapshots` | `fn(&Path, &str, impl Fn(u16, u16) -> Vec<u8>)` | Write the `80x24` and `120x40` PNG snapshots for a `--snapshot` invocation. |
| `World::record_visual_reference` | method | Copy the rendered screen/size PNG into the active change evidence or compare it with the canonical reference. |
| `checked_at_now` | `fn() -> String` | Return `PASSUFF_CHECKED_AT` when the `test-support` feature is enabled and the value is RFC 3339, otherwise the wall clock. |

## Strict Mode (mandatory)

- **Mechanism:** `crates/passuff-cli/tests/features_runner.rs` calls
  `.fail_on_skipped()`, and the runner writes a result file that must report
  total > 0 with zero failed and zero skipped.
- **Not-implemented stub for Rust:** `unimplemented!()` or `todo!()`. No step
  body is empty; the existing strict proof remains valid, and the
  `record visual reference` step has a real action and assertion.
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

- **Anticipated interface obstacles and their fix:** the e2e harness runs the
  real `passuff-tui` binary with a hidden snapshot directory; the binary writes
  the rendered `80x24` and `120x40` PNGs from the same in-memory app state as the
  snapshot text, so no second execution or timing-sensitive recomputation is
  needed.

## E2E Smoke Test Infrastructure

- **Interface type:** TUI plus CLI subprocess; TUI scenarios invoke the real
  `passuff-tui` binary with `--snapshot` and key/observe arguments.
- **E2E runner command:** `./scripts/verify.sh --e2e`
  (`verify.e2e_command` in `givn/commands.yaml`).
- **E2E step location:** `crates/passuff-cli/tests/steps/`; the generic
  `visual_reference.rs` holds the single `record visual reference` step, and
  each capability keeps its existing step file.
- **Local test infrastructure:** loopback `wiremock`, fake notification/sound/
  browser executables, temporary config and state directories.
- **E2E framework choice and justification:** cucumber-rs is the existing
  Gherkin runner; it drives the real binaries and enforces strict failure on
  undefined/skipped steps.
- **Interaction Coverage Matrix:** the existing `@e2e` inventory entries are
  unchanged; every modified scenario is an existing entry:

| Inventory entry (capability) | @e2e scenario title | Real interface | Driving mechanism |
|---|---|---|---|
| watch-scope / toggle a repository | Developer toggles a repository in the watch scope | `passuff-tui --snapshot --picker` / `--snapshot` | real binary subprocess |
| watch-scope / switch the watch scope mode | Developer switches the watch scope mode | `passuff-tui --snapshot --picker` | real binary subprocess |
| watch-scope / narrow the focus | Developer narrows the focus in the watch scope | `passuff-tui --snapshot --picker --focus-set` | real binary subprocess |
| activity-inbox / open the inbox in the terminal UI | Developer opens the inbox TUI | `passuff-tui --snapshot --observe` | real binary subprocess |
| activity-inbox / open an activity's detail | Developer opens an activity's details | `passuff-tui --snapshot --keys "enter"` | real binary subprocess |
| activity-inbox / open the pull request from an activity | Developer opens the pull request from an activity | `passuff-tui --snapshot --keys "enter,enter"` | real binary subprocess |
| inbox-navigation / navigate the watched pull requests and activity | Developer navigates the inbox panes | `passuff-tui --snapshot --keys` | real binary subprocess |
| inbox-navigation / leave the inbox open while activity arrives | The inbox shows activity observed while it is open | `passuff-tui --snapshot --observe-for` | real binary subprocess with live wiremock change |
| stacked-inbox / review stacked pull requests | Developer reviews a stacked inbox | `passuff-tui --snapshot` | real binary subprocess |
| pull-request-merge / merge from the inbox | Developer merges an approved pull request from the inbox | `passuff-tui --snapshot --keys "tab,m,y"` | real binary subprocess |
| pull-request-branch-update / update from the inbox | Developer updates a behind pull request branch from the inbox | `passuff-tui --snapshot --keys "tab,u,y"` | real binary subprocess |
| initial-setup / set up passuff on first run | Developer sets up passuff on first run | `passuff setup` + `passuff-tui --snapshot` | real binary subprocesses |

- **Real-interface assertion rule:** existing Then-steps assert the snapshot
  text and process exit status; the visual reference step renders the exact
  snapshot frame as PNG and asserts image header dimensions and byte equality
  outside a change.
- **Real-interface driving rule:** TUI scenarios run the real `passuff-tui`
  binary; no internal TUI stubbing is substituted for the e2e level.
- **E2E test level:** `./scripts/verify.sh --e2e`; the delta contains only
  `@e2e` modified scenarios and executes 12/12.

## Architecture Impact

The change replaces the internal snapshot renderer with a deterministic PNG
writer, updates the durable visual contract documentation and canonical
references to PNG, replaces the 24 former SVG canonical files, and updates the
12 existing `@e2e` scenario reference steps to `.png`. No production behavior,
domain aggregate, state schema, or external adapter changes.

### Component interfaces and Components

| Component interface | Consumer use case | Consumers | Implementing Component today | Split trigger |
|---|---|---|---|---|
| `SnapshotPng` | record PNG visual references for rendered TUI states | `tui_main`, `TuiApp`, `ScopePicker` | `crates/passuff-cli/src/snapshot_png.rs` | a second rendering backend or non-terminal screenshot format is added |
| `TuiApp` | browse the inbox and render terminal frames | `tui_main`, tests | `crates/passuff-cli/src/tui.rs` | inbox view and overlay rendering split into separate components |
| `ScopePicker` | edit watch scope in the terminal | `tui_main`, tests | `crates/passuff-cli/src/scope.rs` | scope persistence or picker interaction gains another consumer |

## Data Model Changes

None in product state or configuration schema. The durable design contract
keeps the existing static `docs/design/tokens.json`; only the reference image
format and the removed SVG canonical files change.

## Open Technical Questions

None. Givn 1.1.0 prescribes PNG only for every declared visual interface, and
the existing capture sizes and screen/state list remain fixed.
