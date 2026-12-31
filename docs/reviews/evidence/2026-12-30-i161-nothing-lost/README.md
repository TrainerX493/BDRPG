# #161: breaks of the game's code against NL1's model

What [the comparison with the model of NL1](../../../../verification/nothing-lost-161/README.md#the-model-and-the-real-code) relies on. Made on 2026-12-30, on a 4-core x86_64 Linux machine with Rust 1.100.1, Bend 2.0.41 and Lean 4.34.0. The game's code is that of master `b07e1284`. The kernel and the editor model are the same there as in `d98c7999`.

| File | Shows |
| --- | --- |
| [breaks.json](breaks.json), [breaks.txt](breaks.txt) | 138 small changes to the kernel, the editor model and the project file, each made alone, and what the tests of `nothing_lost` then say first |
| [breaks.py](breaks.py) | Makes the second from the first |

Every one is noticed, 131 of them by the model's answers alone (`model:` in the list): after a step the test compares every map with the model first, and only then checks anything else.

17 of them came with the fixes after [review R1](https://github.com/TrainerX493/BDRPG/pull/429#issuecomment-8238147387): the 16 from `redo-keeps-5-steps` to `a-stroke-that-is-let-go-costs-redo`, and `fill-adds-two-million-floors`. The test of before missed all of them.

| Law | Changed |
| --- | --- |
| 1. Nothing else goes | Erase takes the floor above or below, a side that a floor still holds, every portal, the Start from any floor, the anchors or finishes of other floors, every older ramp request, the Custom Surfaces. A floor that comes to another height loses its wall, door, opening, portals, finishes, Start, anchors or older request, takes a shared side with it, overwrites a side in its way, or gets a new number. Floor moves a floor from 0.71 away, or one that can't be edited. Floor, "Finish only" or Smooth uphill changes other Steps and Ramps. A drawn side changes the one across, and one that is drawn over gets a new number or goes. A Paste puts its side or its floor in place of another. The Start turns or moves by itself, or keeps its old facing when it is set on another floor. A setting changes another one. A refused change keeps its first half, or takes portals or finishes |
| 2. What you pick is gone | Erase does nothing, or only moves the floor away. Delete leaves the picked sides, or a picked floor |
| 3. Everything has what it needs | Erase leaves the sides, a portal, the Start, the anchors, the older request or the finishes of the erased floor |
| 4. It all comes back | Undo, Redo, saving and opening each forget each kind: sides, portals, finishes, the Start, its facing, older requests, anchors and Custom Surfaces, floors, sizes, Auto Wall. Saving and opening forget the notes of another version too. Undo goes back 49 or 51 steps, or two at once. A change leaves something to redo, or a change of nothing is a step. Redo keeps 5, 20 or 49 steps, or leaves only 20 or 49 to undo. Undo and Redo have 50 steps together, or all maps do. Old steps of Redo lose their portals. A change of nothing, a stroke that is let go, saving, opening, adding or deleting a map, or a change on another map costs Redo |
| `-`. The laws say nothing, but the test does | A brush, a rectangle, a fill or a selection reaches too far. A fill goes through walls or takes other heights. Of two near floors, Floor takes one. Floor leaves one at 0.70. Ctrl keeps no axis. A copy leaves the doors out, a turned one swaps the ends of its portals, a pasted floor has no older request. A height that can't be edited is edited. A Fill adds two million floors. Undo during a stroke undoes a change. Deleting a map deletes another too |

The other seven:

| Changed | What notices it |
| --- | --- |
| `erase-leaves-the-older-request`, `erase-leaves-the-finishes` | The game's own code, which stops when it looks for the erased floor |
| `a-change-leaves-something-to-redo` | The same, at the next Redo |
| `a-change-of-nothing-is-a-step` | The test hears that something changed, and nothing did. The next Undo would show it too |
| `floor-moves-one-that-cant-be-edited` | A short test by hand. The model has no height that can't be edited |
| `fill-adds-two-million-floors` | Another one. The model takes a Fill of any size |
| `deleting-a-map-deletes-another-too` | The test knows which maps there have to be. The model has one map |

- **The game's own 0.70 and 1.2** (`the-game-says-*`): the test puts its floors at heights that come from these numbers, so the first map already differs from the pinned one, and the test that compares them with the page fails too. [The histories made again](#when-the-histories-are-made-again) show that the model then still disagrees about 0.70.
- **"At the start"** in the list: the game's own code makes the project that a history begins with, and saves and opens it. So a break in that is seen before the first step.
- **`undo-forgets-*` and `redo-forgets-*`** leave that kind as it was before the Undo or the Redo, and the facing at North.
- The histories run side by side. When several fail, the one that `breaks.txt` names can differ from run to run.

## When the histories are made again

Whoever changes the game's 0.70 finds that the pinned histories no longer fit, and may make them again. That doesn't hide the change. With 0.71 or 0.69 in the game and new histories, the test failed again, on each of four cores and by the 62nd step at the latest: the game moves other floors than the model, or connects others. The model has no 1.2, so there only the page and the pinned heights show a change.

## A larger run

In two runs of more histories the editor and the model agree after every step, and no map is ever out of order:

- 2,000 histories with the seeds 1000 to 2999: 8,963 maps, and 430,043 steps asked of the model. That was the test before the fixes after review R1.
- 750 with the seeds 3000 to 3749: 3,377 maps, and 167,153 steps. This is the test as it is now, in 15 parts of 50 histories. The first two of each part have the long endings of Undo and Redo. In nine parts one rare case of the list never came up, an anchor that goes when the project is opened again without saving.

## Again

From the root of a disposable copy, with this folder in `$here`:

```sh
python3 -I $here/breaks.py $here/breaks.json results.txt    # 15 minutes
```

For the larger run, change `HISTORIES` in `crates/editor-model/tests/nothing_lost/mod.rs`, and [make the answers again](../../../../verification/nothing-lost-161/README.md#the-model-and-the-real-code).
