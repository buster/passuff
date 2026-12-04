Review kind: self-review
Author: maki (agent, operator-directed)
Reviewer context: maki (agent, operator-directed)

# Design Review: passuff-merge-pull-request

## Ranked questions and answers

| # | Question | Recommended answer | Outcome |
|---|---|---|---|
| 1 | Does the delta contain exactly the merge capability, with the branch update outside? | Yes. The delta has 15 merge scenarios; the branch update is the separate seed. | Accepted. |
| 2 | Is the write channel choice justified? | Yes. GraphQL cannot merge stacks; the asynchronous REST endpoint is required for stacks and is used only there. | Accepted. |
| 3 | Can every Then-step fail in RED? | Yes. The step bodies start as `unimplemented!()`; the assertions name concrete TUI text, request facts, and activity state. | Accepted. |
| 4 | Is the retained component corpus executed? | Yes. `./scripts/verify.sh` runs the non-e2e corpus; `./scripts/verify.sh --e2e` runs the frozen @e2e package. | Accepted. |
| 5 | Is the terminal interface driven for real? | Yes. The e2e scenario runs the real `passuff-tui --snapshot --keys "tab,m,y"` against the loopback fake GitHub. | Accepted. |
| 6 | Does the interaction inventory have one row and one e2e scenario? | Yes. `pull-request-merge` has one entry in the use case and the e2e title matches. | Accepted. |
| 7 | Is the most likely implementation failure mitigated? | Yes. The in-process fake comes first, then the e2e route; the component and e2e levels run separately before the rebuild. | Accepted. |
| 8 | Are the Component interfaces consumer-shaped? | Yes. `PullRequestActions` exposes one merge method; `GitHubWriteGateway` is the external boundary. One implementing component each. | Accepted. |
| 9 | Does the Ise decision have all axes and an execution context? | Yes. `component`, `working-tree`, `adopt`, and `Rebuild execution: fresh context`. The user explicitly requested the fresh subagent. | Accepted. |
| 10 | Does the ADR qualify, and is a cheaper home named? | Yes. The write contract and channel split are durable; the design ledger and chapter 08 were the cheaper-home candidates; the ADR records the lasting choice. | Accepted. |
| 11 | Do the affected arc42 chapters match the design? | Yes. All 12 rows have a reason; the affected chapters were updated; chapter 12 links to the glossary that carries the nine terms. | Accepted. |
| 12 | Is the structural model updated? | Yes. `docs/domain-model.md` adds Pull Request Action, the merge relationships, and the new aggregate fields. | Accepted. |

## Branch walk

- **Scope:** the proposal's merge scope and the delta scenarios agree. The
  branch update is explicitly outside. No extra capability.
- **Tech choices:** the existing Rust crates, the existing GraphQL client, and
  the asynchronous REST merge path for stacks. No new framework or hosted
  dependency.
- **Missing scenarios:** the first scenario now fixes the confirmed head; the
  outside-merge scenario uses the existing state-change scenario; the
  read-only, blocked, no-strategy, no-writer, changed-head, pending-action,
  stack, result, pending-poll, and own-merge outcomes are covered. The stacked
  scenario is longer than 14 steps; the lint advisory is recorded and accepted
  because the stack setup is the scenario's subject.
- **Testability:** strict mode is `.fail_on_skipped()`, the stub pattern is
  `unimplemented!()`, and the single-scenario command is
  `GIVN_SCENARIO="<title>" cargo test -p passuff --features test-support --test features_runner`.
- **Two-test-level runner coverage:** `./scripts/verify.sh` and
  `./scripts/verify.sh --e2e` execute the retained corpus and the delta.
- **E2E fidelity:** the real TUI subprocess and the loopback fake GitHub; the
  primary assertion is the TUI transcript. No HTTP substitution for a terminal
  interface.
- **Interaction Coverage:** one inventory entry, one row in the design matrix,
  one e2e title.
- **Risk:** the fake route and TUI wiring; the mitigation is the in-process
  fake first, the e2e route second.
- **Use-case and Persona context:** `merge-pull-request`, `!`, developer; the
  confirmed `multi-account-developer` persona; no invented persona.
- **Decision ledger:** D1 is the Ise decision; D2 to D6 record the write
  channel, the observed gate, the own-merge marker, the terminal confirmation,
  and the finite result set. The proposal has no unresolved D entries; the seed
  questions are recorded as answered.
- **Component interfaces and Components:** `PullRequestActions` is implemented
  by `ActionService`; `GitHubWriteGateway` by `GitHubApiAdapter`. No consumer
  imports an implementation; the composition root is `tui_main`.
- **Decision timing:** no carried decisions.
- **Ise rebuild decision:** one decision with the three axes and the execution
  value; the configured fresh-context default is not edited.
- **Visual design contract:** terminal, existing `theme.rs`, the confirmation
  overlay and status line; the confirmed persona informs the review.
- **Deferrals:** none.
- **Interface classification:** terminal, not web; no browser driver is
  applicable.
- **ADR qualification:** ADR-0008 is a new record; the cheaper-home check and
  the existing-decision search are recorded in `arc42.md`.
- **Architecture documentation:** the 12-row table is complete; the Yes
  chapters were opened and updated; no ASCII diagrams were introduced.
- **Ubiquitous language:** the nine terms are in `docs/glossary.md`.
- **Structural model:** `docs/domain-model.md` reflects the action boundary,
  the merge relationships, and the aggregate fields.

## Design updates applied

- Added the Interaction Coverage Matrix, Persona Review, Structural Model, and
  Implementation Risk sections to `design.md`.
- Added the `unimplemented!()` stub pattern to the testability section.
- Added the cheaper-home note to `arc42.md`.
- Updated `docs/domain-model.md` for the Pull Request Action responsibility.
- Fixed the delta feature's confirmed-head given and the outside-merge step.
- Ran `givn lint --change passuff-merge-pull-request`: exit 2, advisories only.

DESIGN-REVIEW: PASS
