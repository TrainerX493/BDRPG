# Shortcut replay · #45

Open the [native evidence](https://github.com/TrainerX493/BDRPG/tree/a8a1b7d8dfc17d0dda2413d12a6488ccbc310e87/pr-65) for the three screenshot pairs, capture settings, executable hashes and instructions. The original R1 check used [50e0138](https://github.com/TrainerX493/BDRPG/tree/3011c2ebe9da9277a2d4f04209d429cc2542c0ac/branch-p2-i45-rebind), **not** the corrected release. [Checks](checks.log) include the input sequence, selected output and raw log hashes. Only synthetic data was used.

## Reproduce the mixed input failure

Use the [project toolchains, offline build and memory cap](../../../development/WORKFLOW.md#developer-setup) in a clean checkout on Linux. These replay tools require disposable archives below `~/.cache/bdrpg`, not a worktree. Keep the target inside the isolated archive. From the project root, run the following under the cap:

```sh
set -eu
p="$PWD/docs/reviews/evidence/2026-12-12-shortcuts"
d=$(mktemp -d "$HOME/.cache/bdrpg/probe-i45-XXXXXXXX")
unset CARGO_TARGET_DIR
for side in before after; do
    rev=50e013863b45888955a0e54b1ba32148bc4bbf7d
    if test "$side" = after; then rev=d8960d6735440b0e76754ba3cf77bc9c91fcbc4a; fi
    mkdir "$d/$side"
    git archive "$rev" | tar -x -C "$d/$side"
    python3 -IB "$p/review.py" "$d/$side" "$side"
done
python3 -IB "$p/replay.py" "$d/after"
```

- [review.py](review.py) injects the R1 event stream from [extra.rs](extra.rs) and [pipeline.rs](pipeline.rs) into a temporary copy. A passing Rust test prints observations. The script **also** checks those observations. Ctrl+Z, rebound J and Esc in the same update as a drag changed the saved tile or added new ones in memory. With the correction, the disk and the in-memory tile, ID, revision and clean flag remain intact. Both split and batched releases matter.
- The same probe sends Ctrl+AltGraph+A as `ą`, then E. The earlier result was just `e`, the new one `efbwąeąe`. Inspect the two additional printed map results: Super+E and unidentified Shift+E must report Floor, not Erase. The extra [text controls](text-chords-probe.rs) cover text entry, ordinary shortcuts and recording. These are synthetic events, not a physical keyboard-layout survey.
- [replay.py](replay.py) changes one guard per targeted test in a temporary copy. The expected result is **twelve failures at the predicted assertions and four controls passing**, not merely a nonzero exit. The script checks source hashes, assertions and test identities.
- Run the unmodified desktop tests and `tools/verify.sh` and `tools/verify-desktop.sh` separately. In the editor, pick a different brush immediately after clicking the map: it must not turn the old click into a new edit. Reopen the disposable project and verify the saved data.

## Retest R1b (key identity and click order)

From the same shell, keep the private scratch layout. Copy the scripts **beside**, not inside, the archives. The first release test must fail on `4e4c877` at `(2, Erase)`: the ordinary release preserves clean revision 1 and both history directions, but releasing Digit1 as ! and pressing 1 again during the drag gives dirty revision 3 with IDs 1, 3 and 4 and no Redo. Auto-repeat activates Erase. On `d8960d6` both kinds of release must retain revision 1 and just ID 1. Repeating after Shift-up must leave Floor selected.

```sh
cp "$p/release.py" "$p/release.rs" "$d/"
mkdir "$d/second"
git archive 4e4c87709fa43a6c22292ffc52963a4e1c328309 | tar -x -C "$d/second"
if python3 -IB "$d/release.py" "$d/second"; then exit 1; fi
grep -F 'left: (2, Erase)' "$d/release.log"
python3 -IB "$d/release.py" "$d/after"
python3 -IB "$p/panel_replay.py" "$d/second"
python3 -IB "$p/panel_replay.py" "$d/after"
cat "$p/text-chords-probe.rs" >> "$d/after/desktop/src/shortcuts.rs"
cargo test --manifest-path "$d/after/desktop/Cargo.toml" --locked --offline --release text_chord_probe -- --test-threads=1 --nocapture
```

[panel_release.rs](panel_release.rs) checks 18 click histories. With Erase active, clicking Floor then an occupied tile in the same update used to erase the tile. A first attempt to guard only the button press still missed a release and a map click together in the *next* update. Check both orders, split release, hover only and a genuinely later edit. The correction rejects the ambiguous edit without inventing a button click. If a choice was dropped, check the highlighted tool.

[panel_replay.py](panel_replay.py) must itself exit successfully both times. The first run requires exactly six stale edits and twelve working controls on `4e4c877`. The second requires all 18 correct on `d8960d6`. It checks the sources, test status and every row, not just the exit code.

**Negative control for the guide.** With Erase selected, click an occupied tile, click Floor and move 28 points above the button in the same egui pass. The original erase can happen and the brush click can be missed. Repeating with only four points of movement, or holding the final movement for the next update, suppressed that edit and selected Floor. See the `trailing-` rows in [checks.log](checks.log), including the pre-shortcut baseline. No earlier map click may be reinterpreted with a later brush. Six cases in the private 68-case matrix contradicted the original, stronger *always skip* expectation, not this rule. The guide now asks the user to check both the map and the highlighted brush before retrying.

## Cost

[Alternating measurements](paired.log), Intel Iris Xe, private Wayland session, dense 128×128, 1366×768, view `64,64,4`. On the corrected build, p95 pan was 1.82–1.83 ms, drag 1.78–1.88 ms and commit-to-view 47.53–47.86 ms. These are two samples per test, not a claim of faster editing. The log retains the much slower release frames and the five-second idle CPU measurement. The existing synchronous compile stall remains tracked under #28.
