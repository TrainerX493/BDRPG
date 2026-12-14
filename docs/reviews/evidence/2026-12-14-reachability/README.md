# Reachability report evidence (2026-12-14)

Evidence for `examples/reachability.rs` and `tests/reachability.rs`, branched from master
cd838eba. The kind is traversal ([evidence policy](../../../agents/z-stack.md#evidence-by-change-kind)):
executed tests and route traces on fixed fixtures. Nothing visible changed, and master had no
reachability report, so there is no before side.

| File | What it holds |
|---|---|
| `fixture-reports.txt` | The example's output and exit status on the Cardinal and Archive fixtures, a fresh Lantern Abbey (`demo_project`), an unknown map and bad arguments. |
| `check-fixture-reports.py` | Re-runs every command in `fixture-reports.txt` and compares output and exit status: `python3 -I check-fixture-reports.py REPO ABBEY EDITED MISSING`. It runs each command without a shell, so paths with spaces work, puts back only the placeholders in each command's own arguments, so one path may start with another, and exits 1 when any output differs. |
| `stream-controls.sh` | Negative controls for the exact stdout and stderr checks in `tools/verify.sh` (R1d-02): moves the report to stderr, the error to stdout, or drops a final newline, then runs the reachability step. It works in a private temporary copy, so WORKTREE is never written, and exits 2 when a break can't be applied or built or the baseline fails. |
| `stream-controls.txt` | Its results: every break is caught with the exact checks and none without them; also the controls for `check-fixture-reports.py`. |
| `mutations.txt` | Seven deliberate breaks of the analysis and which new tests fail under each, at deab1f1. Every break is caught. |
| `mutate.py` | The script that applied them: `python3 -I mutate.py WORKTREE` in a disposable worktree. It builds in `$CARGO_TARGET_DIR` when that is set. |
| `dense-timing.txt` | Release times on filled maps and on the worst case, a one-wide winding corridor. |
| `r1-probe_review88.rs` | The R1 reviewer's probe: 3,000 random maps against an oracle that reads compiled traversal verdicts directly, and the timing maps. Copy it to `tests/probe_review88.rs` and run `cargo test --release --test probe_review88 -- --nocapture --include-ignored`. |
| `r1-mutate_review.py` | The R1 reviewer's mutation runner, with six more breaks (N1–N6): `python3 -I r1-mutate_review.py WORKTREE`, with the probe copied into that worktree's `tests/`. Its N3 names code removed by the R1c fix, so run it with `N1 N2 N4 N5 N6` on later commits. The only change from the reviewer's copy is that it builds in `$CARGO_TARGET_DIR` when that is set. |
| `r1b-review88b_probe.rs` | The R1b reviewer's probe: 10,000 random maps on two grids against a transitive-closure oracle, and a spiral timing map. Copy it to `tests/review88b_probe.rs` and run `cargo test --release --test review88b_probe -- --nocapture --include-ignored`. |
| `r1b-mutate_r1b.py` | The R1b reviewer's mutation runner (K1–K6): `python3 -I r1b-mutate_r1b.py WORKTREE TARGET_DIR`, with that probe in the worktree's `tests/`. |
| `memory.txt` | Peak memory and time on lines, a folded corridor and a filled square, before and after the R1c fix that keeps one link back per space instead of whole routes. The reports are identical. |
| `memory-probe.rs` | The probe that measured them: copy it to `tests/probe_memory.rs` and run `PROBE_MAP=line:4096 cargo test --release --test probe_memory -- --ignored --nocapture`. |
| `mutations-r1c.txt` | Every earlier mutation rerun on the R1c fix, with three new breaks of the rebuilt route. All are caught except the equivalent depth-first search. |
| `mutate-r1c.py` | The script for the new breaks, and for R1's N3 rewritten for the new code: `python3 -I mutate-r1c.py WORKTREE`, with both reviewer probes in the worktree's `tests/`. |
| `cli-mutations.txt` | The R1b reviewer's eight breaks of the example's argument handling and messages, each caught by the verify step. |
| `r1b-cli-mutate.sh` | The R1b reviewer's script that applied them: `bash r1b-cli-mutate.sh WORKTREE FUNCTIONS`, where FUNCTIONS is a file holding the `run_example`, `walk`, `reachability`, `edit_reachability_project` and `reachability_reports` functions from `tools/verify.sh`. |

Reproduce the tests with `cargo test --locked --offline --test reachability`, and the full suite
with `tools/verify.sh`. Its "reachability reports" step runs the example on both fixtures and on
an edited project whose lists aren't empty, and checks every error recorded in
`fixture-reports.txt` with its exit status: usage, an unknown command, extra arguments, a missing
directory argument, a missing directory, a non-numeric or unknown map ID, an obstructed start and a
missing start.
