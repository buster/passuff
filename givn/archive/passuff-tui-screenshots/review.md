Review kind: self-review
Author: maki (agent, operator-directed)
Reviewer context: maki (agent, operator-directed)

# Review: passuff-tui-screenshots

PERSONAS: multi-account-developer
README-IMPACT: none
Rebuild skip confirmed: The change replaces the visual evidence capture harness and its test-only static frame flag; no replaceable source root is rebuilt.

## Implementation evidence check

- **Empty step bodies:** none. `crates/passuff-cli/tests/steps/visual_reference.rs`
  calls `World::record_visual_reference`, which resolves the token cell/pixel
  mapping, restores pre-step config/state, runs `scripts/tui-screenshot.py`,
  and writes evidence or asserts canonical byte equality.
- **Strict mode:** `features_runner.rs` uses `.fail_on_skipped()`; the e2e delta
  run reported `total 12, passed 12, failed 0, skipped 0`.
- **Components promised by `design.md`:** `PendingVisualCapture`,
  `World::begin_visual_capture`, `World::record_visual_reference`,
  `scripts/tui-screenshot.py`, and hidden `--static-frame` exist; the old
  `snapshot_png.rs` module and `--visual-snapshot-dir` output were removed.
- **E2E interface:** all 12 modified scenarios drive the real `passuff-tui`
  binary; the visual step displays it in the real `foot` terminal on headless
  `sway` and captures the compositor output with `grim`.
- **Commit cross-check:** all 12 scenario tasks record commit
  `b12ba82330c66ea7c734e42e28ce7b228cc87368` with batch label `tui-screenshots`.
- **Determinism:** two consecutive e2e delta runs produced identical SHA-256
  hashes for all 24 screen evidence PNGs; the static frame path skips the
  observation/spinner loop and `PASSUFF_CHECKED_AT` fixes the fetched time.
- **PNG validation:** all 24 evidence files are valid PNGs with dimensions
  `800x456` for `80x24` cells and `1200x760` for `120x40` cells, matching the
  declared pixel sizes in `docs/design/tokens.json`.
- **Interaction inventory:** unchanged from the seven owning use cases; each
  modified scenario keeps its existing normalized action.

## Visual review

The recorded change evidence covers every declared screen and state at both
declared cell grids and pixel sizes:

| Screen | States recorded | Cell grids | PNG pixels |
|---|---|---|---|
| `inbox` | `observed`, `watching-nothing`, `merged`, `activity-detail`, `pr-opened`, `navigation`, `live`, `stacked`, `updated`, `setup` | `80x24`, `120x40` | `800x456`, `1200x760` |
| `scope-picker` | `selected`, `focus` | `80x24`, `120x40` | `800x456`, `1200x760` |

- **Contract check:** the screenshots show the real terminal-rendered UI with
  DejaVu Sans Mono text, palette colors, pane borders, focus markers, overlays,
  and key hints. No internal buffer-to-PNG encoder remains and no canonical file
  is written under `docs/design/` during the change.
- **Persona finding:** `multi-account-developer` can reach their inbox goal in
  the recorded screenshots: account and watch scope are readable in the header,
  watched pull requests and activity rows show focus/selection, the activity
  detail popup shows event context and key hints, and the scope picker shows
  mode, focus, and repository checkboxes. Outcome: pass.
- **Findings:** none. No pixel-level or coordinate finding is recorded.

VISUAL-REVIEW: PASS

## Overlap dispositions

| Scenario A | Scenario B | Disposition | Reason |
|---|---|---|---|
| Developer merges an approved pull request from the inbox | Developer sets up passuff on first run | boundary | Merge confirmation and setup-to-inbox are distinct actions with distinct state. |
| Developer merges an approved pull request from the inbox | Developer updates a behind pull request branch from the inbox | boundary | Merge and branch update are distinct write actions with different overlays and results. |
| Developer opens the inbox TUI | Developer navigates the inbox panes | boundary | Opening the inbox observes activity; navigation changes pane focus and selection. |
| Developer opens the inbox TUI | The inbox shows activity observed while it is open | boundary | Opening the inbox uses a pre-recorded observation; the live scenario observes while open. |
| Developer navigates the inbox panes | The inbox shows activity observed while it is open | boundary | Navigation changes focus; live observation appends activity. |
| Developer sets up passuff on first run | Developer updates a behind pull request branch from the inbox | boundary | First-run setup and branch update are unrelated user actions. |

## Split-or-keep

| Scenario | Decision | Reason |
|---|---|---|
| Developer toggles a repository in the watch scope | keep | The select, inbox visibility, deselect, and retention sequence is one watch-scope behavior; splitting would duplicate setup. |
| Developer switches the watch scope mode | keep | All-mode and selected-mode transitions with the picker assertions are one mode behavior. |
| Developer opens an activity's details | keep | Detail opening, context assertions, and hint visibility belong to one overlay state. |
| Developer reviews a stacked inbox | keep | Stack ordering, positions, and activity grouping evidence are one stacked-inbox presentation check. |

## Findings

No finding remains. The real screenshot pipeline preserves product behavior
and produces deterministic evidence at both required cell and pixel sizes.

REVIEW: PASS
