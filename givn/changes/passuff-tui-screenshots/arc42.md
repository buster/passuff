# Arc42 Impact Assessment: passuff-tui-screenshots

This maintenance change replaces the visual reference capture mechanism with
real terminal screenshots from a headless Wayland compositor. It changes test
infrastructure, documentation, and canonical PNG evidence only.

| # | Chapter | Affected? | Reason / summary |
|---|---|---|---|
| 1 | 01-introduction-and-goals | No | The product goal and requirements are unchanged. |
| 2 | 02-architecture-constraints | No | No product platform, dependency, or runtime constraint changes; the capture tools are test infrastructure. |
| 3 | 03-context-and-scope | No | No external product interface or integration changes. |
| 4 | 04-solution-strategy | No | No architecture or strategy change; the existing ratatui TUI is rendered by a normal terminal emulator. |
| 5 | 05-building-block-view | No | No production component boundary changes; the capture script is test harness infrastructure. |
| 6 | 06-runtime-view | No | No product runtime flow changes; `--static-frame` is a hidden test path using the existing renderer. |
| 7 | 07-deployment-view | No | Same binaries and packaging; no new Rust dependency is added. |
| 8 | 08-crosscutting-concepts | No | The durable visual contract still documents the existing theme, focus, overlay, and keymap behavior. |
| 9 | 09-architecture-decisions | No | No architectural decision qualifies for an ADR. |
| 10 | 10-quality-requirements | No | Existing quality requirements are unchanged; visual evidence is now a real screenshot. |
| 11 | 11-risks-and-technical-debt | No | No new architectural risk; the deterministic headless capture removes the previous buffer-to-PNG encoder. |
| 12 | 12-glossary | No | No new domain term is introduced. |

## Status

Pure maintenance and test-infrastructure change: visual references are now
real terminal screenshots without changing domain behavior.

STATUS: DONE
