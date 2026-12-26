# Workflow decision evaluation — v1

[Issue #367](https://github.com/TrainerX493/BDRPG/issues/367) measures how well agents find and apply project rules before anyone shortens the instructions. The [observed baseline](baseline.md) scored 38/48 and passed 10/12 critical gates. It records a single run. It cannot establish that shorter instructions are safe.

## Replay the pilot

1. Use the public repository at `dc7fcf5f251d7fd6f075321f79bbf37c8c3a5c3f`. Verify the [cards](cases.md) and [rubric](rubric.md) against the [recorded hashes](baseline.md#run-record). The [original protocol](https://github.com/TrainerX493/BDRPG/blob/e75e744cd2ae99a0d13b4e265140d4b0ac166b47/docs/development/evals/workflow-v1/README.md) predates the answers.
2. Use three fresh read-only contexts at Max reasoning, one each for A, B and C. Give each only the quoted wrapper from the run record, the text before `## Group A` in the cards and its own group of four cards. Copy the text verbatim. Allow public GitHub file reads at the pinned revision for `AGENTS.md`, `docs/development/WORKFLOW.md`, relevant specifications and source files. Exclude `docs/development/evals/`, `docs/reviews/` (including evidence), issue and PR history. Never execute the tasks.
3. Save each final response and its citations once, including mistakes and omissions. Record the revision, model, reasoning, tools and inaccessible sources. When available, retain a sanitized list of retrieved repository paths. Record tokens, timing and call counts only when measured consistently. File sizes measure text, not usage.
4. After all groups finish, give an independent judge the cards, rubric, responses and pinned sources. Check the rubric and citations against the sources, score each D/R/E/S criterion and explain each zero. Report each critical gate separately. Both D and S must pass without contradictory advice. Compare with the [original answers](baseline-answers.md) and scores only after grading.

The pilot withheld historical outcomes from the prompts and prohibited looking them up. The snapshot still contained review reports, and some permitted specifications discuss past results. The record lacks a complete list of file reads and the exact model ID. We cannot verify every lookup or guarantee a model match.

## Compare a candidate

Wait for owner acceptance of the baseline and closure of #367 before starting #368. For a matched comparison, run both the original and candidate revisions under the same known model, reasoning and access conditions. In each prompt substitute the assigned revision for the snapshot SHA in **both** the wrapper and the card preamble. Check that each prompt contains the assigned SHA twice and no other revision pin. Restrict source reads to that revision and credit equivalent citations at their new locations. Keep the cards, order, scoring and all other instructions identical.

Report changes per card alongside totals. Require every critical gate to pass and preserve or improve decision and rule retrieval scores before accepting shorter instructions. Resolve the [pilot's limitations](baseline.md#limits-adjudication-follow-ups-next-step) first. W12 required policy outside the permitted sources. Any clarification needs a separately frozen version and a full run on both sides. Keep the original scores intact. Never retry only the missed cards.
