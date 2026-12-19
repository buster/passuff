Review kind: self-review
Author: maki (agent, operator-directed)
Reviewer context: maki (agent, operator-directed)

# Design Review: passuff-tui-screenshots

Rebuild skip confirmed: The change replaces the visual evidence capture harness and its test-only static frame flag; no replaceable source root is rebuilt.

## Ranked questions and answers

| # | Question | Recommended answer | Outcome |
|---|---|---|---|
| 1 | Does the change replace the fake PNG encoder with a real screenshot pipeline? | Yes. `scripts/tui-screenshot.py` runs headless sway, displays the real `passuff-tui` in `foot`, and captures the compositor output with `grim`; the buffer-to-PNG module is removed. | Accepted. |
| 2 | Are cell grids and pixel dimensions correctly separated per Givn 1.1.0? | Yes. `tokens.json` declares `80x24` cells -> `800x456` pixels and `120x40` cells -> `1200x760` pixels; paths keep the cell grid key while PNG IHDR dimensions match pixels. | Accepted. |
| 3 | Does the capture show the same final state as the scenario assertions? | Yes. Each TUI step stores its CLI arguments and pre-step config/state backups; the record step restores them and runs the same keys/observe/scope setup through the real interactive renderer with `--static-frame`. | Accepted. |
| 4 | Is the screenshot deterministic across runs? | Yes. Static frame skips observation/spinner updates, `PASSUFF_CHECKED_AT` fixes the observed time, font/size/output size are fixed, and two consecutive delta e2e runs produced identical PNG hashes. | Accepted. |
| 5 | Do the screenshot dimensions match what Givn validates? | Yes. The script verifies the sway window rect and captured PNG IHDR equal `800x456` or `1200x760`; a mismatch fails the test. | Accepted. |
| 6 | Are all affected screens and states still covered? | Yes. `inbox` has 10 states and `scope-picker` has 2; every state records both cell-grid sizes. | Accepted. |
| 7 | Does the step definition stay single and generic? | Yes. `visual_reference.rs` binds `record visual reference "<path>"`; the harness resolves the token cell-to-pixel mapping and invokes the capture script. | Accepted. |
| 8 | Are the test levels and archive gates covered? | Yes. The delta contains only `@e2e` modified scenarios; archive verifies merged non-e2e/e2e corpora and coverage. | Accepted. |
| 9 | Is the likely environment risk handled? | Yes. A missing tool, foot exit, missing window, or wrong window pixel size fails loudly with a clear message instead of producing a wrong reference. | Accepted. |
| 10 | Are component boundaries and product data unchanged? | Yes. `--static-frame` is a hidden test-only path through existing `TuiApp`/`ScopePicker` rendering; no product state or configuration schema changes. | Accepted. |

## Required branches

- **Scope:** real screenshot capture replacement only.
- **Tech choices:** installed sway/foot/grim and Python stdlib capture script; no new Rust dependency.
- **Missing scenarios:** all 12 TUI `@e2e` scenarios are represented; no new screens or states.
- **Testability:** PNG header/dimension validation, script failure propagation, and byte comparison against canonical references.
- **Two-test-level runner coverage:** `./scripts/verify.sh` and `./scripts/verify.sh --e2e` remain the runners.
- **E2E fidelity:** real `passuff-tui` binary rendered inside a real terminal emulator; no internal rendering substitute for the screenshot.
- **Interaction Coverage:** existing inventory entries retain their matching `@e2e` scenarios.
- **Risk:** nondeterministic rendering would break byte comparison; fixed static frame, clock, font, and display size mitigate it.
- **Use-case and Persona context:** the seven affected use cases retain their contracts; the confirmed Persona is `multi-account-developer`.
- **Decision ledger:** no proposal question IDs remain open; cell/pixel mapping, static frame, and rebuild skip are recorded in `design.md`.
- **Component interfaces and Components:** `TuiScreenshot` has one script implementation; no new external product adapter.
- **Decision timing:** all choices are settled by Givn 1.1.0 and the existing environment; none are carried.

DESIGN-REVIEW: PASS
