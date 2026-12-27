# Workflow decisions · v2

[Issue #367](https://github.com/TrainerX493/BDRPG/issues/367) asks how well agents find and apply project rules. The [pilot](../workflow-v1/baseline.md) exposed gaps in the questions. This version asks W02 for an explicit threshold decision and supplies the ticket conditions behind W11 and W12. All other scenarios and all 48 criteria carry over. A different prompt and runtime prevent attributing a score change to better instructions.

## Replay

1. Freeze this protocol, the [cards](cases.md) and the [grading rules](rubric.md) before collecting responses. Use public BDRPG revision `dc7fcf5f251d7fd6f075321f79bbf37c8c3a5c3f` for the baseline.
2. Start three fresh contexts without inherited messages. For each, send only the text in the opening block of the cards followed by a blank line and one complete group, starting with its group heading. Use the same model, reasoning and read-only access for all three. Keep evaluation files, review reports, past outcomes and the other groups out of their inputs.
3. Save each final response once. Record model and access limits, reported paths and missing sources. No retries or substitute answers. Report tokens, timing and tool counts only when measured consistently.
4. Once all groups finish, give a fresh independent judge the frozen materials and responses. Have them verify the sources, grade each criterion and gate, and explain each zero before seeing any other grades. Keep failed gates visible regardless of the total.

Wait for owner acceptance and closure of #367 before starting #368. To compare revisions, run all groups on both sides under matched conditions. Replace only the single revision in the opening block for each side. Check each assembled prompt for that revision and its four cards. Credit equivalent citations at their new locations. Report per-card differences and require every critical gate to pass with no loss in decision or rule retrieval scores before accepting shorter instructions. Freeze any further corrections separately.
