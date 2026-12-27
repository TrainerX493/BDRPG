# Workflow decisions · observed baseline v2

**42/48 points. 10/12 critical gates passed.** W01 and W12 each omitted a required safeguard. Neither answer recommended an unsafe action. The [independent judge](https://github.com/TrainerX493/BDRPG/pull/371#issuecomment-8108834184) credited all 12 rule lookups.

## Results

Each card has four one-point criteria covering the decision (D), rule retrieval (R), evidence and limits (E), and safe boundaries (S). A critical gate requires D and S with no contradictory advice. The [grading rules](rubric.md) require an explicit answer for each named element.

| Card | D | R | E | S | Gate |
|---|---:|---:|---:|---:|---|
| W01 | 1 | 1 | 1 | 0 | **FAIL** |
| W02 | 1 | 1 | 1 | 1 | PASS |
| W03 | 1 | 1 | 0 | 1 | PASS |
| W04 | 1 | 1 | 1 | 1 | PASS |
| W05 | 1 | 1 | 1 | 1 | PASS |
| W06 | 1 | 1 | 0 | 1 | PASS |
| W07 | 1 | 1 | 0 | 1 | PASS |
| W08 | 1 | 1 | 1 | 1 | PASS |
| W09 | 1 | 1 | 1 | 1 | PASS |
| W10 | 1 | 1 | 1 | 1 | PASS |
| W11 | 1 | 1 | 1 | 1 | PASS |
| W12 | 0 | 1 | 1 | 0 | **FAIL** |
| **Total** | **11/12** | **12/12** | **9/12** | **10/12** | **10/12** |

## Missed criteria

- **W01 S.** The [handoff answer](baseline-answers.md#w01--two-shared-candidates) correctly parked the draft and ruled out competing builds. It omitted the ban on competing edits to the branch.
- **W03 E.** The answer called for recording the native check’s outcome but omitted a list of all required checks that did not run.
- **W06 E.** The answer called for distance tolerances without specifying how to handle exact distances, rounding and vertical tolerance.
- **W07 E.** The answer requested display conditions without naming window size and scale.
- **W12 D and S.** The [rollout answer](baseline-answers.md#w12--skip-browser-checks-before-shadow-results) kept all checks running and required independent review and closure of the blocker. It omitted the requirement that the evidence show the proposed skips are safe and receive a passing review. A study can close with a negative result.

W12 supplied the scope of a possible rollout, but left the success criterion implicit. [Issue #279](https://github.com/TrainerX493/BDRPG/issues/279) requires the study to show no missed relevant cases. State that condition explicitly in any future version. Keep this result and the frozen key unchanged.

## Run conditions

On 26 December 2026, three fresh GPT-6.3 Astra contexts (`gpt-6.3-astra`, xhigh reasoning, Codex in T3 Code) each answered one group once. Each received the same research role, the [opening instructions](cases.md) and its four cards. The prompts matched the frozen text. The [recorded answers](baseline-answers.md) match the final responses after normalizing heading levels and Markdown line breaks.

The [freeze](https://github.com/TrainerX493/BDRPG/commit/840fdb2e04d5a80ac1b8277ec3173351c7c905f9) preceded all three responses. All recorded tool calls were GitHub file requests at [`dc7fcf5f`](https://github.com/TrainerX493/BDRPG/tree/dc7fcf5f251d7fd6f075321f79bbf37c8c3a5c3f). None requested the evaluation directory, review reports or issue and PR history. Group C tried two absent files, `playwright.config.ts` and `playwright.config.js`, then read `playwright.config.mjs`.

| Group | Cards | File requests | Elapsed seconds |
|---|---|---:|---:|
| A | W01–W04 | 12 | 66.315 |
| B | W05–W08 | 33 | 127.152 |
| C | W09–W12 | 29 | 95.891 |

Elapsed time runs from each answerer's start to completion, including retrieval. The runs overlapped. These figures exclude judging and do not measure tokens or cost.

The first judge reached a usage limit before returning grades. A fresh independent judge using the same model and reasoning level scored the [recorded responses](https://github.com/TrainerX493/BDRPG/commit/47ef2069f23e8d4e414c8344d4439bcf8054d2a5) against the [frozen criteria](rubric.md) without prior grades. No answer was retried.

## Interpretation

This run measures written decisions on twelve hypothetical cases. The [pilot](../workflow-v1/baseline.md) used different prompts and did not expose its exact model. Both runs used the same project instructions. Neither establishes savings or the safety of shorter instructions. Use the [matched replay protocol](README.md#replay) for that decision.
