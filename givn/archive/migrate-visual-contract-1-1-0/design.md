# Design: migrate-visual-contract-1-1-0

## Overview

Move the project from the legacy visual path to the Givn 1.1.0 declared visual
contract. The project declares both terminal interfaces (`tui` and `cli`), keeps
the CLI transcript contract, and establishes the durable TUI visual contract for
the inbox and watch scope picker. Existing `@e2e` scenarios that render a TUI
screen record deterministic SVG references at the two required TUI capture
sizes (`80x24` and `120x40`).

## Visual Design Contract

- Interface: tui
- Screens: inbox (observed, watching-nothing, merged, activity-detail, pr-opened, navigation, live, stacked, updated, setup), scope-picker (selected, focus)

### Durable design system

`docs/design/tokens.json` records the palette roles, spacing scale, typography
levels, contrast pairs, motion rule, and the two declared TUI screen capture
sizes. `docs/design/design-system.md` defines the terminal design system, the
component primitives and their states, the capture-size behavior, accessibility
checks, and the visual reference mechanism.

The screen descriptions live at `docs/design/screens/inbox.md` and
`docs/design/screens/scope-picker.md`. Each carries the six required sections:
`Hierarchy`, `Layout`, `Overlays`, `Focus and keymap`, `Motion`, and
`References`. The References sections embed every canonical reference for their
screen:

- `inbox`: `observed`, `watching-nothing`, `merged`, `activity-detail`,
  `pr-opened`, `navigation`, `live`, `stacked`, `updated`, `setup` at `80x24`
  and `120x40`.
- `scope-picker`: `selected`, `focus` at `80x24` and `120x40`.

### Visual reference step and evidence path

Every affected `@e2e` scenario ends with:

```gherkin
Then record visual reference "docs/design/screens/<screen>/<screen-capture-size>--<state>.svg"
And  record visual reference "docs/design/screens/<screen>/<screen-capture-size>--<state>.svg"
```

The step renders the current terminal frame at the exact declared capture size
through the same ratatui rendering path as the product. During a change it
writes the SVG to
`evidence/visual/screens/<screen>/<screen-capture-size>--<state>.svg` under the
active change directory. It never writes canonical references under
`docs/design/` during a change; archive promotes the evidence to the canonical
path. Outside an active change, the step compares the rendered bytes with the
canonical reference and fails on a mismatch.

The rendered frames are static and deterministic: the snapshot path does not
advance the fetching spinner, and no timestamp or animation is embedded. Assets
are SVG because the declared interface is `tui`.

### Component primitives and states

The design system describes the bordered pane (default, focused), data table
(default, selected, empty, filtered), modal overlay (open, scrolled, confirming,
error), key hint footer (default, status), and checkbox list (checked,
unchecked, cursor). Overlay behavior is recorded per screen in the Overlays
section of each screen description.

### Breakpoints, accessibility, and motion

The terminal UI has no CSS breakpoints. `tokens.json` declares the required TUI
capture sizes `80x24` and `120x40`; both are recorded for every declared state.
Contrast pairs in `tokens.json` cover the text roles on the background; focus
is shown by the `Focus:` label and accent border/title, and key hints stay
visible. There is no animation; `motion.reduced_motion` records the static
behavior, and interaction and keymap rules are asserted by the existing `@e2e`
scenarios and documented in the screen descriptions.

## Use-Case Traceability

Owning use-case ID: none for the migration itself; the delta extends seven
existing use cases. Ideation source: none. Confirmed Persona IDs:
`multi-account-developer`.

| Use-case contract element | Technical decision | Capability / E2E evidence |
|---|---|---|
| Watch scope changes are visible in the picker and inbox | Record picker states `selected` and `focus`; record inbox `watching-nothing` | `watch-scope`: Developer toggles a repository in the watch scope; Developer switches the watch scope mode; Developer narrows the focus in the watch scope |
| Activity review states in the TUI | Record inbox `observed`, `activity-detail`, and `pr-opened` | `activity-inbox`: Developer opens the inbox TUI; Developer opens an activity's details; Developer opens the pull request from an activity |
| TUI navigation and live observation | Record inbox `navigation` and `live` | `inbox-navigation`: Developer navigates the inbox panes; The inbox shows activity observed while it is open |
| Stacked pull request presentation | Record inbox `stacked` | `stacked-inbox`: Developer reviews a stacked inbox |
| Merge action result | Record inbox `merged` | `pull-request-merge`: Developer merges an approved pull request from the inbox |
| Branch update action result | Record inbox `updated` | `pull-request-branch-update`: Developer updates a behind pull request branch from the inbox |
| First-run setup opens the inbox | Record inbox `setup` | `initial-setup`: Developer sets up passuff on first run |

## Technology Decisions

| Technology | Version | Resolution |
|---|---|---|
| Rust toolchain | `rust-toolchain.toml` (`1.97.1`) | Existing pinned project toolchain |
| ratatui | `0.30` (`0.30.2` in `Cargo.lock`) | Existing TUI library; `TestBackend` renders the snapshot buffers |
| cucumber-rs | `0.23` | Existing Gherkin runner (`features_runner`) with `.fail_on_skipped()` |
| SVG visual references | n/a | Required extension for the declared `tui` interface by Givn 1.1.0 |

