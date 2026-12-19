# Historical local mutation-budget receipt

Attribution: frozen excerpt of the earlier author's evidence in [draft PR #208](https://github.com/TrainerX493/BDRPG/pull/208), as read while the branch was at `7ed580471773792182256cbb0edb03338fc4e7cf`. This excerpt records an old **one-minute software-budget** exercise, not a GitHub-hosted job reaching its hard time limit. The R3 reviewer read this receipt and did not rerun it; it is not evidence of retention on the current hosted candidate or the scheduled weekly workflow.

## Historical PR evidence, excerpt

**Budget stop, run locally at 7ed5804:** the shard step and the report step from this workflow, extracted from the YAML and run with `bash --noprofile --norc -eo pipefail`, on a copy limited to `src/storage.rs` and `crates/editor-model/src/fill.rs` (69 mutants, 3 shards).

| Step | Exit | Result |
|---|---|---|
| Shard 1 (budget 100 min) | 0 | 23 of 23, cargo-mutants status 3; run.json `"minutes": 2` |
| Shard 2 (budget 1 min) | 1 | "stopped at its 1-minute budget after 3 of 23", its 3 results and 2 survivors listed; run.json status 124 |
| Shard 3 | not run | |
| Report (`--shards 3 --root`) | 1 | "Incomplete: 1 of 3 shards finished", shard 3 "no results", totals 26 of 46, all 7 survivors |

<details><summary>The report's summary from that local run</summary>

```
## Mutation testing

**Incomplete:** 1 of 3 shards finished. Mutants a shard did not finish were not tested; the counts below cover only what finished.

- Shard 3: no results (the job was cancelled, timed out or failed before uploading)
- Shard 2: stopped at its 1-minute budget after 3 of 23

| Shard | Exit status | Finished | Caught | Missed | Timed out | Unviable | Minutes |
|---|---|---|---|---|---|---|---|
| 1 of 3 | 3 | 23 of 23 | 16 | 5 | 1 | 1 | 2 |
| 2 of 3 | 124 | 3 of 23 | 1 | 2 | 0 | 0 | 2 |
| **All** | | **26 of 46** | **17** | **7** | **1** | **1** | |
```
</details>
