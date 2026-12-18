# Arc42 Impact Assessment: migrate-visual-contract-1-1-0

This migration records the Givn 1.1.0 visual contract for the existing terminal
inbox and watch scope picker and adds deterministic snapshot evidence. It
changes documentation, specifications, and test infrastructure only.

| # | Chapter | Affected? | Reason / summary |
|---|---|---|---|
| 1 | 01-introduction-and-goals | No | The product goal and requirements are unchanged. |
| 2 | 02-architecture-constraints | No | No platform, dependency, or runtime constraint changes. |
| 3 | 03-context-and-scope | No | No external interface or integration changes; the TUI and CLI already exist. |
| 4 | 04-solution-strategy | No | No architecture or strategy change; the existing ratatui rendering path is reused. |
| 5 | 05-building-block-view | No | No production component boundary changes; the snapshot SVG helper is test infrastructure in the existing CLI module. |
| 6 | 06-runtime-view | No | No runtime flow changes; snapshot rendering is an offline inspection path. |
| 7 | 07-deployment-view | No | Same binaries and packaging; no dependency is added. |
| 8 | 08-crosscutting-concepts | No | The visual contract documents the existing theme, focus, overlay, and keymap behavior. |
| 9 | 09-architecture-decisions | No | No architectural decision qualifies for an ADR. |
| 10 | 10-quality-requirements | No | Existing quality requirements are unchanged; visual review evidence is added without a new quality scenario. |
| 11 | 11-risks-and-technical-debt | No | No new architectural risk or debt; the deterministic snapshot path reduces evidence drift. |
| 12 | 12-glossary | No | No new domain term is introduced. |

## Status

Pure maintenance and tooling change: the durable visual contract and visual
reference step describe existing screens without changing domain behavior.

STATUS: DONE
