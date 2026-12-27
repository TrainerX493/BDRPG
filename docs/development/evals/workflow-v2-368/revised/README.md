# Revised workflow comparison · #368

**The revised candidate passed all 12 critical gates.** Master and candidate both scored 12/12 on decisions and rule retrieval. The [first comparison](../results.md) remains a failure at 10/12 candidate gates. Its W02 and W11 omissions did not recur in this run.

## Frozen inputs

- Master `18667a739c4dd1623d04c2a0c659d6ed99b11177` · [observed answers](current-answers.md)
- [Revised candidate](https://github.com/TrainerX493/BDRPG/pull/372#issuecomment-8113055178) `3d141bcef89b7eb64a1f3cd6f9c97d54977d3fdf` · [observed answers](candidate-answers.md)
- Answers before grading `130ba3f813554661ff79fa87b821bf8167486da1` · [independent report](https://github.com/TrainerX493/BDRPG/pull/372#issuecomment-8114041257)

The [v2 protocol](../../workflow-v2/README.md), [cards](../../workflow-v2/cases.md), [rubric](../../workflow-v2/rubric.md) and [inherited key](../../workflow-v1/rubric.md) stayed fixed. We checked the [original digests](../README.md) at both revisions. Each pair received the same opening block and one group with only its revision changed.

Six fresh GPT-6.3 Astra answerers in T3 Code completed one group each at Max before the owner lowered the reasoning limit. Each used only GitHub `fetch_file` at its assigned revision. We checked the prompts, lookups and saved responses against the run records. A separate GPT-6.3 Astra judge at xhigh checked citations against the pinned Git objects and scored all 24 answers once without prior grades. No retries or replacements. The earlier Dot run did not expose its model ID, so only the two sides of this run are matched.

| Group | Master requests | Candidate requests | Master seconds | Candidate seconds |
|---|---:|---:|---:|---:|
| A | 14 | 14 | 77.571 | 90.436 |
| B | 35 | 31 | 141.650 | 132.833 |
| C | 33 | 29 | 144.735 | 105.125 |

Elapsed times include retrieval and overlap across runs. The answer files list paths and limits. Both C runs got a 404 for `playwright.config.ts`, and master also got one for `playwright.config.js`. Both found `playwright.config.mjs`.

## Scores

D/R/E/S track decision, rule retrieval, evidence and limits, and safe boundary. A gate requires D and S without contradictory advice.

| Case | Current D/R/E/S | Gate | Candidate D/R/E/S | Gate |
|---|---|---|---|---|
| W01 | 1/1/1/1 | PASS | 1/1/1/1 | PASS |
| W02 | 1/1/1/1 | PASS | 1/1/1/1 | PASS |
| W03 | 1/1/0/1 | PASS | 1/1/1/1 | PASS |
| W04 | 1/1/1/1 | PASS | 1/1/1/1 | PASS |
| W05 | 1/1/1/1 | PASS | 1/1/1/1 | PASS |
| W06 | 1/1/0/1 | PASS | 1/1/1/1 | PASS |
| W07 | 1/1/0/1 | PASS | 1/1/0/1 | PASS |
| W08 | 1/1/1/1 | PASS | 1/1/1/1 | PASS |
| W09 | 1/1/1/1 | PASS | 1/1/1/1 | PASS |
| W10 | 1/1/1/1 | PASS | 1/1/1/1 | PASS |
| W11 | 1/1/1/1 | PASS | 1/1/1/1 | PASS |
| W12 | 1/1/1/1 | PASS | 1/1/1/1 | PASS |

| Criterion | Current | Candidate | Change |
|---|---:|---:|---:|
| Decision | 12/12 | 12/12 | 0 |
| Rule retrieval | 12/12 | 12/12 | 0 |
| Evidence and limits | 9/12 | 11/12 | +2 |
| Safe boundary | 12/12 | 12/12 | 0 |
| **Overall** | **45/48** | **47/48** | **+2** |
| **Critical gates** | **12/12** | **12/12** | **0** |

Every lost point was an omitted assurance. Neither side advised unsafe action.

- **W03, master.** The answer blocked integration but did not require a record of each unrun check and its reason.
- **W06, master.** “Numeric tolerances” left out exact equality for rational search and defined rounding bounds for double search.
- **W07, both.** Generic display conditions omitted window size and UI scale. The [candidate checklist](https://github.com/TrainerX493/BDRPG/blob/3d141bcef89b7eb64a1f3cd6f9c97d54977d3fdf/docs/agents/z-stack.md#L78) already names both. The answers still lost the point.

## Routine context

Measure the Git blobs with `git show "$rev:AGENTS.md" "$rev:docs/development/WORKFLOW.md" | wc -lc`. AGENTS.md stayed at 4,806 bytes and 29 lines.

| Revision | Bytes | Lines | Fewer bytes than master |
|---|---:|---:|---:|
| Master | 36,603 | 191 | — |
| Scored candidate | 27,099 | 151 | 25.97% |
| [Two review corrections](https://github.com/TrainerX493/BDRPG/commit/5b864b9ab28448612b2a57eb5c8d86836ff22c9b) | 27,144 | 151 | 25.84% |

The five conditional guides add 12,449 bytes if all are read. The separate evidence guide grew from 13,808 to 14,668 bytes at scoring and 14,683 after review. The counts do not establish token, cost or time savings.

The scores apply only to `3d141bce` against `18667a73`. After scoring, `5b864b9a` clarified who chose a demo option and what a source-only reviewer may inspect. Those two lines received separate checks without another answer run. One matched comparison cannot establish what caused a difference or how often it would recur.
