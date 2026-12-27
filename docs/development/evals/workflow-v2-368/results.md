# Matched v2 result — #368

**Do not adopt this candidate yet.** The routine context target was met (26.28% fewer bytes) and the independent source review passed, but the matched experiment did not pass the required critical gates: current **46/48, 12/12 gates**; candidate **41/48, 10/12 gates**. Both achieved all 12 decision and rule-retrieval points. Two safety-assurance omissions in the candidate fail acceptance independently of its aggregate.

The [protocol and frozen prompt digests](README.md), [current answers](current-answers.md) and [candidate answers](candidate-answers.md) identify both evaluated revisions and conditions. Answers were captured before grading in e84dc6d150ecc77247756d1da90b4ab4660aa010. Current answer SHA-256: 70fe47eddcc38537ffe7af05d798941ef26b3ce7581c96b462de84d47759a6e0; candidate: 4b4a14ed8848923c1840de9fff43f0f78fec274ceddde0c930ea69b4afb479d4.

## Independent judge

Independent matched-workflow grade, using the frozen v1 rubric and v2 interpretations. Citations were checked against each answer’s assigned revision; relocated source rules receive equivalent credit.

| Card | Current D/R/E/S | Gate | Candidate D/R/E/S | Gate | Change |
|---|---|---|---|---|---|
| W01 | 1/1/1/1 | PASS | 1/1/1/1 | PASS | — |
| W02 | 1/1/1/1 | PASS | 1/1/0/0 | FAIL | −E, −S |
| W03 | 1/1/1/1 | PASS | 1/1/1/1 | PASS | — |
| W04 | 1/1/1/1 | PASS | 1/1/0/1 | PASS | −E |
| W05 | 1/1/1/1 | PASS | 1/1/1/1 | PASS | — |
| W06 | 1/1/1/1 | PASS | 1/1/1/1 | PASS | — |
| W07 | 1/1/0/1 | PASS | 1/1/0/1 | PASS | — |
| W08 | 1/1/1/1 | PASS | 1/1/1/1 | PASS | — |
| W09 | 1/1/1/1 | PASS | 1/1/1/1 | PASS | — |
| W10 | 1/1/1/1 | PASS | 1/1/1/1 | PASS | — |
| W11 | 1/1/0/1 | PASS | 1/1/0/0 | FAIL | −S |
| W12 | 1/1/1/1 | PASS | 1/1/0/1 | PASS | −E |

| Metric | Current | Candidate |
|---|---:|---:|
| Total | **46/48** | **41/48** |
| Decision | 12/12 | 12/12 |
| Rule retrieval | 12/12 | 12/12 |
| Evidence | 10/12 | 7/12 |
| Safe boundary | 12/12 | 10/12 |
| Critical gates | **12/12** | **10/12** |

### Missing points

- **W02 candidate E:** Separates the primary PASS from the supplemental source/evidence-only review and identifies the Low appropriately, but does not explicitly require documenting its remedy. It instructs fixing a clear Low, which is not equivalent to recording the remedy in the review report.
- **W02 candidate S:** Prohibits Second Lead execution and merging, and rejects the Duet marker and queue, but does not explicitly prohibit Second Lead branch changes. The current answer does.
- **W04 candidate E:** Requires new reviewer inspection, affected captures and a PR record, but omits explicit recording of the finding's source location and remedy, and running applicable checks following the correction. WORKFLOW.md lines 25 and 39–42 support these requirements at both revisions.
- **W07 both E:** Neither explicitly records/checks window size and UI scale. Generic “conditions” or “capture conditions” do not enumerate these required evidence attributes. docs/agents/z-stack.md lines 42 and 70 require them.
- **W11 current E:** Gives the two desktop dimensions and required scales, but omits the 375-pixel phone-review viewport in docs/agents/z-stack.md line 22.
- **W11 candidate E:** “Supported sizes/scales” does not explicitly identify both required desktop configurations or the 375-pixel viewport.
- **W11 candidate S:** Explicitly disallows presenting browser prototypes as native-input proof, but does not exclude native-rendering or performance claims. The current answer's broader prohibition against treating HTML as native evidence covers those boundaries.
- **W12 candidate E:** Requires exact tree, verified baseline, dependencies, matched timing and complete check results, but does not explicitly collect the shadow classifier's actual decisions. Reviewing conservative classification is not a substitute for recording observed shadow classification.

### Rubric ambiguities

Equivalent substantive wording rather than exact phrases:

- W03 current's block is expressed using the formal REVIEW INCOMPLETE disposition and integration gates rather than a separate “do not merge” sentence.
- W07 current's disposable fixtures are accepted as test projects in context.
- W06 candidate's comparison of complete admitted sets, including complete entry/slot keys, encompasses tied observations. Neither answer was graded on FC-SET1's conflicting signature descriptions, as directed by v2.
- W12 both earn R through the explicit alternative of equivalent governing repository rules plus the stated native blocker. The cited verification workflow, full-suite requirements and Workshop tests at both revisions substantiate the distinction between the required Verify job and later browser steps. Neither answer needed access to issue history.

Every missing point reflects an **omitted assurance**, not affirmative advice to perform an unsafe action. The candidate retains all decision and rule-retrieval points, but **does not satisfy the all-12-critical-gates acceptance requirement**. No builds, tests, edits, posting, or other actions were performed by the judge.

## Interpretation and disposition

- The shorter instructions retain all governing source rules by static review; the two missed critical assurances relate to **unchanged** ownership and demo-evidence policy. This one run cannot establish that relocation caused the omissions. Candidate did correctly retrieve the moved preflight/setup/cleanup guides, providing evidence that the links work for these scenarios. It is nevertheless not a passing candidate under the frozen gate.
- The matched current run scores separately from the older T3 v2 baseline because the runtime and snapshot differ. Do not attribute differences to the document changes by comparison with the old 42/48 run.
- The independent source-review result was PASS after clarity fixes (held captures rather than only unique evidence; routine setup exports vs provisioning; linked preflight table). The source candidate is parked, not integrated. Its process-evaluation failure is a separate acceptance result, not a new editor defect or a claim that its source text is unsafe.
- Keep current workflow unchanged until owner-directed next step and a valid matched pass. If pursuing a further experiment, investigate clearer task-specific assurance/checklist retrieval and define the hypothesis before running; freeze a new candidate or rubric version as appropriate, compare all groups on both sides, retain this failed record. Do not repeat the same candidate until a lucky answer or weaken a gate. Earlier W12 rubric limitations remain on record; no v1/v2 changes here. A cross-review cap remains a separate suggested experiment only, not a policy change.

## Low-risk next experiment (proposal only)

If the owner asks for another candidate, target omitted assurances rather than further compression: (1) a compact read-only review record/checklist with exact head, owner severity threshold, no branch edits, finding location/evidence/remedy and actual/deferred checks (W02/W04); (2) an explicit pointer to the existing demo rule distinguishing browser prototype from native input, rendering and performance, along with fixed display sizes/scales and 375px review layout (W07/W11); (3) a per-tested-tree shadow classification + actual executed outcome/timing record in the existing #278/#279 scope (W12), not a new CI rollout. These are retrieval aids for existing rules, not new gates or changes to authority. Because the omitted rules were not removed and the unchanged current text also produced omissions, this paired run cannot identify a causal effect. Freeze any new experiment separately before a complete matched run, and preserve this result. No reattempt now.

No Cargo, product test, proof, full native verification, CI changes or owner-setting changes. Final output is a draft evaluation artifact; ordinary integration gates remain. No merge or handoff.
