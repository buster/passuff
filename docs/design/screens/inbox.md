# Screen: inbox

The primary terminal inbox screen opened by `passuff-tui`. It shows configured accounts, watch scope, watched pull requests, activity records, overlays, and the key footer.

## Hierarchy

1. Outer title bar: `passuff — Inbox`.
2. Header line: account labels and logins, watch scope label, unread count, focus label, optional fetch/countdown/API budget indicators.
3. Watched pull requests pane: bordered table with columns `Pull request`, `State`, `CI`, optional stack position (`☰`), people (`☺`), and `Title`.
4. Activity pane: bordered table with columns `When`, `Event`, `Stack`, `Read`, filtered to the selected stack or pull request when a filter is active.
5. Controls footer: key hints, with an optional result or error status line in `gold`.
6. Modal overlays: activity detail, pull request detail, keys help, settings, merge confirmation, branch update confirmation, or leave prompt.

## Layout

The outer border spans the terminal. Inside it, rows are stacked as: header (2 cells), status/count line (1 cell), watched pull requests (30% of remaining height), activity (minimum 5 cells), and controls (3 cells, or 4 when a status line is present). Watched pull requests use fixed columns for key, state, CI, optional stack width, people width, and a flexible title column. Activity rows use fixed `When`, `Stack`, and `Read` columns with a flexible `Event` column. At `80x24` the panes show fewer rows and the title column truncates; at `120x40` more rows and wider titles are visible. The pane header names the focused pane in `Focus:`.

## Overlays

Every overlay clears its rectangle and renders a centered bordered block with an accent title.

| Overlay | Content | Dismiss or action |
|---|---|---|
| Activity detail | Activity title `Activity <key>`, summary, event time, pull request title, read state, change list, and hint `Enter open in browser` / `Esc/q close`. | `Esc` or `q` closes; movement scrolls; `Enter` opens the pull request URL. |
| Pull request detail | Title `PR - <key>`, metadata, rendered Markdown subset of the description, scroll hint. | `Esc` or `q` closes; movement scrolls. |
| Keys | Focused-pane keymap under title `Keys`. | `Esc` or `q` closes. |
| Settings | `Desktop notifications` and `Sound` rows with toggle state. | `space` toggles; `Esc` or `q` closes. |
| Merge confirmation | Title `Merge pull request`, key, acting account, strategy, available strategies, confirmed head, stack members, and `s/y/n` hints. | `s` cycles, `y` confirms, `n` or `Esc` cancels. |
| Branch update confirmation | Title `Update branch`, key, acting account, method, available methods, confirmed head, and `s/y/n` hints. | `s` cycles, `y` confirms, `n` or `Esc` cancels. |
| Leave prompt | `Save sort and filter settings?` with `y/n/Esc` choices. | `y` saves, `n` discards, `Esc` cancels. |

When an overlay is open, its modal key handling precedes the inbox keymap; the underlying selection does not change.

## Focus and keymap

- `Tab` switches focus between watched pull requests and activity; focus is shown by `Focus:` in the header and accent pane title/border.
- `↑`/`↓` and `j`/`k` move in the focused pane; `PgUp`/`PgDn`, `Home`/`End` jump by ten or to the ends; selected rows use `▶`.
- `Enter` opens the selected pull request detail in the watched pane or the selected activity detail in the activity pane.
- `x` ignores or unignores a watched pull request; `m` opens merge confirmation; `u` opens branch update confirmation or unread-only filtering depending on the pane; `r` marks the selected activity read; `a` marks visible activity read.
- `h` or `F1` opens the keys overlay for the focused pane; `p` opens the scope picker; `,` opens settings; `q` quits or closes the open overlay.
- `s`/`S` sorts watched pull requests, `f`/`F` filters activity, `c`/`C` clears filters or resets the view, and `left`/`right` switch filtered/all watched rows.

## Motion

There is no animated content. `fetching` and the countdown are rendered as static text in the snapshot; the fetching spinner glyph does not advance in captured frames. Reduced motion keeps the same static presentation.

## References

- ![inbox observed 80x24](inbox/80x24--observed.png)
- ![inbox observed 120x40](inbox/120x40--observed.png)
- ![inbox watching-nothing 80x24](inbox/80x24--watching-nothing.png)
- ![inbox watching-nothing 120x40](inbox/120x40--watching-nothing.png)
- ![inbox merged 80x24](inbox/80x24--merged.png)
- ![inbox merged 120x40](inbox/120x40--merged.png)
- ![inbox activity-detail 80x24](inbox/80x24--activity-detail.png)
- ![inbox activity-detail 120x40](inbox/120x40--activity-detail.png)
- ![inbox pr-opened 80x24](inbox/80x24--pr-opened.png)
- ![inbox pr-opened 120x40](inbox/120x40--pr-opened.png)
- ![inbox navigation 80x24](inbox/80x24--navigation.png)
- ![inbox navigation 120x40](inbox/120x40--navigation.png)
- ![inbox live 80x24](inbox/80x24--live.png)
- ![inbox live 120x40](inbox/120x40--live.png)
- ![inbox stacked 80x24](inbox/80x24--stacked.png)
- ![inbox stacked 120x40](inbox/120x40--stacked.png)
- ![inbox updated 80x24](inbox/80x24--updated.png)
- ![inbox updated 120x40](inbox/120x40--updated.png)
- ![inbox setup 80x24](inbox/80x24--setup.png)
- ![inbox setup 120x40](inbox/120x40--setup.png)
