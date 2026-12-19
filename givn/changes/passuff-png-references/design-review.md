Review kind: self-review
Author: maki (agent, operator-directed)
Reviewer context: maki (agent, operator-directed)

# Design Review: passuff-png-references

Rebuild skip confirmed: The migration changes documentation, delta specifications, and the e2e snapshot harness only; no replaceable source root is rebuilt.

## Ranked questions and answers

| # | Question | Recommended answer | Outcome |
|---|---|---|---|
| 1 | Does the scope convert only the reference format, with product behavior unchanged? | Yes. The 12 existing TUI `@e2e` scenarios replace their `.svg` reference targets with `.png`; assertions, keymaps, layout, and CLI transcript contracts stay unchanged. | Accepted. |
| 2 | Does the durable visual contract follow Givn 1.1.0 PNG-only rules? | Yes. `docs/design/screens/inbox.md` and `scope-picker.md` embed `.png` references; old `.svg` canonical files are removed; `tokens.json` keeps the required `80x24` and `120x40` sizes. | Accepted. |
| 3 | Can the snapshot pipeline produce valid deterministic PNGs without a new dependency? | Yes. The internal PNG writer emits signature, IHDR, stored-deflate IDAT, CRC32, Adler32, and IEND with fixed bytes; two renders of the same frame are byte-identical. | Accepted. |
| 4 | Do the PNG dimensions match the declared capture sizes? | Yes. The renderer uses the requested `80x24` and `120x40` dimensions directly in the IHDR; one terminal cell maps to one pixel. | Accepted. |
| 5 | Are the affected screens and states complete? | Yes. `inbox` has 10 states and `scope-picker` has 2 states; every state has one `.png` step target at each declared size. | Accepted. |
| 6 | Does the step definition use a single generic phrase and real interface? | Yes. `visual_reference.rs` binds `record visual reference "<path>"`; the e2e harness runs the real `passuff-tui` binary and supplies the PNG rendered from that same process state. | Accepted. |
| 7 | Does the runner execute both test levels and the retained corpus? | Yes. The delta contains only `@e2e` modified scenarios and runs through `./scripts/verify.sh --e2e`; archive verifies the merged permanent non-e2e and e2e corpora plus coverage. | Accepted. |
| 8 | Are static gates satisfied? | Yes. Capability routing records `EXTEND` for all seven capabilities; the `docs/design/**` keep entry remains; ISE rebuild is skipped with matching confirmations. | Accepted. |
| 9 | Is the most likely implementation risk covered? | Yes. The step verifies PNG byte equality against canonical references outside a change and rejects non-PNG targets; the deterministic clock keeps activity-detail evidence stable. | Accepted. |
| 10 | Are the component boundaries and data model unchanged? | Yes. `snapshot_png` is an internal helper behind the existing `TuiApp` and `ScopePicker`; no persisted state, configuration schema, or external adapter changes. | Accepted. |

## Required branches

- **Scope:** format-only migration of the existing visual contract and evidence.
- **Tech choices:** internal deterministic PNG encoder; no new dependency.
- **Missing scenarios:** all 12 affected TUI `@e2e` scenarios are represented;
  no new screens or states are added.
- **Testability:** real TUI frames render to PNG with validated headers and
  dimensions; the single-scenario command is recorded in `design.md`.
- **Two-test-level runner coverage:** `./scripts/verify.sh` covers the retained
  non-e2e corpus and `./scripts/verify.sh --e2e` covers the `@e2e` corpus.
- **E2E fidelity:** existing scenarios continue to drive the real binaries; no
  assertion was weakened or removed.
- **Interaction Coverage:** existing inventory entries retain their matching
  `@e2e` scenarios; only the visual reference target extension changes.
- **Risk:** nondeterministic PNG bytes would break post-archive comparison; the
  fixed encoder and fixed test clock mitigate it.
- **Use-case and Persona context:** the seven affected use cases retain their
  contracts; the confirmed Persona is `multi-account-developer`.
- **Decision ledger:** no proposal question IDs remain open; the PNG format,
  pixel mapping, and rebuild skip are recorded in `design.md`.
- **Component interfaces and Components:** no new external adapter or
  component boundary; the PNG encoder has one internal responsibility.
- **Decision timing:** all choices are settled by Givn 1.1.0 and the existing
  project; none are carried.

DESIGN-REVIEW: PASS
