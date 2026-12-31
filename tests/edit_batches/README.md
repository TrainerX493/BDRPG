# Replay a generated edit-batch failure

The ordinary `edit_batches` test still samples 8,000 cases from seed 161 and checks the same coverage floors. A failing checked property logs its observed/expected values and, after reproducing the original executed effects twice, a single-line `BDRPG_EDIT_BATCH_ORIGINAL=<JSON>` fixture. Keep that original line with the failing revision; copy only the JSON after the equals sign into a file. If the reducer finds a smaller reproducer it also logs `BDRPG_EDIT_BATCH_REDUCED=<JSON>` and its observed/expected values. Preserve both; the versioned format is test-only data, not a project/save format.

From the repository root, with the pinned offline toolchain, one guarded Cargo slot and cache setup from [WORKFLOW](../../docs/development/WORKFLOW.md):

```sh
rust_pin=$(sed -nE 's/^channel = "([0-9]+\.[0-9]+\.[0-9]+)"$/\1/p' rust-toolchain.toml)
export CARGO_BUILD_JOBS=4 CARGO_NET_OFFLINE=true
systemd-run --user --scope -p MemoryMax=6G -p MemorySwapMax=0 -- \
  env BDRPG_EDIT_BATCH_REPLAY=/absolute/path/to/trace.json \
  rustup run "$rust_pin" cargo test --locked --offline --test edit_batches \
  replay::replay_generated_batch -- --ignored --exact --nocapture
```

The ignored replay test passes only when it observes the recorded typed failure. `NoRepro` means the checks passed instead (as expected after a correct fix); `OtherFailure`, invalid input/preconditions, an unclassified panic or hidden-state discrepancy are distinct failures, not reproduction. The trace is replayed directly: no RNG, shell evaluation, or commands generated from text. The input is capped at 64 KiB, 19 bootstrap edits and 8 batch edits, with bounded allocation IDs.

Reduction starts only after a checked property fails and retains the original fixed bootstrap and starting records; it does not change order, IDs, values or regenerate commands. Each surviving command must still have its original one-at-a-time admission (changed/unchanged or exact typed refusal, and late-number/reuse context), resolved target and exact changed authored records. This freezes implicit IDs and connection targets too; a normal explicit-ID edit is not rejected solely because an unrelated earlier allocation was removed. The original effects come from the executed reference snapshots, inspected only on failure. Matching also requires the specific property, reference outcome and discrepancy: exact result/error or history pair, or differing authored fields and record values. It does not establish the same root cause. Every attempt is evaluated twice, including the original, with at most 128 total replays; an accepted candidate must match both times. `OneMinimal` means every single deletion from the final retained batch was tried and rejected within this check and fixed bootstrap, not globally shortest. Budget exhaustion, non-reproduction, nondeterminism or unclassified observations stop the search and are reported explicitly; any reduced witness is only the last repeatedly reproduced candidate. If effects cannot be classified, or initial enrichment does not reproduce the same original failure/start/admissions/effects twice, the log instead retains a separately labeled `BDRPG_EDIT_BATCH_INCOMPLETE` raw record (including the original starting snapshot when available), not a certified replay. Unexpected generator/oracle panics likewise retain concrete commands known so far but cannot be certified/minimized as typed failures. Aggregate coverage failures are not individual trace failures.

Successful generated cases do not serialize, replay or minimize. This is sampled Rust behavior, not a Bend proof or a replacement for any existing verification gate.
