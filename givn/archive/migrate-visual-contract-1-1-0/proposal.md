# Proposal: migrate-visual-contract-1-1-0

## Release note

The terminal inbox and watch scope picker carry reviewed visual references at both required terminal capture sizes.

## Use-Case Context

- Use-case ID: `migrate-visual-contract`
- Confirmed Personas: `multi-account-developer`
- Review kind: self-review

## Problem / Opportunity

Givn 1.1.0 rejects the legacy visual path. This project must leave it through this normal visual migration change. The prepared scaffold records only the migration metadata, this proposal, and the config lock.

## Proposed Solution

1. Declare the project's `user-interfaces` in `givn/config.yaml` (`web`, `tui`, `cli`, or `none`).
2. For `web` or `tui`, add `docs/design/tokens.json`, `docs/design/design-system.md`, and screen descriptions under `docs/design/screens/` for the project's real screens and states.
3. Add `record visual reference` steps to the project's existing `@e2e` scenarios for every affected screen state and screen capture size, run the project harness, and record change evidence under `evidence/visual/screens/`.
4. Complete the normal design, review, approval, and archive flow; archive promotes the approved evidence to canonical screen references.

A `none` or `cli` migration needs no screen references; a plain CLI project keeps its transcript contract.

## Scope and Task Derivation

This change is a scaffold, not a completed plan. You must derive tasks from the actual project files, screens, `@e2e` scenarios, and configuration. Keep the work project-specific: do not invent tokens, screen descriptions, canonical references, project specifications, or verification evidence.

There is no `Baseline references:` grammar, no import command, and no migration-only evidence rule. Old screenshots under `evidence/visual/<scenario-slug>/` are historical only and are never imported as canonical references.

## Out of Scope

- Importing legacy screenshots or accepting migration-only visual evidence.
- Restoring acceptance of the legacy visual path.
- Rewriting `givn/ise.yaml` or inventing missing design content.

## Capability Routing

| Proposed capability | Decision | Rationale |
|---|---|---|
| watch-scope | EXTEND watch-scope | The existing scenario adds the visual reference step for its rendered picker and inbox states. |
| pull-request-merge | EXTEND pull-request-merge | The existing inbox merge scenario adds the visual reference step for the merged inbox state. |
| activity-inbox | EXTEND activity-inbox | The existing TUI scenarios add visual reference steps for the observed inbox, activity detail, and closed-popup states. |
| inbox-navigation | EXTEND inbox-navigation | The existing TUI scenarios add visual reference steps for navigation focus and live observation. |
| stacked-inbox | EXTEND stacked-inbox | The existing stacked inbox scenario adds visual reference steps for the stack labels. |
| initial-setup | EXTEND initial-setup | The existing first-run scenario adds visual reference steps for the opened inbox after setup. |
| pull-request-branch-update | EXTEND pull-request-branch-update | The existing inbox update scenario adds visual reference steps for the updated status state. |