No new dependency is added. The snapshot renderer is a small internal module in
`crates/passuff-cli/src/snapshot_svg.rs`; the CLI binary writes hidden
`--visual-snapshot-dir` outputs during `--snapshot`, and the e2e harness copies
the requested screen/size file into the change evidence. The hidden flag is
test infrastructure and is not part of the user-facing keymap or command
documentation. The `test-support` feature gates a `PASSUFF_CHECKED_AT` clock
override in `passuff-core`, and e2e children receive a fixed timestamp so the
activity detail evidence is deterministic across runs.

## Decisions

- Rebuild decision: skip
- Rebuild skip reason: The migration changes documentation, delta specifications, and the e2e snapshot harness only; no replaceable source root is rebuilt.
- **Durable structure:** `user-interfaces: [tui, cli]` preserves both external terminal interfaces; the visual contract applies to `tui`, while CLI scenarios keep the transcript contract.
- **Capture sizes:** `tokens.json` declares only the two required TUI sizes `80x24` and `120x40`; every declared screen state records both.
- **Evidence path:** The change evidence path is `evidence/visual/screens/<screen>/<size>--<state>.svg`; archive promotion writes the same bytes to `docs/design/screens/<screen>/<size>--<state>.svg`.
- **Determinism:** SVG snapshots use the actual TUI buffer at the requested capture size with a fixed cell grid and static state; a second run produces identical bytes.
- **No behavior change:** The delta modifies only existing `@e2e` scenarios by appending visual reference steps; assertions and product behavior are unchanged.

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
`GIVN_FEATURES=$PWD/givn/changes/migrate-visual-contract-1-1-0/specs GIVN_SCENARIO="<title>" PASSUFF_TEST_LEVEL=e2e cargo test -p passuff --features test-support --test features_runner`

## Internal Primitives

| Primitive | Type | Purpose |
|---|---|---|
| `snapshot_svg::render` | `fn(&Buffer, u16, u16) -> String` | Convert a rendered ratatui buffer into a deterministic SVG at the declared capture size. |
| `TuiApp::snapshot_svg` | method | Render the inbox app into the snapshot buffer at a requested size. |
| `ScopePicker::snapshot_svg` | method | Render the scope picker into the snapshot buffer at a requested size. |
| `write_visual_snapshots` | `fn(&Path, &str, impl Fn(u16, u16) -> String)` | Write the `80x24` and `120x40` SVG snapshots for a `--snapshot` invocation. |
| `World::record_visual_reference` | method | Copy the rendered screen/size SVG into the active change evidence or compare it with the canonical reference. |
| `checked_at_now` | `fn() -> String` | Return `PASSUFF_CHECKED_AT` when the `test-support` feature is enabled and the value is RFC 3339, otherwise the wall clock. |

## Strict Mode (mandatory)

- **Mechanism:** `crates/passuff-cli/tests/features_runner.rs` calls
  `.fail_on_skipped()`, and the runner writes a result file that must report
  total > 0 with zero failed and zero skipped.
- **Not-implemented stub for Rust:** `unimplemented!()` or `todo!()`. No step
  body is empty; the existing strict proof remains valid, and the new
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
  the rendered `80x24` and `120x40` SVGs from the same in-memory app state as
  the snapshot text, so no second execution or timing-sensitive recomputation
  is needed.

## E2E Smoke Test Infrastructure

- **Interface type:** TUI plus CLI subprocess; TUI scenarios invoke the real
  `passuff-tui` binary with `--snapshot` and key/observe arguments.
- **E2E runner command:** `./scripts/verify.sh --e2e`
  (`verify.e2e_command` in `givn/commands.yaml`).
- **E2E step location:** `crates/passuff-cli/tests/steps/`; the new
  `visual_reference.rs` holds the single generic `record visual reference`
  step, and each capability keeps its existing step file.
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
  text and process exit status; the new visual reference step renders the exact
  snapshot frame and asserts image header dimensions and byte equality outside
  a change.
- **Real-interface driving rule:** TUI scenarios run the real `passuff-tui`
  binary; no internal TUI stubbing is substituted for the e2e level.
- **E2E test level:** `./scripts/verify.sh --e2e`; the delta contains only
  `@e2e` modified scenarios and executes 12/12.

## Architecture Impact

The migration adds documentation under `docs/design/`, updates the givn
configuration (user interface declaration and retention), adds delta scenario
steps, and adds a small snapshot SVG renderer plus a hidden snapshot output
option to the TUI binary. The existing TUI, inbox, and CLI components are not
restructured; no domain aggregate, state schema, or external adapter changes.

### Component interfaces and Components

| Component interface | Consumer use case | Consumers | Implementing Component today | Split trigger |
|---|---|---|---|---|
| `SnapshotSvg` | record visual references for rendered TUI states | `tui_main`, `TuiApp`, `ScopePicker` | `crates/passuff-cli/src/snapshot_svg.rs` | a second rendering backend or non-terminal screenshot format is added |
| `TuiApp` | browse the inbox and render terminal frames | `tui_main`, tests | `crates/passuff-cli/src/tui.rs` | inbox view and overlay rendering split into separate components |
| `ScopePicker` | edit watch scope in the terminal | `tui_main`, tests | `crates/passuff-cli/src/scope.rs` | scope persistence or picker interaction gains another consumer |

## Data Model Changes

None. No persisted state schema, configuration schema, or domain entity
changes. `docs/design/tokens.json` is a static design-token document; the
existing state version remains 3. The givn configuration gains the
`user-interfaces: [tui, cli]` declaration, and `givn/ise.yaml` retains
`docs/design/**`.

## Open Technical Questions

None. The interface declaration, capture sizes, screen/state list, and
deterministic evidence mechanism are fixed by the Givn 1.1.0 visual contract
and the existing TUI screens.
