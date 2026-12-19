# Passuff terminal design system

The durable visual contract for the passuff terminal inbox and watch scope picker. Values live in [tokens.json](tokens.json); screen-specific rules live in [screens/inbox.md](screens/inbox.md) and [screens/scope-picker.md](screens/scope-picker.md).

## Color roles

| Token | Value | Use |
|---|---|---|
| `background` | `#000000` | Terminal backdrop; cleared under modal overlays |
| `bright` | `#ffffff` | Account labels, titles, selected values |
| `body` | `#d0d0d0` | Table rows, descriptions, activity text |
| `accent` | `#5fd7ff` | Pane titles, focus label, key hints |
| `gold` | `#ffaf00` | Selection markers, unread counts, confirmation choices |
| `green` | `#87d787` | Checked scope entries, Markdown headings, fetching indicator |
| `rule` | `#585858` | Borders and dividers |

Text roles meet the contrast pairs in [tokens.json](tokens.json). Dimmed secondary text is a modifier on the body color, not a separate role.

## Typography

The terminal uses one monospace cell grid. Hierarchy comes from bold, dim, color, and uppercase-free labels rather than font-size changes. Token values record the available text weights/levels (`1` normal, `2` emphasized). Titles and key hints use emphasis; body rows stay regular.

## Spacing

Layout uses whole terminal cells: `0` for tight table columns, `1` for border padding and single-cell gaps, `2` for the gap between header groups and between the mode line and the list in the scope picker.

## Component primitives

| Primitive | States | Rules |
|---|---|---|
| Bordered pane | default, focused | Rounded-corner-free single-cell border in `rule`; focused pane title and border use `accent`. |
| Data table | default, selected, empty, filtered | Header row in `accent` bold, selected row marked with `▶` in `gold`; empty tables show a dim sentence instead of rows. |
| Modal overlay | open, scrolled, confirming, error | Clears the covered area, draws a bordered title block, keeps the footer hint visible. |
| Key hint footer | default, status | Keys in `accent` bold with dim descriptions; an error or result status line appears below in `gold`. |
| Checkbox list | checked, unchecked, cursor | `[x]` in `green`, `[ ]` dim, cursor `▶` in `gold`; focused row text is `bright`. |

## Breakpoints and screen capture sizes

The terminal UI has no CSS breakpoints. `tokens.json` declares the TUI capture sizes `80x24` and `120x40`. At either size the header, pane borders, table rows, and footer remain visible; width-dependent table columns compress or truncate from the tail, and height-dependent panes show fewer rows. Modal overlays stay centered and bounded by the terminal area.

## Accessibility

- **Contrast:** every text role/background pair in `tokens.json` meets or exceeds its declared minimum; `givn lint` and the visual gate validate the pairs.
- **Keyboard focus:** the focused pane is named in the header (`Focus: activity` or `Focus: PRs`) and its border/title changes to `accent`; selected rows use `▶`.
- **Semantics:** panes and overlays carry visible titles (`passuff — Inbox`, `Activity`, `Keys`, `Merge pull request`, `Update branch`, `Settings`); key hints remain visible at the bottom of the focused surface.
- **Verification:** `@e2e` scenarios assert focus labels, selection markers, overlay titles, key hints, and scope-picker rows; the visual review reads the recorded references for both capture sizes.

## Screens covered

| Screen | States |
|---|---|
| `inbox` | `observed`, `watching-nothing`, `merged`, `activity-detail`, `pr-opened`, `navigation`, `live`, `stacked`, `updated`, `setup` |
| `scope-picker` | `selected`, `focus` |

## Visual reference mechanism

Each affected `@e2e` scenario ends with the explicit step `Then record visual reference "docs/design/screens/<screen>/<screen-capture-size>--<state>.png"`. The step renders the current terminal frame at the declared capture size into the active change evidence under `evidence/visual/screens/<screen>/<screen-capture-size>--<state>.png`; it never writes under `docs/design/` during a change. Screen references are PNG images only; SVG is refused. Each declared capture size is rendered as a PNG image with those exact pixel dimensions: one terminal cell maps to one pixel, using the cell foreground color for painted cells and the background color for blank cells. Archive promotes the approved evidence to the canonical paths embedded in each screen description. Rendered frames are static and deterministic: no animation, spinner frame, or countdown is captured.

## Motion

The inbox uses no animation in captured states. Live updates and fetching are indicated by text labels (`fetching`, `↻ <seconds>`), and the spinner glyph is not advanced by the snapshot path. Reduced motion leaves the same static frame; the rule is recorded in `tokens.json` under `motion.reduced_motion`.
