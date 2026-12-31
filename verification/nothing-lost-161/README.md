# Nothing gets lost (#161)

**Not signed yet.** Four Bend laws about a model of what the map editor does to one map, all proved for every map and every history. [NL1](laws/NL1.md) has the exact laws, what they leave out, and where the model and the game differ. They say that only Erase takes something away, and then only what was picked and what needs something that is gone, that what was picked is really gone, that everything has what it needs and a place of its own, and that Undo, Redo and opening bring back exactly what was there. They go by a thing's number, so they need [ID1](../given-numbers-161/README.md) beside them. They prove nothing about the Rust code, which is [compared with the model](#the-model-and-the-real-code) on 16 generated histories instead.

| File | Holds |
| --- | --- |
| [subject.bend](subject.bend) | The model: a map with its Undo and Redo, what the tools ask for, and one step at a time |
| [statements.bend](statements.bend) | What the words of the laws mean, and the laws. They go by what the user asked for and what is on the map, never by what the model keeps for Undo |
| [facts.bend](facts.bend), [things.bend](things.bend), [order.bend](order.bend) | Facts about numbers and about lists of things, and two ways to change a map that is in order and leave it in order |
| [erase.bend](erase.bend) | Laws 1, 2 and 3 for one Erase |
| [lift.bend](lift.bend), [paint.bend](paint.bend) | Laws 1 and 3 for one Floor stroke: the floors that come to another height, and their sides, then the new floors and the Steps and Ramps |
| [tools.bend](tools.bend), [paste.bend](paste.bend) | Laws 1 and 3 for one change with any other tool |
| [undo.bend](undo.bend) | Law 4 for every history |
| [proof.bend](proof.bend) | The four laws, from these |
| [maps.bend](maps.bend), [examples.bend](examples.bend) | Small maps, and short stories with ends worked out by hand. The four laws are applied to one, with the premises of laws 1, 2 and 3 met |
| [controls/](controls/controls.py) | 44 broken models, each with a history that makes a law false, and weakened definitions |
| [replay.py](replay.py) | Runs the kernel directly on the pinned books, and on five wrong proofs |
| [answers.bend](answers.bend), [histories.txt](histories.txt) | A program that runs the model on histories, and its answers |

## The model and what it stands for

| In the model | In the code |
| --- | --- |
| `Floor`, `Side`, `Portal`, `Finish`, `Start` | Floors, painted sides with their sort, portals, painted Steps and Ramps, the Start with its facing |
| `Hung` | Anchors of a floor, and older ramp requests (`smooth_uphill`) |
| `Alone` | Custom Surfaces and their anchors, each size of the map, its subgrid, Auto Wall, and the notes of another version in the file |
| `Erase` | The Erase brush, a fill on a floor, Delete and Cut. Also the brush in the code that takes sides away (`Tool::Clear`), for which there is no button |
| `Paint` | The Floor brush, which moves floors that are near, and a fill that adds floors and moves none |
| `Draw` | Wall, Door and Clear |
| `Connect` | Floor's "Finish only", and Smooth uphill |
| `Begin`, `Face`, `Set`, `Paste` | Set start here, the Start's facing, the wall height and Auto Wall, Paste |
| `None` from `made` | A change that the game refuses: nothing happens |
| `Undo`, `Redo` | `UndoLog::undo` and `redo` |
| `Reopen` | `Session::save` and then `Session::open` |

## Checks

With the pinned [Bend 2.0.41 and Lean 4.34.0](../toolchains/bend-2.0.41/README.md), on Linux x86_64. `bend`, `base.bend` and the built kernel match that lock.

| Entry | `--verdict` | Emitted book | Definitions | Kernel run on the book |
| --- | --- | --- | --- | --- |
| `proof.bend` | ALL PROOFS CHECK | `21f98917c10ebe02506edde2d90e93f6632503e0929ed744a2d8a942e189f7a1` | 485 | ALL PROOFS CHECK |
| `examples.bend` | ALL PROOFS CHECK | `44cc408e51eedd962da7b61b75a04054c43d94830397b712b592558e1e5c7842` | 596 | ALL PROOFS CHECK |

`answers.bend` also gets ALL PROOFS CHECK from `--verdict`. There is no `@unsafe` definition, foreign code or `?` placeholder. In a copy of the first book, five wrong proofs are refused by the kernel, at the law and for what they claim:

- law 1, by the proof for a map to which nothing was done before
- law 2, by the proof for an Erase that picks nothing
- law 2, by the proof for the map at the start
- law 3, from the start being in order, with no history
- law 4, by the proof for a map to which nothing was done

`python3 -IB replay.py BEND KERNEL` runs all of this but the second column.

### Broken models

