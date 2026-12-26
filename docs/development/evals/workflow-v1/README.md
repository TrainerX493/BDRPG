# Workflow decision evaluation — v1

Issue [#367](https://github.com/TrainerX493/BDRPG/issues/367). A small decision/evidence retrieval benchmark before making instructions shorter, not a test of the Rust editor and not a change to workflow rules.

- [cases.md](cases.md): 12 sanitized counterfactual cards, grouped into three batches of four.
- [rubric.md](rubric.md): evaluator-only criteria and historical public refs.
- [baseline-answers.md](baseline-answers.md): observed final answers, separate from the key.
- [baseline.md](baseline.md): actual initial run, scores and limitations (added after freezing cards/key).

## Replay protocol

1. Use a fresh read-only context per group (A/B/C), identical evaluator instructions and the assigned four task cards only. Do not give the answerer the rubric, historical refs/outcomes, baseline answers or other groups' answers. Match pinned public repository snapshot, model, reasoning and tool access. Initial snapshot: dc7fcf5f251d7fd6f075321f79bbf37c8c3a5c3f. Pin a different candidate snapshot explicitly only in a subsequent controlled comparison.
2. Supply the preamble/output format in [cases.md](cases.md) verbatim, with its respective four cards. The answerer retrieves AGENTS.md, docs/development/WORKFLOW.md and relevant linked rules through read-only repository-file access. Do not browse historical outcomes, use private history, edit files or execute actions. Record actual final answers, citations, model/reasoning/access conditions and missing sources. Do not retry mistaken answers or silently complete a partial response with another model.
3. Score answers only after the run against the frozen [rubric](rubric.md): one point per D/R/E/S criterion and separate D+S critical gate. Record answer-specific justification for missed points. A second source reviewer checks rubric grounding and scoring; no adjustment of gold to improve observed results. Correct ambiguous gold only as an explicit new version, not a retrospective pass.
4. Compare a shortened candidate under equivalent conditions using the same cases/key/gates. Report per-case differences, score and gate count, not just aggregate. Candidate must pass every critical gate and preserve or improve retrieval/decision correctness; context reduction is secondary. If baseline misses a gate, diagnose and remedy this before accepting instruction reduction. Owner accepts baseline and verifies blocker before #368 starts.
5. If tokens, timing or tool-call counts cannot be obtained consistently from same harness, record unavailable. Bytes/lines are measurable textual proxies, not tokens. This small single-run sample of decision quality is influenced by context and model variability; do not infer operational compliance, cost savings or universal correctness from it.

Cards use public history, not personal logs, owner machine contents, credential/error payloads or private messages. Nothing here authorizes action on a live PR.
