# Reachability report evidence (2026-12-14)

Evidence for `examples/reachability.rs` and `tests/reachability.rs`, branched from master
cd838eba. The kind is traversal ([evidence policy](../../../agents/z-stack.md#evidence-by-change-kind)):
executed tests and route traces on fixed fixtures. Nothing visible changed, and master had no
reachability report, so there is no before side.

| File | What it holds |
|---|---|
| `fixture-reports.txt` | The example's output and exit status on the Cardinal and Archive fixtures, a fresh Lantern Abbey (`demo_project`), an unknown map and bad arguments. |
| `mutations.txt` | Seven deliberate breaks of the analysis and which new tests fail under each. Every break is caught. |
| `mutate.py` | The script that applied them: `python3 mutate.py WORKTREE` in a disposable worktree. |
| `dense-timing.txt` | Release wall times on filled 32², 64² and 128² maps. |

Reproduce the tests with `cargo test --locked --offline --test reachability`, and the full suite
with `tools/verify.sh`.
