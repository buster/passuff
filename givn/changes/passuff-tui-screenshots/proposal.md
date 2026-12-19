# Proposal: passuff-tui-screenshots

## Release note

The terminal inbox and watch scope picker visual references are captured as real screenshots from a headless Wayland terminal.

## Use-Case Context

- Use-case ID: none (maintenance change across existing TUI capabilities)
- Ideation topic: none
- Seed path: none
- Confirmed Personas: `multi-account-developer`

## Review Context

- Review kind: self-review
- Reason: this replaces the visual evidence capture harness and test-only static frame path across existing scenarios; product behavior and public contracts stay unchanged.

## Problem / Opportunity

The previous TUI reference pipeline rendered PNG bytes directly from the in-memory terminal buffer. That is not a screenshot of a terminal. Givn now distinguishes TUI cell-grid sizes (`80x24`, `120x40`) from screenshot pixel sizes, so the project needs real terminal screenshots of the rendered TUI at declared pixel dimensions (`800x456` and `1200x760`).

## Proposed Solution

- Declare the TUI capture pairs in `docs/design/tokens.json`: `80x24` cells map to `800x456` pixels and `120x40` cells map to `1200x760` pixels.
- Capture each affected TUI state by starting a headless Wayland compositor, opening the real `passuff-tui` binary in a `foot` terminal at the requested cell grid, and taking a `grim` screenshot of the compositor output.
- Remove the internal PNG encoder; the real terminal owns text rendering, fonts, colors, borders, and overlays.
- The 12 existing TUI `@e2e` scenarios keep their assertions and canonical reference paths (`80x24--state.png`, `120x40--state.png`); only the capture mechanism and resulting screenshots change.

## Capability Routing

| Proposed capability | Decision | Rationale |
|---|---|---|
| watch-scope | EXTEND watch-scope | The existing picker and inbox scenarios change only how their screenshots are captured. |
| pull-request-merge | EXTEND pull-request-merge | The existing inbox merge scenario changes only screenshot capture. |
| activity-inbox | EXTEND activity-inbox | The existing TUI scenarios change only screenshot capture for observed, detail, and closed-popup states. |
| inbox-navigation | EXTEND inbox-navigation | The existing TUI scenarios change only screenshot capture for navigation and live observation. |
| stacked-inbox | EXTEND stacked-inbox | The existing stacked inbox scenario changes only screenshot capture. |
| initial-setup | EXTEND initial-setup | The existing first-run scenario changes only screenshot capture of the opened inbox. |
| pull-request-branch-update | EXTEND pull-request-branch-update | The existing branch-update scenario changes only screenshot capture. |

## Out of Scope

- Changing TUI layout, colors, keybindings, overlays, or product behavior.
- Adding or removing screens, states, or capture grids.
- Changing the CLI transcript contract.
- Modifying Givn itself or rewriting historical archived changes.

## Open Questions

None.
