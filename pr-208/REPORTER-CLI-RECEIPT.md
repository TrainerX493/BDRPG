# #208 R3 reporter CLI evidence

This is a path-safe transcript summary, not the full independent review or its raw logs. The fixture inputs were synthetic. No editor/visual evidence applies.

- Candidate: `511587a66057a533585e78d4d75baeb1e907f955`, tree `cc23188da0eb5880db96a3c82b7106b42e9bab46`; immediately preceding reporter `ad26f8b1974322d4edcba709bb710e03df04be70`. Private change from previously published `7ed580471773792182256cbb0edb03338fc4e7cf`: two Python files, canonical diff SHA-256 `ebf6dfc7b35e32717ab6bef575c8bfc73817bc3c5a5f3cc90d9e2d4caa987c2c`.
- Executed independently by the R3 implementation author and the fresh R3 reviewer on the exact candidate: `python3 -IB tests/mutants-report.py -v` (Python 3.14.10), 32/32 with suite exit 0 in both runs. The combined-tree pin `a01b0a693caa79a02ced252f39907522e3230139` is static and was not the test checkout.
- Before control used the same R3 tests against the exact `ad26f8b` reporter. The three-case selection failed only the two intended assertions (suite exit 1). The direct numbered-root unreadable control passed. These failures belong to the older reporter, not to hosted CI. The earlier reporter with its original tests passed 30/30 in the author's baseline.

| Synthetic CLI case | Prior reporter, new assertions | R3 reporter |
|---|---|---|
| `test_root_reports_anonymous_artifact_without_run_json` | Expected attribution-only counts wording was absent; the unqualified report said mutants “were not tested.” | Identifies missing metadata and unknown shard. Reporter exits 1 and emits no table or survivor, with no assertion that a job did not upload. |
| `test_root_reports_anonymous_artifact_with_unreadable_run_json` | Expected “no results could be attributed to this shard” text was absent; blamed jobs ending before upload. | Identifies unreadable metadata and unknown shard. Reporter exits 1 and emits no attributable table or survivor; it does not give the unsupported upload explanation. |
| `test_numbered_root_with_unreadable_run_json_is_not_anonymous` | Passed. | Passed. Keeps the directly numbered upload separate from a genuinely missing shard; the fixture still produces reporter exit 1. |

The green suite also checked readable nested uploads, completed shards, actual absence, and partial budget results. R3-L1 is a distinct case the reviewer inspected statically only: when metadata is malformed inside a numbered outer wrapper, the wrapper identity may still be lost. It remains an incomplete report, with no unsupported counts.

**Not shown:** current hosted Verify; a full eight-shard run plus report on the exact current-base test merge; scheduled acceptance or a hard-timeout path on a hosted runner. Those are not inferred from this synthetic evidence.
