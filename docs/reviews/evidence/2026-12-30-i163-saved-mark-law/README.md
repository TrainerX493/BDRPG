# #163: the comparison with SM1's Bend model catches faults in the editor

[`the_mark_and_the_file_are_as_the_bend_model_says`](../../../../crates/editor-model/tests/saved_mark.rs) plays 80 generated histories in a real `Session` on real folders. After every move it compares the unsaved mark, the project's folder, the file there and the whole project with [SM1's Bend model](../../../../verification/saved-mark-163/README.md#the-model-and-the-real-code). It passes on the code of this branch, whose editor is that of master `b07e1284`. Made on 2026-12-30, on a 4-core x86_64 Linux machine with Rust 1.100.1, Bend 2.0.41 and Lean 4.34.0. The list and the larger run were made again on 2026-12-31, with the one wall type of [#167](https://github.com/TrainerX493/BDRPG/issues/167) and the histories that it changed. That correspondence was integrated as [master 785a6ef5](https://github.com/TrainerX493/BDRPG/commit/785a6ef5c80fbb64cf0def7555966b02a1cdbbd0). This page and its script preserve that 80-history campaign. #434 later appends eight histories; see its separate receipt.

| File | Holds |
| --- | --- |
| [faults.py](faults.py) | 47 faults in `Session`, `Project`, the records and the save. It makes one at a time and runs the test |
| [faults.txt](faults.txt) | For each fault, how many of the 80 histories differ, and the first one |

All 47 are caught by that test, 46 of them in 4 to 80 of the histories. The second line of each is another run: the broken editor plays the histories once more, the model is asked about exactly what it did then, and the two are compared. The model says no each time. So a fault isn't only caught because the editor did something else than when `histories.txt` was made. `faults.py` fails if either run finds nothing.

The other one is a save that sees too late that another program changed the file, replaces it anyway, and then says that it stopped. The test looks at the file before that program puts the old one back, and stops there. Without that look, the model would agree when it is asked anew.

| Where | Faults |
| --- | --- |
| The mark | 19, such as: only the open map counts, used numbers aren't compared, Undo doesn't compare, a new name isn't noted |
| What a save does to it | 6, such as: a save that fails takes it away, a save doesn't renew the copies |
| The project's folder | 5, such as: after Save As, Save still writes the old file |
| The project | 3, such as: Undo gives used numbers back |
| The file | 14, such as: it has no portals, the last map's number as the highest, or what was written before |

The last five lines of `faults.txt` are about the second test of that file. It fails for one more function that can change a `Session`, also a `const` one, and for an `impl` of `Session` in another file or folder, also as `crate::Session`.

**Not shown:** that the test would catch every fault. A reader that always drops Custom Surfaces and anchors gives the same project each time. With it, all 80 histories agreed. The test only failed because its list of what has to come up lacked the anchors. `the_pinned_project_file_opens_as_written_and_saves_unchanged` in [tests/project.rs](../../../../tests/project.rs) catches it.

Nor does the test notice a mark that ignores portals, anchors, Custom Surfaces and the old smooth flags (`smooth_uphill`). With all four ignored at once, all 80 histories agreed, and so did 2,400 others in [R1](https://github.com/TrainerX493/BDRPG/pull/430#issuecomment-8238550747). Today no tool changes one of these without adding or removing a floor too, so the mark still comes. Once there is a tool for portals or surfaces, the histories need it.

## A larger run

3,000 histories, the 80 among them, with 235,500 states: the editor and the model agree on all. 55,115 of the states have no mark.

## Again

To reproduce this historical campaign, from the root of a disposable clone checked out at `785a6ef5c80fbb64cf0def7555966b02a1cdbbd0`, with the pinned `bend` and this folder in `$here`:

```sh
python3 -I $here/faults.py $(command -v bend)    # 5 minutes
```

The larger run (two minutes):

```sh
export SAVED_MARK_HISTORIES=1500
cargo test --locked -p editor-model --test saved_mark -- --ignored
rm -rf target/tmp/marks && mkdir target/tmp/marks && split -a 4 -l 20 target/tmp/saved-mark.txt target/tmp/marks/
for part in target/tmp/marks/*; do bend verification/saved-mark-163/answers.bend "$part"; done > target/tmp/answers.txt
SAVED_MARK_ANSWERS=$PWD/target/tmp/answers.txt cargo test --locked -p editor-model --test saved_mark the_mark
```
