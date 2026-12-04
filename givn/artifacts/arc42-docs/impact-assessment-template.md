# arc42 Documentation Update: {{CHANGE_ID}}

> This is the change-level arc42 **impact assessment template**. It is not an
> ADR template and must not be used to draft, store, or combine architecture
> decisions. An architecturally significant decision gets exactly one separate
> MADR file at `docs/arc42/adr/ADR-NNNN-short-slug.md`; chapter 09 is only its
> register/index. Use the ADR guidance and the Qualification gate before
> creating that file.

## Impact assessment

<!-- Walk every row below against this change's proposal.md/specs/design.md.
     Every row gets an explicit Yes/No — "No" requires a one-line reason,
     not a blank. This full table is mandatory even when most rows are "No";
     design-review cross-checks it independently and treats a missing row,
     or a "No" with no reason, as unverifiable. -->

| # | Chapter | Affected? | Reason | Summary of change (if Yes) |
|---|---|---|---|---|
| 1 | 01 introduction-and-goals | No | | |
| 2 | 02 architecture-constraints | No | | |
| 3 | 03 context-and-scope | No | | |
| 4 | 04 solution-strategy | No | | |
| 5 | 05 building-block-view | No | | |
| 6 | 06 runtime-view | No | | |
| 7 | 07 deployment-view | No | | |
| 8 | 08 crosscutting-concepts | No | | |
| 9 | 09 architecture-decisions | No | | |
| 10 | 10 quality-requirements | No | | |
| 11 | 11 risks-and-technical-debt | No | | |
| 12 | 12 glossary | No | | |

## Notes

<!-- Any observations about gaps in the arc42 docs, decisions not yet captured,
     or sections that need follow-up in a future change.

      Diagrams in chapter content MUST be Mermaid (```mermaid), never ASCII art. -->

This impact marker does not replace the individual ADR file. A change may
affect chapter 09 without qualifying for an ADR, and a qualifying ADR must
still be recorded as its own file and linked from the chapter-09 register.
Record the result once in the change assessment. A decision qualifies only when
all three questions are answered yes:

```text
Architectural commitment: <the lasting boundary, contract, or consequence, or none>
Real alternatives: <the materially different options, or none>
Durable consequence: <what reversal would cost, or none>
```

Then search the active and archived ADR registers and record exactly one route.
Existing decisions choose the route; they are not a fourth qualification
question:

```text
Existing-decision search: <active and archived ADRs checked; what was found>
ADR action: NONE | NEW_ADR | AMEND_ADR | SUPERSEDE_ADR | CANONICAL_ARTIFACT
ADR target: none | <one ADR or canonical artifact>
```

Fill it before drafting, amending, or superseding any ADR. A qualifying ADR
records its rationale, alternatives, and consequences in its own MADR file; the
ADR and design-review do not repeat this assessment as another qualification
worksheet. `Must be shared` is supporting evidence only and never qualifies a
candidate by itself. This assessment is authoring policy, not runtime
enforcement.

Do not copy the complete qualification procedure or MADR body into this
impact marker. The complete ADR procedure and template are owned by the Arc42
addon instruction.

---

## Status

STATUS: DONE
<!-- Change to STATUS: PARTIAL if some chapters could not be completed. -->
