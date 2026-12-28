# #161: breaks and checks of the generated histories

What [the comparison with the signed models](../../../../verification/production-161/README.md) and [the coverage record](../../I161-PRODUCTION-COVERAGE.md#generated-histories) rely on. Unless it says otherwise, everything here is from 2026-12-26 and 27, on a 4-core x86_64 Linux machine with Rust 1.100.1, Bend 2.0.41, Node 22.24 and clang 18.

Most results are with the tests of `7895e66`. The third review then changed two of the tests a little, up to `93013ea`. With those are the 8 new breaks, the 18 older ones that only these two tests notice, and the larger runs of both. Every count that the two tests print stayed the same. The game's code is that of master `dc7fcf5` in both, and master `ac21817`, merged in between, changes none of it. The fourth review added a test of one group by hand, for `group-skips-a-start-on-a-floor-it-erased`: the generated groups come to that mistake only at number 12,141, and the suite makes 8,000. That result, from 2026-12-28, is with the new test and master `b7d9c57`, which changes nothing in the kernel or the editor model.

| File | Shows |
| --- | --- |
| [breaks.json](breaks.json), [breaks.txt](breaks.txt) | 131 small changes to the kernel and the editor model, each made alone against all Rust tests of the root workspace: how many tests fail, which, and the first failing line of each new one |
| [breaks-desktop.json](breaks-desktop.json), [breaks-desktop.txt](breaks-desktop.txt) | 27 more in the desktop editor, against its own tests |
| [breaks.py](breaks.py) | Makes both |

In the order of the lists:

| From | Kernel and editor model | Desktop editor |
| --- | --- | --- |
| The author | 82 | 13 |
| [The first review](../../I161-PRODUCTION-COVERAGE.md#reviews), all that it made | 25 | 10 |
| With the fixes after it | 2 | 2 |
| The second review: those that no test noticed | 8 | 2 |
| For the painted Steps and Ramps of [#358](../../PR358-shared-finishes.md) | 6 | |
| The third review: 6 that no test noticed, and 2 that the test of every kind of edit missed | 8 | |

#358 rewrote the code of two of the author's. `smooth-on-read-only-floors` has a new text, and `new-floors-get-no-finish` takes the place of `painted-floors-lose-smooth`.

## Breaks

| Check | Notices |
| --- | --- |
| The signed models | 27 of the 131 |
| Every kind of edit | 97 of the 131 |
| A group of edits | 44 of the 131 |
| The editor's own routing | 26 of the 27 in the desktop editor |

Together they notice 152 of the 158. The others:

- **`same-start-turns-north`:** only an older test notices. The kernel would turn the Start north when it is set again on its own floor. The editor never asks that.
- **`move-to-the-same-level-is-refused`:** only an older test notices. The test of a group takes the kernel's word for each edit alone, and no history of the editor asks for this move.
- **`refusal-names-the-map-only`:** only two older tests notice. The test for every kind of edit checks that a refusal is shown, not which place it names.
- **`redo-forgets-ids`, `deleted-map-stays-unsaved`, `dialog-for-the-row`:** no test notices. By reading, none of the three changes what the editor does. A used ID is never lower after Undo, so Redo has nothing to keep. Deleting a map already marks the project as unsaved. Nothing opens another map while the Wall Height dialog is up.

33 of the 152 are noticed by no older test: `erased-id-again-in-a-batch`, `equal-but-for-ids-is-unchanged`, `removal-any-map`, `cut-replans-nothing`, `open-keeps-the-height`, `height-refused-late`, `delete-opens-the-last-map`, `paste-keeps-the-drag`, `smooth-on-read-only-floors`, `late-floor-id-not-claimed`, `late-side-id-not-claimed`, `late-portal-id-not-claimed`, `late-surface-id-not-claimed`, `late-anchor-id-not-claimed`, `side-id-again-in-a-group`, `release-without-a-drag-hides-the-refusal`, `read-only-fill-keeps-the-drag`, `smooth-uphill-goes-down-too`, `menu-redo-is-undo`, `dialog-starts-from-the-first-map`, `menu-undo-always-on`, `redo-at-the-end-undoes`, `apply-shows-the-first-map`, `undo-at-the-start-redoes`, `menu-redo-always-on`, `save-key-only-on-the-shown-map`, `apply-goes-back-to-an-older-height-by-undo`, `finishes-reach-71`, `group-skips-a-finish-on-a-floor-it-erased`, `group-skips-a-portal-to-a-floor-it-erased`, `group-skips-a-side-on-a-floor-it-erased`, `group-skips-erasing-a-floor-twice` and `group-skips-a-start-on-a-floor-it-erased`.

The histories of two checks run side by side. So when a break fails several of them, the one that `breaks.txt` and `breaks-desktop.txt` name first can differ from run to run.

## What the steps have to include

Each test has a list of the steps, results and refusals that it tells apart. It fails when one of them never comes up in its fixed histories, and also when something else does. The routing test lets one more thing through: a step that changes nothing and that nobody would miss, such as opening the map that is open.

| Check | In the suite |
| --- | --- |
| The signed models | Each input with each result at least 100 times. The 24 long histories drop 1,106 steps that Undo no longer keeps, each at least one, and 151 Undos after that find nothing left |
| Every kind of edit | 78 pairs of a step and its result, and 1 to 5 maps: 446 steps end with one map, 783 with two, 2,864 with three, 2,033 with four and 2,874 with five |
| Its painted Steps and Ramps | 48 Steps turn into Ramps and 50 Ramps into Steps. 9 strokes change nothing but finishes, and 18 fills set some. A moved floor takes 24 out of reach, and 396 sides are left alone beside a stack. 306 are pasted, 77 of them turned, and 101 are cut. 540 Undos and 321 Redos bring other finishes back, counting the walk through every kept step at the end. A read-only floor keeps its own 5 times when Smooth uphill would change them |
| A group of edits | 873 new IDs that come after a higher one, in 757 of the 8,000 groups. 686 make a record, 187 are refused for another reason. 178 times that record is gone again when the group asks for its ID once more, which is refused. Each of the five kinds of ID does all three at least 10 times |
| The editor's own routing | 29 pairs of a step and its result in 600 steps. Undo and Redo, by key and from the menu, also come up with nothing left that way, both when the other way has something and when it has not |

## Larger runs

One run each, with other seeds than the suite's. The second and third are with the tests of `93013ea`, the others with those of `7895e66`:

| Check | Histories | Result |
| --- | --- | --- |
| The signed models | 25,240, 240 of them long, answered by a native build of `histories.bend` | All agree |
| Every kind of edit | 3,000 longer ones, by the ignored test below | All agree |
| A group of edits | 400,000, 38,516 of them with a late ID | All agree |
| The editor's own routing | 60 | All agree |

Earlier runs of this size, before #358, found two mistakes, both in the tests. The reference for every kind of edit missed pockets in pastes far out. The test of a group expected the wrong reason when an edit is wrong in two ways, an ID out of order and a surface with no width: alone it is refused for the ID, and in a group, where that ID is fine, for the surface.

## The models' answers

Made again from the questions, by Bend's evaluator and by a native build (`-o`, clang 18), they are the pinned files byte for byte. Two checks are from 2026-12-25, and what they are about hasn't changed since. `histories.bend` gave no answer (exit 2) to a malformed line, a map that isn't there, a height for a map that isn't open, a height that isn't in R2's list, and for #196 another tile, another height and a 25th call. The new step in `tools/verify.sh` failed for a file more, a file less, a link, a changed answer, and a changed answer with its hash updated in the list.

## Again

From the root of a disposable copy, with this folder in `$here`:

```sh
python3 -I $here/breaks.py $here/breaks.json results.txt                    # an hour
python3 -I $here/breaks.py $here/breaks-desktop.json results-desktop.txt    # 80 minutes, needs Bevy's Linux packages
cargo test --locked --release -p editor-model --test mixed_map_histories -- --ignored --nocapture
```
