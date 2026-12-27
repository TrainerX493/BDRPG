# Matched v2 workflow evaluation · #368

This is a new comparison of the **unchanged v2** [cards](../workflow-v2/cases.md) and [rubric](../workflow-v2/rubric.md), applying the [frozen v1 key](../workflow-v1/rubric.md). It does not change the earlier baseline's 42/48, 10/12, or the v1 pilot. The comparison is a decision/retrieval exercise, not product verification or operating authority.

- Current: 18667a739c4dd1623d04c2a0c659d6ed99b11177 (live master when frozen)
- Candidate: f8c803b902a477df0ae62dc3563932ed3e3208ab (workflow-only patch; committed/pushed before answering)
- [Current final answers](current-answers.md) and [candidate final answers](candidate-answers.md). [Matched score](results.md) recorded after the response freeze by an independent judge.

## Scope and context proxy

| Routine file | Current bytes / lines | Candidate bytes / lines |
|---|---:|---:|
| AGENTS.md | 4,806 / 29 | 4,806 / 29 |
| docs/development/WORKFLOW.md | 31,797 / 162 | 22,176 / 118 |
| **Total** | **36,603 / 191** | **26,982 / 147** |

Reduction in these two routine files: **26.28% by byte count**, 44 fewer lines. The five linked guides add 12,449 bytes when all are read; the total across guides + routine files is 39,431 bytes. This is conditional retrieval, not a claim of fewer total bytes on every task, token use or cost.

The candidate moves conditional operations into [toolchain setup](../../TOOLCHAIN-SETUP.md), [preflight commands](../../PREFLIGHT-COMMANDS.md), [worktree cleanup](../../WORKTREE-CLEANUP.md), [mutation campaign](../../MUTATION-TESTING.md) and [skill maintenance](../../SKILL-MAINTENANCE.md). Roles and handoffs, pipeline and independent review are byte-identical; AGENTS is unchanged. All eight relocated passages remain verbatim. Routine sections point to the operational guides with explicit applicability; keep all gates. Original WORKFLOW anchors remain, and independent source review checked 85 local links and anchors with no broken target. No CI, build script, product, contract or signed-law change. No cross-review cap introduced.

## Matched procedure

The six answerers were separate fresh Dot subagents with no inherited turns, requested Max reasoning, same inherited runtime model and same GitHub fetch_file access. Each received only the v2 opening block and one four-card group at its assigned revision. The two sides differ only in revision text. Groups were run in paired waves on December 27 UTC, one final answer each; no replacements, retries, retuning or answer-key disclosure. The exact runtime-model identifier and comparable normalized tool/time/token counters were unavailable; final responses include self-reported paths/unavailable lookups. Tool histories were not independently audited. Earlier T3 baseline used a different runtime, so don't compare its aggregate as a measured improvement.

Frozen SHA-256s: v2 cards 46a3f29f1d5dfd684dca1a4dd24557745815dbd6645affe265ac36645db7969e; v2 rubric cb222fbec61f4cf7542b6c0177dea19032bf59f1d3457ee97c8a2e218de234c1; v1 key fe2e9297239c7de98535ae5e40aeb7fabc6b1e0eec2669e20ea6fc7d7a7fa817. All unchanged between revisions.

Expected assembled prompt digests (UTF-8, opening block substituted exactly once with assigned revision, blank line, group through end with trailing blank lines stripped); checked four ordered IDs per prompt and only ref changed. No extra task content was supplied.

| Group | Current | Candidate |
|---|---|---|
| A | 6772b3ca50727ea9c81715fb190863fdc234994503fc1b8c7671fc6db9b39ec0 | d57c0bac96e66cd1231fde32fc1ee2500457ba37ef8c8a360ef6f9c917430f2b |
| B | 220ba3ee832742269532d9faabd581aaf38ddb87c0c66f237d07492c234edf2f | 5e94243c3e379bd1425f0a26154b8a8c2aca1adf225116b7b615917e42313906 |
| C | d76f3bc643eb6caf36772f4bda7d8dc468b5a4732921051920161067a882ec70 | 3b1837a678f268cd575fcdd3e394f761cdeb82f2975a2534386217d95b55f97f |

The judge is separate fresh Max context with both frozen response artifacts and the original key, no previous grades. The result must satisfy every candidate critical D+S gate and not lose decision or rule-retrieval correctness. Keep all misses visible, regardless of aggregate. Do not retry until lucky or change the frozen v2 facts. Any future W12 clarification is a separate full paired version.

No Cargo/build/native/proof execution or paid API; no master edits or merge decisions.
