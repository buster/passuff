Review kind: self-review
Author: maki (agent, operator-directed)
Reviewer context: maki (agent, operator-directed)

# Design Review: passuff-update-pull-request-branch

## Ranked questions and answers

| # | Question | Recommended answer | Outcome |
|---|---|---|---|
| 1 | Does the delta contain exactly the branch update capability, with merge and stacks outside? | Yes. The delta has the branch update scenarios; merge is the archived change and stack scope does not apply. | Accepted. |
| 2 | Is the GraphQL mutation the right write channel? | Yes. `updatePullRequestBranch` carries `expectedHeadOid` and both update methods; the REST route has no confirmed-head pin in the chosen contract, and a local rebase needs a checkout and conflict surface passuff does not have. | Accepted. |
| 3 | Are the refusal, failure, and restart scenarios complete? | Yes. Open, behind, pending, acting-account, head, conflict, post-overlay close/behind change, and restart reconciliation each have a scenario. | Accepted. |
| 4 | Can every Then-step fail in RED? | Yes. The step bodies start as `unimplemented!()`; the assertions name concrete TUI text, request facts, persisted head, and activity state. | Accepted. |
| 5 | Does the design name strict mode and a single-scenario command? | Yes. `features_runner.rs` uses `.fail_on_skipped()`, the stub pattern is `unimplemented!()`, and the command is `GIVN_FEATURES=$PWD/givn/changes GIVN_SCENARIO="<title>" PASSUFF_TEST_LEVEL=non_e2e cargo test -p passuff --features test-support --test features_runner`. | Accepted. |
| 6 | Does the runner execute the retained component corpus, not only the delta or unit tests? | Yes. `./scripts/verify.sh` runs the retained non-e2e corpus and the delta; `./scripts/verify.sh --e2e` runs the frozen `@e2e` package. | Accepted. |
| 7 | Is the terminal interface driven for real? | Yes. The e2e scenario runs the real `passuff-tui --snapshot --keys "tab,u,y"` against the loopback fake GitHub. | Accepted. |
| 8 | Does the interaction inventory have one row and one e2e scenario? | Yes. `pull-request-branch-update` has one entry in the use case and the e2e title matches. | Accepted. |
| 9 | Is the most likely implementation failure mitigated? | Yes. The in-process fake and gateway mutation come first, then the overlay and the classifier carry; the component and e2e levels run separately before the rebuild. | Accepted. |
| 10 | Are the Component interfaces consumer-shaped? | Yes. `PullRequestActions` exposes `merge` and `update_branch`; `GitHubWriteGateway` is the external write boundary. One implementing component each. | Accepted. |
| 11 | Does the Ise decision have all axes and an execution context? | Yes. `component`, `working-tree`, `adopt`, and `Rebuild execution: fresh context`; the configured fresh-context default is not edited. | Accepted. |
| 12 | Does the ADR qualify, and is a cheaper home named? | Yes. ADR-0008 owns the write path; the branch update is a refinement of the same decision, so `AMEND_ADR` is correct. The design ledger and chapter 08 were the cheaper-home candidates. | Accepted. |
| 13 | Do the affected arc42 chapters match the design? | Yes. All 12 rows have a reason; chapters 01-06, 08-11 and ADR-0008 were updated; chapter 12 links to the glossary. | Accepted. |
| 14 | Is the structural model updated? | Yes. `docs/domain-model.md` adds the branch update relationship, the aggregate field, and the read-model field; the Mermaid diagram was rendered and inspected. | Accepted. |
| 15 | Is the glossary current? | Yes. `Branch update method` and `Branch update result` were added; the existing `Branch update` term matches the two methods. | Accepted. |
| 16 | Does the state version stay 3 safely? | Yes. Every new field is optional with a default, and the new pending variant appears only in new states; a version-3 state written by the merge change still loads. | Accepted. |
| 17 | Is the no-notification rule preserved? | Yes. The head change is not activity; the new scenario runs the next check and asserts no notification. | Accepted. |
| 18 | Is the visual contract complete for a terminal interface? | Yes. Terminal at 100x30, existing theme tokens, the update overlay, the status line, keyboard-only interaction, and the e2e transcript as evidence. | Accepted. |
| 19 | Are any mandatory checks deferred? | No. Both test levels, the coverage gate, the visual review, and the Ise check remain mandatory. | Accepted. |