For each of these, `controls/` changes the model and proves the law itself false, from one written-out history. The proof checks against the changed model, with the kernel too, and not against the real one. [law_is.bend](controls/law_is.bend) shows, with the real proofs, that the claims that are refuted are the laws. `python3 -IB controls/controls.py BEND verdict` runs them. Most begin on a map with two floors beside each other at height 0, a door between them, a wall, a portal, a Ramp, the Start and an anchor.

| Law | Changed | What happens |
| --- | --- | --- |
| 1 | Erase takes the floors above and below too | a floor at 0 and one at 0.90, erase the lower one |
| 1 | Erase takes a floor beside the erased one | erase the second floor |
| 1 | A side that two floors share goes with one of them | erase the second floor: the door goes |
| 1 | Any Erase takes every portal | three floors, erase the one without a portal |
| 1 | A floor that comes up loses its wall | paint the first floor at 0.10 |
| 1 | A door between two floors comes up with one of them | the same |
| 1 | A floor that comes up loses its portals | the same |
| 1 | A floor that comes up loses its Steps and Ramps | a floor at 0.30 beside one at 0, paint it at 0.71 |
| 1 | A floor that comes up loses the Start | paint the first floor at 0.10 |
| 1 | A floor that comes up loses its anchors | the same |
| 1 | A floor that comes up gets another number | the same |
| 1 | Floor takes a floor from any height | paint at 0.71 over a floor at 0 |
| 1 | Floor moves the floors around it too | paint the first floor at 0.10: the second comes too |
| 1 | Painting a floor gives every connection the brush's finish | three floors, paint the third |
| 1 | Painting a wall changes the side next to it | draw on the wall: the door changes |
| 1 | A paste takes the floor that is in the way | paste a floor over the second one |
| 1 | A paste turns the door that is in the way into a wall | paste a wall over the door |
| 1 | Set start here on a floor that isn't there takes the Start away | set the Start on floor 7 |
| 1 | Set start here, on the floor where the Start is, turns it back to North | the Start faces West, set it where it is |
| 1 | A refused stroke erases the floors that were in its way | floors at 0 and 0.60 in one cell, paint at 0.30 |
| 1 | Setting the wall height turns Auto Wall off | set the wall height |
| 1 | Turning the Start moves it | turn the Start |
| 1 | With 50 steps to undo, a change forgets the portals | turn the Start 50 times, set the wall height |
| 2 | Erase does nothing | erase the second floor |
| 2 | Delete leaves the picked walls | delete the wall |
| 2 | Erase takes only one floor of a stroke | erase both floors |
| 2 | Erase puts the floor somewhere else on the map | erase the second floor |
| 2 | Erase lays a new floor 0.01 above the erased one | the same |
| 3 | Erase leaves everything that hung on the floor | erase the first floor |
| 3 | Erase leaves a portal that leads to the erased floor | erase the second floor |
| 3 | A floor that comes up leaves its wall behind | paint the first floor at 0.10 |
| 3 | Two floors that are near come to one place | floors at 0 and 0.60 in one cell, paint at 0.30 |
| 3 | A paste lays a floor over another one | paste a floor over the second one |
| 3 | Wall draws a second side over the door | draw on the door |
| 3 | Wall draws where no floor is | draw five cells away |
| 4 | Undo leaves the Start out | erase, Undo |
| 4 | Undo leaves the doors and walls out | erase, Undo |
| 4 | Redo leaves the portals out | paint at 0.10, Undo, Redo |
| 4 | Opening leaves the Steps and Ramps out | save and open |
| 4 | Opening leaves the anchors out | save and open |
| 4 | Undo does nothing | erase, Undo |
| 4 | Undo goes back 49 steps | turn the Start 50 times, Undo 50 times |
| 4 | A stroke that changes nothing costs you Redo | erase, Undo, Set start here where it is, Redo |
| 4 | Undo takes back two changes | erase, turn the Start, Undo |

### Weakened definitions

A law can also be hollowed out by weakening a definition that it uses. `controls.py BEND definitions` makes 140 such changes to `statements.bend` and 173 to `subject.bend`, one at a time: each field by which two things are the same, what each kind of thing needs, what counts as picked, each thing that a tool may change, the 0.70, the 50, and how far a search in a list goes. All 313 are noticed. The unchanged proof refuses 298 of them. The other 15 go through it, because the laws hold for them too, and a story in the examples is false for each, such as that floors across a corner share a Step, or that a Paste passes over a side that is in its way. This can't catch every such change, so the files are pinned too.

### Pinned files

`tools/verify.sh`, and so every GitHub run, checks the exact hashes of `statements.bend` and `subject.bend`, and through `SOURCES.sha256` every other file here but this page. No file can be added or left out. It also compares the hashes on NL1's page with the two files and the [toolchain lock](../toolchains/bend-2.0.41/evidence.json), and those at the top of `histories.txt` with the files that gave its answers. None of this runs Bend, so only checking the proof again shows whether it still holds.

