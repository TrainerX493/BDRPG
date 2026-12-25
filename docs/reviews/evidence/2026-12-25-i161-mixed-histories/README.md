# #161: breaks and checks of the generated histories

What [the comparison with the signed models](../../../../verification/production-161/README.md) and [the coverage record](../../I161-PRODUCTION-COVERAGE.md#generated-histories) rely on. From 2026-12-25, with the game's code of `a6ce8ce`, on a 4-core x86_64 Linux machine with Rust 1.100.1, Bend 2.0.41, Node 22.24 and clang 18.

| File | Shows |
| --- | --- |
| [breaks.json](breaks.json), [breaks.txt](breaks.txt) | 82 small changes to the kernel and the editor model, each made alone against all Rust tests of the root workspace: how many tests fail, which, and the first failing line of each new one |
| [breaks-desktop.json](breaks-desktop.json), [breaks-desktop.txt](breaks-desktop.txt) | 13 more in the desktop editor, against its own tests |
| [breaks.py](breaks.py) | Makes both |

## Breaks

| Check | Notices |
| --- | --- |
| The signed models | 22 of the 82 |
| Every kind of edit | 66 of the 82 |
| A group of edits | 13 of the 82 |
| The editor's own routing | 12 of the 13 in the desktop editor |

Together they notice 91 of the 95. The other four:

- **`same-start-turns-north`:** only an older test notices. The kernel would turn the Start north when it is set again on its own floor. The editor never asks that.
- **`redo-forgets-ids`, `deleted-map-stays-unsaved`, `dialog-for-the-row`:** no test notices. By reading, none of the three changes what the editor does. A used ID is never lower after Undo, so Redo has nothing to keep. Deleting a map already marks the project as unsaved. Nothing opens another map while the Wall Height dialog is up.

Eight of the 91 are noticed by no older test: `erased-id-again-in-a-batch`, `equal-but-for-ids-is-unchanged`, `removal-any-map`, `cut-replans-nothing`, `open-keeps-the-height`, `height-refused-late`, `delete-opens-the-last-map` and `menu-redo-is-undo`.

The lists are from `0191cc7` and `a315a51`. After that, the test of a group got one more case (see below), and the 13 that it notices ran again on it alone, with the same result. Master's #361 came in later and changes no edit.

## Larger runs

One run each, in a disposable copy, with other seeds than the suite's:

| Check | Histories | Result |
| --- | --- | --- |
| The signed models | 25,240, answered by a native build of `histories.bend` | All agree |
| Every kind of edit | 3,000 longer ones, by the ignored test below | All agree |
| A group of edits | 400,000 | All agree, after a fix to the test |
| The editor's own routing | 60 | All agree |

The larger runs found two mistakes, both in the tests. The reference for every kind of edit missed pockets in pastes far out. The test of a group expected the wrong reason when an edit is wrong in two ways, an ID out of order and a surface with no width: alone it is refused for the ID, and in a group, where that ID is fine, for the surface.

## The models' answers

Made again from the questions, by Bend's evaluator and by a native build (`-o`, clang 18), they are the pinned files byte for byte. `histories.bend` gave no answer (exit 2) to a malformed line, a map that isn't there, a height for a map that isn't open, a height that isn't in R2's list, and for #196 another tile, another height and a 25th call. The new step in `tools/verify.sh` failed for a file more, a file less, a link, a changed answer, and a changed answer with its hash updated in the list.

## Again

From the root of a disposable copy, with this folder in `$here`:

```sh
python3 -I $here/breaks.py $here/breaks.json results.txt                    # an hour
python3 -I $here/breaks.py $here/breaks-desktop.json results-desktop.txt    # 50 minutes, needs Bevy's Linux packages
cargo test --locked --release -p editor-model --test mixed_map_histories -- --ignored --nocapture
```
