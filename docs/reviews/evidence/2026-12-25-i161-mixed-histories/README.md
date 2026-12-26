# #161: breaks and checks of the generated histories

What [the comparison with the signed models](../../../../verification/production-161/README.md) and [the coverage record](../../I161-PRODUCTION-COVERAGE.md#generated-histories) rely on. From 2026-12-25 and 26, at `2631663`, with the game's code of `e392587`, on a 4-core x86_64 Linux machine with Rust 1.100.1, Bend 2.0.41, Node 22.24 and clang 18. What comes after `2631663` changes documents only.

| File | Shows |
| --- | --- |
| [breaks.json](breaks.json), [breaks.txt](breaks.txt) | 109 small changes to the kernel and the editor model, each made alone against all Rust tests of the root workspace: how many tests fail, which, and the first failing line of each new one |
| [breaks-desktop.json](breaks-desktop.json), [breaks-desktop.txt](breaks-desktop.txt) | 25 more in the desktop editor, against its own tests |
| [breaks.py](breaks.py) | Makes both |

The first 82 and 13 are the author's. The next 25 and 10 are the [first review's](#reviews), all that it made. The last two in each file came with the fixes.

## Breaks

| Check | Notices |
| --- | --- |
| The signed models | 27 of the 109 |
| Every kind of edit | 83 of the 109 |
| A group of edits | 31 of the 109 |
| The editor's own routing | 24 of the 25 in the desktop editor |

Together they notice 128 of the 134. The others:

- **`same-start-turns-north`:** only an older test notices. The kernel would turn the Start north when it is set again on its own floor. The editor never asks that.
- **`move-to-the-same-level-is-refused`:** only an older test notices. The test of a group takes the kernel's word for each edit alone, and no history of the editor asks for this move.
- **`refusal-names-the-map-only`:** only two older tests notice. The test for every kind of edit checks that a refusal is shown, not which place it names.
- **`redo-forgets-ids`, `deleted-map-stays-unsaved`, `dialog-for-the-row`:** no test notices. By reading, none of the three changes what the editor does. A used ID is never lower after Undo, so Redo has nothing to keep. Deleting a map already marks the project as unsaved. Nothing opens another map while the Wall Height dialog is up.

17 of the 128 are noticed by no older test: `erased-id-again-in-a-batch`, `equal-but-for-ids-is-unchanged`, `removal-any-map`, `cut-replans-nothing`, `open-keeps-the-height`, `height-refused-late`, `delete-opens-the-last-map`, `floor-mark-is-the-last-id`, `paste-keeps-the-drag`, `smooth-on-read-only-floors`, `menu-redo-is-undo`, `dialog-starts-from-the-first-map`, `menu-undo-always-on`, `redo-at-the-end-undoes`, `apply-shows-the-first-map`, `undo-at-the-start-redoes` and `menu-redo-always-on`.

## What the steps have to include

Each test has a list of the steps, results and refusals that it tells apart. It fails when one of them never comes up in its fixed histories, and also when something else does. The routing test lets one more thing through: a step that changes nothing and that nobody would miss, such as opening the map that is open. Taking Save, Cancel or a paste with nothing copied out of the generator now fails the test for every kind of edit.

| Check | In the suite |
| --- | --- |
| The signed models | Each input with each result at least 100 times. The 24 long histories drop 1,106 steps that Undo no longer keeps, each at least one, and 151 Undos after that find nothing left |
| Every kind of edit | 78 pairs of a step and its result, and 1 to 5 maps: 399 steps end with one map, 632 with two, 1,264 with three, 978 with four and 1,227 with five |
| A group of edits | 856 new IDs that come after a higher one, in 591 of the 8,000 groups. 670 make a record, 186 are refused for another reason. Each of the five kinds of ID does both at least 20 times |
| The editor's own routing | 29 pairs of a step and its result in 300 steps. Undo and Redo, by key and from the menu, also come up with nothing left that way, both when the other way has something and when it has not |

## Larger runs

One run each, in a disposable copy, with other seeds than the suite's:

| Check | Histories | Result |
| --- | --- | --- |
| The signed models | 25,240, 240 of them long, answered by a native build of `histories.bend` | All agree |
| Every kind of edit | 3,000 longer ones, by the ignored test below | All agree |
| A group of edits | 400,000, 29,397 of them with a late ID | All agree |
| The editor's own routing | 60 | All agree |

Earlier runs of this size found two mistakes, both in the tests. The reference for every kind of edit missed pockets in pastes far out. The test of a group expected the wrong reason when an edit is wrong in two ways, an ID out of order and a surface with no width: alone it is refused for the ID, and in a group, where that ID is fine, for the surface.

## The models' answers

Made again from the questions, by Bend's evaluator and by a native build (`-o`, clang 18), they are the pinned files byte for byte. `histories.bend` gave no answer (exit 2) to a malformed line, a map that isn't there, a height for a map that isn't open, a height that isn't in R2's list, and for #196 another tile, another height and a 25th call. The new step in `tools/verify.sh` failed for a file more, a file less, a link, a changed answer, and a changed answer with its hash updated in the list.

## Reviews

| Round | Reviewed | Verdict |
| --- | --- | --- |
| R1 | `e4896071` | [CHANGES REQUIRED](https://github.com/TrainerX493/BDRPG/pull/363#issuecomment-8079192403): one Medium, five Low and one suggestion. The Medium: a group whose new IDs come out of order was accepted without a look at the map. Eleven of the review's 35 breaks got past the new tests. All points are taken. The new tests now notice 33 of the 35 |

## Again

From the root of a disposable copy, with this folder in `$here`:

```sh
python3 -I $here/breaks.py $here/breaks.json results.txt                    # an hour
python3 -I $here/breaks.py $here/breaks-desktop.json results-desktop.txt    # 75 minutes, needs Bevy's Linux packages
cargo test --locked --release -p editor-model --test mixed_map_histories -- --ignored --nocapture
```
