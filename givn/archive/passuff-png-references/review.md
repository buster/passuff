Review kind: self-review
Author: maki (agent, operator-directed)
Reviewer context: maki (agent, operator-directed)

# Review: passuff-png-references

PERSONAS: multi-account-developer
README-IMPACT: none
Rebuild skip confirmed: The migration changes documentation, delta specifications, and the e2e snapshot harness only; no replaceable source root is rebuilt.

## Implementation evidence check

- **Empty step bodies:** none. `crates/passuff-cli/tests/steps/visual_reference.rs`
  calls `World::record_visual_reference`, which reads the rendered PNG, copies
  it to change evidence during a change, or asserts byte equality with the
  canonical reference outside a change.
- **Strict mode:** `features_runner.rs` uses `.fail_on_skipped()`; the e2e delta
  run reported `total 12, passed 12, failed 0, skipped 0`.
- **Components promised by `design.md`:** `snapshot_png::render`,
  `TuiApp::snapshot_png`, `ScopePicker::snapshot_png`, `write_visual_snapshots`,
  and `World::record_visual_reference` exist and are wired into the real
  `passuff-tui` binary and the harness.
- **E2E interface:** all 12 modified scenarios run the real `passuff-tui` binary
  (and real `passuff setup` where applicable) against the existing loopback
  fakes; the visual step consumes the PNG rendered by that same process state.
- **Commit cross-check:** all 12 scenario tasks record commit
  `4382848501151493072ac35a1d1db0e63203c405` with batch label `png-references`.
- **Determinism:** two consecutive e2e delta runs produced identical SHA-256
  hashes for all 24 screen evidence PNGs; the `test-support` clock override
  keeps the activity detail timestamp fixed.
- **PNG validation:** all 24 evidence files have a valid PNG signature and IHDR
  with exactly `80x24` or `120x40` dimensions, matching the declared capture
  size.
- **Interaction inventory:** unchanged from the seven owning use cases; each
  modified scenario keeps its existing normalized action and changes the visual
  reference target extension to PNG.

## Visual review

The recorded change evidence covers every declared screen and state at both
declared capture sizes:

| Screen | States recorded | Capture sizes |
|---|---|---|
| `inbox` | `observed`, `watching-nothing`, `merged`, `activity-detail`, `pr-opened`, `navigation`, `live`, `stacked`, `updated`, `setup` | `80x24`, `120x40` |
| `scope-picker` | `selected`, `focus` | `80x24`, `120x40` |

- **Contract check:** each PNG has the exact declared dimensions and maps each
  terminal cell to one pixel using the recorded foreground/background roles, so
  pane borders, titles, selection markers, overlays, and key hints are visible;
  no SVG reference remains and no canonical PNG was written under
  `docs/design/` during the change.
- **Persona finding:** `multi-account-developer` can reach their inbox goal in
  the recorded references: account and scope color blocks, watched pull request
  and activity regions, focus/selection highlights, and picker rows are
  represented by the contract palette. Outcome: pass.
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

No finding remains. The PNG-only conversion preserves product behavior and
produces deterministic evidence at both required capture sizes.

REVIEW: PASS
