Review kind: self-review
Author: maki (agent, operator-directed)
Reviewer context: maki (agent, operator-directed)

# Design Review: migrate-visual-contract-1-1-0

Rebuild skip confirmed: The migration changes documentation, delta specifications, and the e2e snapshot harness only; no replaceable source root is rebuilt.

## Ranked questions and answers

| # | Question | Recommended answer | Outcome |
|---|---|---|---|
| 1 | Does the scope cover exactly the prepared visual migration change, with product behavior unchanged? | Yes. The change declares `user-interfaces: [tui, cli]`, adds the durable `docs/design/` contract, appends visual reference steps to the 12 existing TUI `@e2e` scenarios, and retains the existing assertions and CLI transcript contract. | Accepted. |
| 2 | Is `tui` the right Visual Design Contract interface for this change? | Yes. Every recorded screen is a full-screen terminal TUI surface; `cli` remains declared for the subprocess transcript interfaces, and the screen capture sizes are the required TUI sizes `80x24` and `120x40`. | Accepted. |
| 3 | Are the affected screens and states complete for the scenarios recording evidence? | Yes. `inbox` covers the 10 observed inbox states and `scope-picker` covers the two picker states; every declared state has one step target at each declared size. | Accepted. |
| 4 | Is the durable visual structure complete without leaking canonical files during the change? | Yes. `docs/design/tokens.json`, `docs/design/design-system.md`, and both screen descriptions exist; the screen descriptions embed the canonical paths, while the delta steps allow them as pending targets and the evidence lives under the change directory until archive promotion. | Accepted. |
| 5 | Can the evidence be deterministic and match the declared dimensions? | Yes. The real ratatui buffer is rendered at `80x24` and `120x40` through the existing TUI render path, and SVG width/height carry those exact dimensions. A repeated e2e run produced identical evidence hashes. | Accepted. |
| 6 | Does the step definition use a single generic phrase and real interface? | Yes. `crates/passuff-cli/tests/steps/visual_reference.rs` binds `record visual reference "<path>"`; the e2e harness runs the real `passuff-tui` binary and passes a hidden snapshot directory containing the rendered frames. | Accepted. |
| 7 | Does the runner execute the retained corpus and both test levels? | Yes. The delta contains only `@e2e` modified scenarios and runs through `./scripts/verify.sh --e2e`; the archive gate runs the merged permanent non-e2e and e2e corpora. | Accepted. |
| 8 | Are the static gates satisfied? | Yes. Capability routing records `EXTEND` for all seven capabilities; the `docs/design/**` keep entry retains the durable contract; the ISE rebuild is skipped with a matching confirmation because no replaceable source is rebuilt. | Accepted. |
| 9 | Is the most likely implementation risk covered? | Yes. The binary writes the SVG from the same in-memory app state as the text snapshot, avoiding a second execution; byte comparison outside an active change catches drift from canonical references. | Accepted. |
| 10 | Are the component boundaries and data model unchanged? | Yes. The snapshot renderer is an internal helper behind the existing `TuiApp` and `ScopePicker`; no persisted state, configuration schema, or external adapter changes. | Accepted. |

## Required branches

- **Scope:** exactly the prepared visual contract migration; no product behavior
  change.
- **Tech choices:** reuse ratatui and cucumber-rs; no new dependency; SVG fits
  the declared `tui` interface.
- **Missing scenarios:** all 12 affected TUI `@e2e` scenarios are represented;
  CLI scenarios keep the transcript contract and need no visual reference.
- **Testability:** the step renders a real frame; evidence dimensions and bytes
  are machine-checked; the single-scenario command is recorded in `design.md`.
- **Two-test-level runner coverage:** `./scripts/verify.sh` covers the retained
  non-e2e corpus and `./scripts/verify.sh --e2e` covers the `@e2e` corpus.
- **E2E fidelity:** existing scenarios continue to drive the real binaries; no
  assertion was weakened or removed.
- **Interaction Coverage:** existing inventory entries retain their matching
  `@e2e` scenarios; the change adds visual evidence steps only.
- **Risk:** nondeterminism would break byte comparison; the static snapshot
  path and repeated-run hash check mitigate it.
- **Use-case and Persona context:** the seven affected use cases retain their
  contracts; the confirmed Persona is `multi-account-developer`.
- **Decision ledger:** no proposal question IDs remain open; the ISE skip,
  interface declaration, capture sizes, and evidence path are recorded in
  `design.md`.
- **Component interfaces and Components:** no new external adapter or
  component boundary; the internal snapshot helper has one responsibility.
- **Decision timing:** all choices are settled by the Givn 1.1.0 contract and
  the existing project; none are carried.

DESIGN-REVIEW: PASS
