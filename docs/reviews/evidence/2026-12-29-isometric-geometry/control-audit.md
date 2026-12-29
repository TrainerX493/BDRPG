## PASS — independent control and release-evidence audit

**Reviewed:** PR #398 at `5c75337d9cff06f08325318cc127419f0e112231`, actual trial `d68faca7d9469afabfe829b119c563f1f143f5ab`.

**Findings:** 0 Critical, High, Medium or Low within this audit's scope.

- Verified the normal release SHA-256, `6e95b00d86dd8a6fd23a7dee591e1e9b618313ed27d7ef5796949c86af4f28db`, and clean release test executable. Both embed the exact trial.
- Stock verification passed **661/661 tests**, including all nine new or strengthened tests exactly once.
- Recomputed the complete patches and executable hashes of all six disposable specimens against the actual worktrees and receipts. All matched, as did 42 completed log hashes.
- The interrupted initial release's retained hash matches its receipt; the single same-target retry succeeded.

### Applicable intended failures

| Control | Observed behavioral failure |
|---|---|
| `projected-01` | Incorrect mixed-corner fit bound |
| `depth-02` | Far depth selected instead of near depth; difference of 2√3 |
| `ramp-03` | Incorrect depth after removing the actual ramp profile |
| `projected-04` | Incorrect manual zoom-anchor coordinate |
| `panel-05` | Oversized Iso control exceeded the narrow-dock width |
| `panel-06` | Interrupted or misdirected pointer ownership selected Iso instead of remaining Side |
| `panel-07` | Iso incorrectly remained enabled while blocked |
| `panel-08` | Repeated active Iso activation discarded the manual camera |
| `panel-09` | Same-map editing incorrectly discarded the manual Iso camera |

All nine were compiled and exited 101 at relevant assertions. Grouped `projected-02` failed on VOID because of the altered camera origin and is correctly **not credited** as depth evidence. The isolated depth control supplies that witness. The grouped panel controls establish the listed behavioral failures, not independent causal attribution to every mutant line or every interruption case.

### Independent probe

Both probe-only patches and executables match the retained receipts. The original failed because its expected upper bound used 7.1 instead of 6.1. That arithmetic correction was the sole source change.

The corrected probe passed all **12,221 pixels**. Independently recomputed category counts match [1072, 1150, 695, 1088, 2500, 5716]; the reported maximum absolute depth error was approximately 2.665e−15. Its additional Hall check confirms the projected bounds at the four tested raster sizes. These are finite fixture-specific results, not a general proof.

### Remaining gates

The pinned standalone default and remote all-target `cargo check` commands remain outstanding. Exact hosted Clippy does not establish execution of those separate required commands. Native acceptance and final integration CI are also outside this scoped audit.

No builds, tests, native runs, writes, or integration actions were performed.

<details><summary>Fresh Max independent receipt auditor brief</summary>
Read-only actual clean release/control/probe evidence audit of exact R1b trial, recompute binary, patch and log hashes and analyze each intended invariant/survivor/unrelated failure, independently distinguish probe expectation correction and actual observed counts. No execution, source editing or publication.
</details>
