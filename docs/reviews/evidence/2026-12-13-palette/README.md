# Quick Tool Palette replay · #50

The [pinned native evidence](https://github.com/TrainerX493/BDRPG/tree/064b4bfb84e1898bed2654d2966df6419123592c/pr-66) shows the original and new editor at 1× and 1.5×. See CAPTURE.md there for the editor hashes, setup and physical replay steps. The [first capture set](https://github.com/TrainerX493/BDRPG/tree/e16f4fb7c7e114eed7329ea6d32079d8be3864f3/branch-p2-i50-quick-tool-palette) belongs to `0ceeec4`, not the corrected source. The release rerun reproduced all 124 palette PNGs exactly; the corrected input behavior is visible in the event tests, not those screenshots.

## Reproduce the review findings

Use the [offline toolchains and process cap](../../../development/WORKFLOW.md#developer-setup). Run the following sequentially under the cap, from a clean checkout. These scripts use disposable copies and will build the release tests. Only synthetic maps are involved. With cold targets, allow time for four builds.

```sh
set -eu
p="$PWD/docs/reviews/evidence/2026-12-13-palette"
d=$(mktemp -d "$HOME/.cache/bdrpg/probe-i50-XXXXXXXX")
mkdir "$d/tmp" "$d/config"
export TMPDIR="$d/tmp" XDG_CONFIG_HOME="$d/config"
for side in before after; do
    rev=0ceeec48a5259e0725a3ba6ade35d1c00b13613b
    if test "$side" = after; then rev=16917e04b5750c2e8012402026b53b612cc25d22; fi
    mkdir "$d/$side"
    git archive "$rev" | tar -x -C "$d/$side"
    code=0
    (cd "$d/$side" && CARGO_TARGET_DIR="$d/$side/desktop/target" python3 -IB "$p/cancel.py") >"$d/$side.log" 2>&1 || code=$?
    test "$(grep -c 'ok=' "$d/$side.log")" = 36
    if test "$side" = before; then
        test "$code" = 101
        test "$(grep -c 'ok=false' "$d/$side.log")" = 16
        grep -q 'missed cancellations' "$d/$side.log"
    else
        test "$code" = 0
        test "$(grep -c 'ok=true' "$d/$side.log")" = 36
    fi
done
unset CARGO_TARGET_DIR
mkdir "$d/r1b"
git archive 13bd0a459f321528a59dac89ef5b89f2e996bf50 | tar -x -C "$d/r1b"
code=0
(cd "$d/r1b" && python3 -IB "$p/releases.py") >"$d/r1b.log" 2>&1 || code=$?
test "$code" = 101
grep -q 'tested=138, deviations=36' "$d/r1b.log"
(cd "$d/after" && python3 -IB "$p/releases.py") >"$d/recheck.log" 2>&1
grep -q 'tested=138, deviations=0' "$d/recheck.log"
mkdir "$d/r1c"
git archive 7b2e51a8f90330d93f09581284323b90f9c0df8d | tar -x -C "$d/r1c"
code=0
(cd "$d/r1c" && python3 -IB "$p/pin.py") >"$d/r1c.log" 2>&1 || code=$?
test "$code" = 101
grep -q 'tested=64, deviations=16' "$d/r1c.log"
(cd "$d/after" && python3 -IB "$p/pin.py") >"$d/exclusive.log" 2>&1
grep -q 'tested=64, deviations=0' "$d/exclusive.log"
python3 -IB "$p/check.py" --run "$d/after"
python3 -IB "$p/replay.py" "$d/after"
```

- [cancel.py](cancel.py) attaches [the 36-case probe](cancel.rs) to a temporary copy of the workspace test. It reconstructs the exact fragment's trailing blank line and checks its digest. Test both the rebound J and right-click. The 16 changed outcomes in [checks.log](checks.log) include selecting Erase while dismissing the grid and toggling Exterior walls on a saved map with Redo available. The other 20 controls matched. A fresh click is a separate action.
- [Original focus and history traces](observations.log) include a right release opening a palette across focus loss. [check.py](check.py) uses [events.rs](events.rs) to send 62 sequences at each scale through the Bevy systems. It compares the tool, exact dungeon, revision, history, dirty state, save/reopen and the next independent click. A shortcut during a drag cancels it, while deliberate Undo or Redo from an open palette can still operate.
- [releases.py](releases.py) reruns [R1b](releases.rs) in a temporary package. Drag off Erase and back, release and click Wall in the same update. Only the second click qualifies. The same problem appeared after long holds. On `13bd0a4` there were 20 unintended Erase picks, eight history changes during drags and eight interrupted right clicks that reopened the palette. The test also retains intentional first picks and split-release controls. See [the earlier captures](https://github.com/TrainerX493/BDRPG/tree/9508a30747ee0e2268e3624a1cc020d38545fc07/pr-66) for that revision.
- [pin.py](pin.py) runs [R1c](pin.rs). With Edit open, press the rebound J over the map. Click the map, then move over Undo before the next update. On [`7b2e51a`](https://github.com/TrainerX493/BDRPG/tree/6bb3ff4426d8d8c6dd77c7b066ef5b659aa07b48/pr-66), both menus stayed live and the click could undo and repaint the map. Twelve cases changed history or content. Four opened the palette on a cancelled right release batched with a new press. All 48 controls passed. Now all 64 pass, including opening Edit again and deliberately choosing Undo or Redo.
- [replay.py](replay.py) makes a temporary **combined mutant**. It removes eight protections at once, including per-gesture eligibility, drag classification, menu exclusion and delayed secondary-release cancellation. It requires failures at eight named assertions and all 14 other controls to pass. Build errors, unrelated failures and changes to the original sources fail the replay.

## Remaining right-click cases

[R1d](https://github.com/TrainerX493/BDRPG/pull/66#issuecomment-7669403140) passed the visible-grid dismissal and all 362 cases above. Two low-priority observations remain. [right.py](right.py) replays the [40 relevant rows](right.rs) extracted from the independent 444-case run. [observed.txt](observed.txt) preserves the original observations. These are not an additional green suite.

Run this diagnostic after the other commands in the same shell. On the reviewed revision the inner test should **fail** on 10 rows (five at each scale). A build error or different count is not the expected reproduction.

```sh
code=0
(cd "$d/after" && python3 -IB "$p/right.py") >"$d/right.log" 2>&1 || code=$?
test "$code" = 101
grep -q 'tested=40, observations=10' "$d/right.log"
grep -q 'right-button regressions:' "$d/right.log"
```

- **L3.** After cancelling a held right button, batch its release, a second right drag out and back, release and a fresh left click in one update. The rejected right drag can open the grid, consuming the left click.
- **L4.** Moving off the map immediately after releasing right can suppress the grid. Compare `0{ }1` and `0{ } 1` in the recorded trace for the 64-point anchor shift. Those two rows test opening, not anchor precision.

Neither observation caused an unintended history operation. A different pre-existing issue with a moving pointer and the Exterior walls checkbox **before** a palette becomes visible belongs to the #46 workspace controls.

## Cost

[Two runs per build and action](paired.log) used the same 128×128 map, view `64,64,4`, Intel Iris Xe and isolated Wayland session at 1366×768. The corrected run had p95 1.78–1.94 ms for pan, 1.90–2.30 ms for paint drag and 48.27–57.42 ms from commit to view. The paint frame metric including release remained 40.84–41.86 ms p95 (40.96–41.15 ms before), above 16.7 ms. See the paired log for the current baseline and idle CPU cost. This does not address the synchronous release stall in #28 or measure physical mouse or touchpad feel.