To make `SOURCES.sha256` again after a change, from this folder, and then put its hash in `tools/verify.sh`:

```sh
git ls-files -- . ':!README.md' ':!SOURCES.sha256' | LC_ALL=C sort | xargs sha256sum > SOURCES.sha256
```

## The model and the real code

[A test](../../crates/editor-model/tests/nothing_lost/mod.rs) runs in the normal suite on Linux: 16 histories of 240 steps with a real `Session`, on up to five maps at a time. The first goes on with 60 more changes, and takes every Undo and every Redo that there is, twice. The second goes on with one more small change after another, and does something else before the Undo and before the Redo of each: a refused change, one that changes nothing, a stroke that is let go, Copy, Save, or something on another map. `answers.bend` runs this folder's own `subject.bend` on the same histories. The three maps of a new project have floors at up to six heights, also on top of each other, and between them every kind of thing.

**What a step asks for is worked out before the `Session` hears of it,** from where the pointer went, the brush, Ctrl, the height and the selection, and from the map as the model has it. [A file of its own](../../crates/editor-model/tests/nothing_lost/pointer.rs) says which cells and sides a stroke covers. The copy that a Cut or Copy takes is worked out in the same way. The test takes only one thing from the editor: which of the new things of one change gets which of its new numbers.

After every step it compares every map, in any order: floors, sides with their sort, portals, Steps and Ramps, the Start and its facing, older ramp requests, anchors with their offset, Custom Surfaces, every size and setting, and the notes of another version in the project file. Projects are really saved, closed and opened from the disk in between, with saving and without. The model says after each step that the map is in order, by the words of the third law, and so also of each map that was opened.

The test has a list of [what has to come up](../../crates/editor-model/tests/nothing_lost/seen.rs), 534 cases, and fails if one never does. For every tool: each kind of thing kept, and what it changes, adds, takes away and takes along. Freehand and line strokes with each brush size, and rectangles. A floor that comes from exactly 0.70 away and one that stays at 0.71. The 50th Undo and the 50th Redo in a row, and that there is no 51st. Undo and Redo right after each of ten things that have to leave them alone, and with nothing left to do after a change or after opening. The strokes that are refused because two floors are near or a side is in the way, and the pastes that are refused because of a floor, a side or a missing floor. Heights that can't be edited. Undo, Redo and opening without saving bringing back each kind that they can, and taking it away. Redo can't bring back an anchor, since no tool makes one.

Three differences between [the model and the game](laws/NL1.md#where-the-model-and-the-game-differ) come up, and there the test says itself what has to happen: nothing at a height that can't be edited, nothing for a wall height that the doors don't fit under, and an older ramp request on a pasted floor when the copied one had it. Two more are tests by hand. A floor at 1.25 stays when Floor is used at 1.2, by itself and with one at 1.00 in the same cell. The model would move it, and with two refuse. And a Fill of 1,000,001 floors is too large for the game, but not one of 1,000,000. Another test compares the game's own 0.70 and 50 with the two files to sign and with the page, and its 1.2 with the page.

Left out of these histories:

- requests that no tool makes, such as moving a floor to another cell, adding a portal or taking one away, or adding a Custom Surface
- a Fill of more than 1,000,000 floors, which the game refuses and the model doesn't. Only the test by hand has it
- a question before Delete or Cut that is answered after the map has changed, and drags that go on while something else happens. [The mixed edits](../../crates/editor-model/tests/mixed_map_histories.rs) have those
- renaming maps, Save As, files that were made by hand, and other programs that change the file
- the end of the grid and of the numbers
- the editor's own buttons and keys. The test calls what they call

**The code changes:** [138 faults in the game's code](../../docs/reviews/evidence/2026-12-30-i161-nothing-lost/README.md), each made alone, all fail the test, 131 of them by the model's answers alone. Every law has some, and so has what the laws leave out: a brush that reaches too far, a copy without its doors.

**The model changes:** the pinned hashes fail, and this test too, until `histories.txt` is made again.

They found no bug, also not in [more histories](../../docs/reviews/evidence/2026-12-30-i161-nothing-lost/README.md#a-larger-run). This is agreement on those histories, not a proof about the Rust code.

To make `histories.txt` again, with the pinned Bend, from the repository root (map by map, because Bend can run out of stack on several at once):

```sh
cargo test --locked -p editor-model --test mixed_map_histories write_histories_for_nothing -- --ignored
rm -rf target/tmp/lost && mkdir target/tmp/lost && split -l 1 target/tmp/nothing-lost.txt target/tmp/lost/
cd verification/nothing-lost-161
for part in ../../target/tmp/lost/*; do bend answers.bend "$part" || break; done > ../../target/tmp/answers.txt
{ sha256sum answers.bend statements.bend subject.bend; cat ../../target/tmp/answers.txt; } > histories.txt
```

Then [pin it](#pinned-files).