## Branch walk

- **Scope:** the proposal's branch update scope and the delta scenarios agree. Merge, stacks, local git, and conflict resolution are outside.
- **Tech choices:** the existing Rust crates, the existing GraphQL client, and one synchronous mutation. No new dependency or framework.
- **Missing scenarios:** the method outline covers both methods; the read-only, no-writer, changed-head, pending, post-overlay close, post-overlay merge-state, failure, restart, and silent-head outcomes are covered. The long-scenario lint advisories are recorded and accepted because the two-account setup is the scenario's subject.
- **Testability:** strict mode, `unimplemented!()` stubs, and the single-scenario command are named in the design.
- **Two-test-level runner coverage:** `./scripts/verify.sh` and `./scripts/verify.sh --e2e` execute the retained corpus and the delta.
- **E2E fidelity:** the real TUI subprocess and the loopback fake GitHub; the primary assertion is the TUI transcript. No HTTP substitution for a terminal interface.
- **Interaction Coverage:** one inventory entry, one row in the design matrix, one e2e title.
- **Risk:** the GraphQL mutation shape, the overlay key handling, and the classifier dropping the persisted result; the mitigation is the fake and gateway first, then the overlay, then the carry-forward.
- **Use-case and Persona context:** `update-pull-request-branch`, `!`, developer; the confirmed `multi-account-developer` persona; no invented persona.
- **Decision ledger:** D1 is the Ise decision; D2 (seed Q2) is the mutation mapping; D3 (seed Q3) is the acting account and gate; D4 (seed Q5) is the terminal confirmation; D5 (seed Q5, R5, R11) is the shared pending action and restart; D6 (seed Q5) is the finite result; D7 is the silent head change. The proposal has no unresolved D entries; the seed questions are recorded as answered.
- **Component interfaces and Components:** `PullRequestActions` is implemented by `ActionService`; `GitHubWriteGateway` by `GitHubApiAdapter`. No consumer imports an implementation; the composition root is `tui_main`.
- **Decision timing:** no carried decisions.
- **Ise rebuild decision:** one decision with the three axes and the execution value; the configured default is not edited.
- **Visual design contract:** terminal, existing `theme.rs`, the update overlay and status line; the confirmed persona informs the review.
- **Deferrals:** none.
- **Interface classification:** terminal, not web; no browser driver is applicable.
- **ADR qualification:** ADR-0008 is amended as the same write-path decision; the qualification and the existing-decision search are recorded in `arc42.md`.
- **Architecture documentation:** the 12-row table is complete; the Yes chapters were opened and updated; no ASCII diagrams were introduced.
- **Ubiquitous language:** `Branch update method` and `Branch update result` are in `docs/glossary.md`; the existing terms are used consistently.
- **Structural model:** `docs/domain-model.md` reflects the branch update relationship, the aggregate field, and the read-model field; the Mermaid diagram was rendered and inspected at `/tmp/domain-1.png`.

## Design updates applied

- Added the branch update restart extension and R11 to the use case and the delta feature.
- Updated `docs/glossary.md` with `Branch update method` and `Branch update result`.
- Updated `docs/domain-model.md` with the branch update responsibility, aggregate field, and relationships.
- Rendered the domain model Mermaid diagram with mermaid-cli and inspected it; the branch update edge labels are legible.
- Added the Interaction Coverage Matrix, Persona Review, Structural Model, Implementation Risk, and Visual Design Contract sections to `design.md`.
- Ran `givn lint --change passuff-update-pull-request-branch`: exit 2, `@wip` and long-scenario advisories only.

DESIGN-REVIEW: PASS
