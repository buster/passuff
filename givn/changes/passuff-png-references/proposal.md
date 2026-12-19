# Proposal: passuff-png-references

## Release note

The terminal inbox and watch scope picker record their visual references as PNG images at both required terminal capture sizes.

## Use-Case Context

- Use-case ID: none (maintenance change across existing TUI capabilities)
- Ideation topic: none
- Seed path: none
- Confirmed Personas: `multi-account-developer`

## Review Context

- Review kind: self-review
- Reason: this is a documentation and test-evidence format migration across existing scenarios; product behavior and public contracts remain unchanged.

## Problem / Opportunity

Givn 1.1.0 now accepts only PNG screen references for declared visual interfaces and refuses SVG references. The current durable visual contract, canonical references, permanent `@e2e` steps, and snapshot harness still use SVG, so `givn lint` reports blocking visual-contract findings and future visual changes cannot pass Givn review or archive.

## Proposed Solution

- The durable visual contract under `docs/design/` embeds and points to PNG references at the existing capture sizes `80x24` and `120x40`.
- The 12 existing TUI `@e2e` scenarios record PNG visual references instead of SVG references; their assertions and user-visible behavior stay unchanged.
- Canonical references under `docs/design/screens/` are PNG images with the declared dimensions; old SVG canonical references are removed.
- CLI scenarios keep their transcript contract.

## Capability Routing

| Proposed capability | Decision | Rationale |
|---|---|---|
| watch-scope | EXTEND watch-scope | The existing delta scenarios change only the visual reference format for the existing picker and inbox states. |
| pull-request-merge | EXTEND pull-request-merge | The existing inbox merge scenario changes only the visual reference format for the merged inbox state. |
| activity-inbox | EXTEND activity-inbox | The existing TUI scenarios change only the visual reference format for observed inbox, detail, and closed-popup states. |
| inbox-navigation | EXTEND inbox-navigation | The existing TUI scenarios change only the visual reference format for navigation and live observation. |
| stacked-inbox | EXTEND stacked-inbox | The existing stacked inbox scenario changes only the visual reference format for stack labels. |
| initial-setup | EXTEND initial-setup | The existing first-run scenario changes only the visual reference format for the opened inbox. |
| pull-request-branch-update | EXTEND pull-request-branch-update | The existing inbox branch-update scenario changes only the visual reference format for the updated status state. |

## Out of Scope

- Changing TUI layout, colors, keybindings, overlays, or any product behavior.
- Changing the declared `user-interfaces` or the CLI transcript contract.
- Adding new screens, states, or capture sizes.
- Rewriting historical archived changes.

## Open Questions

None.
