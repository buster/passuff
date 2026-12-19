# Screen: scope-picker

The watch scope picker opened with `p` in the terminal inbox or with `passuff-tui --picker`. It edits the watch scope mode, focus relations, and selected repositories.

## Hierarchy

1. Outer title bar: `passuff — Watch scope`.
2. Mode line: `Mode: all` or `Mode: selected`, with a hint and either `every known repository is observed` or `watching nothing`.
3. `Focus:` section: one checkbox row per involvement relation (`authored`, `assigned`, `review requested`, `team review`) with `[x]` or `[ ]` and a `▶` cursor.
4. `Repositories:` section: one checkbox row per known repository, or `(no known repositories)` when empty.
5. Footer key hints: movement, `space toggle`, `m mode`, `esc/q close`.

## Layout

The outer border spans the terminal. Inside, a two-line mode block, a flexible list block, and a three-line footer block are stacked. The mode line uses the accent color for the mode value and dim text for hints. Focus rows come first, then a blank row, then the repository rows. Checked rows use green `[x]`; checked rows are informational in all mode while every repository displays as checked.

## Overlays

The picker owns the full terminal frame and has no nested overlays. Persistence errors replace the footer content with an `Error:` line in gold while keeping the current rows visible. Closing the picker returns to the inbox or exits the picker snapshot.

## Focus and keymap

- `↑`/`↓` and `j`/`k` move the cursor across focus relations and repositories; the focused row uses `▶` and bright text.
- `space` toggles the focused relation or repository; selecting a repository while in all mode switches to selected mode with that repository selected.
- `m` switches between `all` and `selected` mode; switching to selected restores the retained selected set, which may be empty.
- `esc` or `q` closes the picker; changes persist atomically before returning.

## Motion

There is no animated content; the picker renders a static frame. Reduced motion changes nothing.

## References

- ![scope-picker selected 80x24](scope-picker/80x24--selected.png)
- ![scope-picker selected 120x40](scope-picker/120x40--selected.png)
- ![scope-picker focus 80x24](scope-picker/80x24--focus.png)
- ![scope-picker focus 120x40](scope-picker/120x40--focus.png)
