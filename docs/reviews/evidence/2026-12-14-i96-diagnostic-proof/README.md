# Which diagnostic stays selected? · #96

[The owner decision](https://github.com/TrainerX493/BDRPG/issues/96#issuecomment-7711510531) approves the [declaration](../2026-12-14-i96-journal/identity/identity_law.bend) (`c30acc5400327bd9aaa3c52118f519e5d29abe2e85c6665281061408cec9f5a8`) and the [eight-input manifest](../2026-12-14-i96-journal/identity/UNSIGNED.sha256) (`d310f980e24142da2e935eec9b15026c2883a0c890784c7ea833e29ac59d37ee`), both SHA-256. An agent relayed the decision. The earlier research still says “unsigned”: changing even that text would change an approved input. Check those two digests against the decision, not against a regenerated list. A new proof or checker revision needs review; changing any approved input needs new approval.

| Check | Result |
|---|---|
| Same declaration at `fd94d49`, no proof | Exit 1, one TODO |
| [Proof](../../../../verification/diagnostic-identity/proof.bend) at `bff18ec8c7d0752aca921c840a58dcf8466c734c` | Bend 2.0.40 and a kernel built with Lean 4.34.0 both accept the full equality. [Exact translated type and digest](kernel.txt), 211 definitions. |
| Substitute reflexivity for the translated final body | The kernel rejects it at the theorem itself. |
| Score subjects like related rows in a proof helper | The front end rejects `order`. This breaks the proof, not the statement. |
| Drop the destination from neighbour equality in a disposable model | The front end rejects `direction`. The [concrete counterexample](../2026-12-14-i96-journal/identity_checks/integrity.txt) selects 2→3 rather than 2→4. |
| [Source controls](pins.txt) | Fourteen single-byte additions and one unlisted proof module rejected. |

## Reproduce

From the repository root in Bash on x86-64 Linux with Python 3.14, [Bend 2.0.40](../../../FORMAL-VERIFICATION.md#checker-verdict) and the locked offline Rust setup. Point `BEND_HOME` at the unpacked tree containing `bin/bend` and `bend2`. Use the **direct** Lean 4.34.0 toolchain on PATH: the replay sets a fresh HOME. The command below uses a local installation. Run serially.

```bash
set -euo pipefail
export BEND_HOME="$HOME/.cache/bdrpg/bend-home" BEND_NO_TELEMETRY=1
export ELAN_HOME="$HOME/.cache/bdrpg/elan" CARGO_BUILD_JOBS=2
export PATH="$ELAN_HOME/toolchains/leanprover--lean4---v4.34.0/bin:$PATH"
run() { systemd-run --user --scope --quiet -p MemoryMax=6G -p MemorySwapMax=0 -- "$@"; }
e=docs/reviews/evidence/2026-12-14-i96-diagnostic-proof
kit="$PWD/docs/reviews/evidence/2026-12-14-i96-journal"
proof=verification/diagnostic-identity/proof.json
digest=9fab7a9e62421c01812f4064cf89f756adb7149df781c33b4a147fd1b3de3904
run tools/verify.sh
run python3 -IB "$e/pins.py" "$proof" "$digest" | cmp - "$e/pins.txt"
run python3 -IB tools/check-bend-law.py "$proof" "$digest" --kernel | cmp - "$e/kernel.txt"

(cd "$BEND_HOME"; echo '2ec354c0cdb2fde2d397999aa3753d80777737e3f917b4bc4d788698db0789c9  bend2/effs/write.js' | sha256sum -c -)
for name in observe variants integrity; do
  run python3 -IB "$kit/identity_checks/$name.py" "$kit/identity" | cmp - "$kit/identity_checks/$name.txt"
done
run python3 -IB "$kit/independent/independent-catalogues.py" "$kit" | cmp - "$kit/independent/independent-catalogues.txt"
run python3 -IB "$kit/archive.py" docs/reviews/evidence | cmp - "$kit/archive.txt"
for profile in debug release; do
  opts=()
  if [[ "$profile" == release ]]; then opts=(--release); fi
  run cargo test --manifest-path desktop/Cargo.toml --locked --offline "${opts[@]}" -- --test-threads=1 \
    workspace::diagnostics::tests::map_tabs_keep_the_directed_problem_when_inspecting_its_destination \
    workspace::diagnostics::tests::map_tabs_restore_the_explicit_diagnostic_when_widening_a_filter
done
```

`tools/verify.sh` checks the [replay manifest](../../../../verification/diagnostic-identity/proof.json), approved repository files and proof modules without invoking Bend. The replay manifest binds the translated type and bytes, controls and source digests; it is not an owner signature. `--kernel` also checks Base, BendTT source and executable, stages exact files together under flat paths, runs the verdict, verifies the emitted bytes and submits them directly to the newly built kernel. It mutates disposable copies only and requires the restored proof to pass. The [checker trust limits](../../../FORMAL-VERIFICATION.md#trust) include the translation and build chain.

## Separate observations

The two Bend definitions and Python observer agreed on [159 histories](../2026-12-14-i96-journal/identity_checks/observe.txt), 921 observations, plus [six hand-calculated histories](../2026-12-14-i96-journal/independent/independent-catalogues.txt), 42 observations. All [five wrong variants](../2026-12-14-i96-journal/identity_checks/variants.txt) changed the expected fields. This bounded execution uses the JavaScript evaluator, not the kernel.

Both [Rust tests](../../../../desktop/src/workspace/diagnostics/tests.rs#L196) check the same visible choices as the first two projections: 21→22 with Tile Space #22 inspected, and Start → Floor → Start at #11 while changing filters. Require **two** passes per profile at scales 1 and 1.5. The [archive comparison](../2026-12-14-i96-journal/history.md) joins only previously recorded fields. These are panel tests and label comparisons, not native input replay, general Rust equivalence or a proof about transactions.

## Independent negative control

[The reviewer’s counterexample](refute.bend) picks the **second** of two rows with the same subject and different destinations. When the page is published again, a ledger that ignores the destination selects 0→1 instead of 0→2. Both displays end on the same empty page one entry later.

[Run the control](refute.sh) with `bash docs/reviews/evidence/2026-12-14-i96-diagnostic-proof/refute.sh` from the repository root after the replay above. It uses the same tools in a new directory. Against the approved pair the attempted contradiction fails at `refute`: the third observation has the right destination on both sides. Against a **disposable** destination-blind ledger the contradiction checks, including a direct replay with a fresh kernel. That refutes the full list equality for the altered model rather than merely breaking its proof. Neither control enters the approved statement or its proof.
