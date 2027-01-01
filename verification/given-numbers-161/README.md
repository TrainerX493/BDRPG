# A number is never given twice (#161)

**Signed by the owner on 2026-12-30** ([comment](https://github.com/TrainerX493/BDRPG/pull/403#issuecomment-8209624406)). Three Bend laws about a model of how the editor numbers what is on a map, all proved for every history. [ID1](laws/ID1.md) has the exact laws, what they leave out, and where the model and the game differ. They prove nothing about the Rust code, which is [compared with the model](#the-model-and-the-real-code) on 36 generated histories instead. The laws say that no two things ever get the same number, that the next free numbers always work, and that a thing is on the map only with a number that a change asked for, and no more often than a change asked for it. That last one is an upper limit: a thing that gets lost doesn't go against it.

| File | Holds |
| --- | --- |
| [subject.bend](subject.bend) | The model: a map with its Undo and Redo, and one step at a time |
| [statements.bend](statements.bend) | What the words of the laws mean, and the laws. They go by what the user did and what is on the map, never by the numbers that the model remembers |
| [facts.bend](facts.bend), [things.bend](things.bend) | Facts about numbers and lists, and what a new, a changed and a removed thing do to a map |
| [change.bend](change.bend) | Law 1 for one change |
| [next.bend](next.bend) | Law 2 for one change |
| [history.bend](history.bend) | Four facts that every step keeps, and from them laws 1 and 2 for every history |
| [times.bend](times.bend) | Law 3 for every history |
| [proof.bend](proof.bend) | The three laws, from these |
| [files.bend](files.bend) | Any project file that the game opens is covered: one history of a new map gives the same things with the same numbers, and the same next free numbers, also when the file says that a higher number than any on the map was used |
| [examples.bend](examples.bend) | Short stories with ends worked out by hand, and the laws applied to one, with both premises of law 1 met |
| [controls/](controls/controls.py) | 33 broken models, each with a history that makes a law false, and weakened definitions |
| [replay.py](replay.py) | Runs the kernel directly on the pinned books, and on five wrong proofs |
| [quick.bend](quick.bend) | A quicker way to run the model, proved to give the same things and the same next numbers |
| [answers.bend](answers.bend), [histories.txt](histories.txt) | A program that runs the model on histories, and its answers |

## The model and what it stands for

| In the model | In the code |
| --- | --- |
| A kind | Floors, sides, portals, Custom Surfaces, anchors, each with numbers of its own. What has no number, such as the Start, is one more thing of a sixth kind |
| `Change` | `UndoLog::commit`, in which every edit of a map ends. A group of edits, all or none |
| `Add` | `Paint`, `SetBoundary` where no side is, `Open`, `AddTransition`, `AddSurface`, `AddAnchor` |
| `Set` | `Move` and `MoveFloorElevations`, also for the sides that go along, and `SetBoundary` on a side that is there |
| `Remove` | `Erase`, one for the floor and one for everything that goes with it, `ClearBoundary`, `RemoveTransition`, `RemoveSurface`, `RemoveAnchor` |
| `Undo`, `Redo` | `UndoLog::undo` and `redo` |
| `Reopen` | `Session::save` and then `Session::open` |
| The next number | `next_node_id`, `next_boundary_id`, `next_transition_id`, `next_surface_id`, `next_anchor_id` |

## Checks

With the pinned [Bend 2.0.41 and Lean 4.34.0](../toolchains/bend-2.0.41/README.md), on Linux x86_64. `bend`, `base.bend` and the built kernel match that lock.

| Entry | `--verdict` | Emitted book | Definitions | Kernel run on the book |
| --- | --- | --- | --- | --- |
| `proof.bend` | ALL PROOFS CHECK | `a100066e5ac7208fb809b5d801183c3c66adbf5bcef4527fb039e72bc8b69869` | 250 | ALL PROOFS CHECK |
| `examples.bend`, which has `files.bend` too | ALL PROOFS CHECK | `04690d08d44f95ffa9cebd60189c78958a7332bc1df3a226cdad578f71446ac3` | 354 | ALL PROOFS CHECK |

`answers.bend`, which has `quick.bend`, also gets ALL PROOFS CHECK from `--verdict`. There is no `@unsafe` definition, foreign code or `?` placeholder. In a copy of the first book, five wrong proofs are refused by the kernel, at the law and for what they claim:

- law 1, from only one of the two premises
- law 1, by the proof that the first thing is itself
- law 2, by the proof for the next kind
- law 2, by the proof for a new map
- law 3, by the proof for the next number

`python3 -IB replay.py BEND KERNEL` runs all of this but the second column.

### Broken models

For each of these, `controls/` changes the model and proves the law itself false, from one written-out history. The proof checks against the changed model, with the kernel too, and not against the real one. [law_is.bend](controls/law_is.bend) shows, with the real proofs, that the claims that are refuted are the laws. `python3 -IB controls/controls.py BEND verdict` runs them. #1 is a floor where nothing else is said.

| Law | Changed | What happens |
| --- | --- | --- |
| 1 | Undo forgets the numbers given out since | New #1, Undo, new #1 |
| 1 | Undo forgets them only for sides | New side #1, Undo, new side #1 |
| 1 | Removing a thing frees its number | New #1, remove #1, new #1 |
| 1 | Any number will do that nothing has now | New #1, remove #1, new #1 |
| 1 | Only the latest number counts, not the highest | New #2 and #1 in one stroke, remove #2, new #2 |
| 1 | Every number is written down as a floor's | New side #1, remove it, new side #1 |
| 1 | The file doesn't say which numbers were used | New #1, open again, remove #1, new #1 |
| 1 | After opening, only the numbers on the map count | New #1, remove #1, open again, new #1 |
| 1 | A change may give out the number of what it removes | New #1, remove #1 and add a new #1 in one change |
| 1 | One change may give out a number twice | Two new things with #1 in one change |
| 1 | A number that something has now can be given out | New #1, new #1 |
| 1 | Undo brings things back and numbers them from 1 | New #1, new #2, remove #1, remove #2, Undo |
| 1 | Redo does | New #1, new #2, remove #1, Undo, Redo |
| 1 | Opening the project does | New #1, new #2, remove #1, open again |
| 1 | Numbers are places in a list: removing closes the gap | New #1, new #2, remove #1 |
| 1 | What Undo can't reach any more is forgotten | New #1, new #2, remove #2, move #1 50 times, new #2 |
| 1 | The highest number itself may be given again | New #1, remove #1, new #1 |
| 2 | Nothing can be added | One new thing on a new map |
| 2 | The next number counts as used | New #1, and one new thing |
| 2 | Only one new thing goes into a change | Two new things in one stroke on a new map |
| 2 | The game offers the number after the highest on the map | New #1, Undo, and one new thing |
| 2 | A new thing takes the place of everything else | New #1, and one new thing |
| 2 | A new side takes away the floor with the same number | New floor #1, and one new side |
| 2 | What is added isn't what the tool made | One new thing on a new map |
| 2 | With 50 steps for Undo, a change doesn't happen | New #1, move it 49 times, and one new thing |
| 3 | What moves leaves another one behind, with the same number | New #1, move it |
| 3 | Undo puts the old things beside the new ones | New #1, new #2, Undo |
| 3 | The file has everything twice | New #1, open again |
| 3 | What moves gets the next free number | New #1, move it |
| 3 | What Undo brings back gets the next free numbers | New #1, remove it, Undo |
| 3 | What Redo brings back does | New #1, Undo, Redo |
| 3 | After opening, everything has the next free numbers | New #1, open again |
| 3 | Undo brings floors back as portals | New floor #1, new floor #2, Undo |

### Weakened definitions

A law can also be hollowed out by weakening a definition that it uses. `controls.py BEND definitions` makes 48 such changes to `statements.bend` and 44 to `subject.bend`, one at a time, such as "only what is on the map now counts", "two copies count as one" and "every new thing was asked for". All 92 are noticed. The unchanged proof refuses 89 of them. The other three go through it, because the laws hold for them too, and a story in the examples is false for each: everything counts as asked for once, nothing ever moves, and Undo goes back 5 steps. This can't catch every such change, so the files are pinned too.

### Pinned files

`tools/verify.sh`, and so every GitHub run, checks the exact hashes of `statements.bend` and `subject.bend`, and through `SOURCES.sha256` every other file here but this page. No file can be added or left out. It also compares the hashes on ID1's page with the two files and the [toolchain lock](../toolchains/bend-2.0.41/evidence.json), and those at the top of `histories.txt` with the files that gave its answers. None of this runs Bend, so only checking the proof again shows whether it still holds.

To make `SOURCES.sha256` again after a change, from this folder, and then put its hash in `tools/verify.sh`:

```sh
git ls-files -- . ':!README.md' ':!SOURCES.sha256' | LC_ALL=C sort | xargs sha256sum > SOURCES.sha256
```

## The model and the real code

[Two tests](../../crates/editor-model/tests/given_numbers/mod.rs) run in the normal suite on Linux. `answers.bend` runs this folder's own `subject.bend` on the same histories.

- **The editor.** 20 histories of 260 steps with a real `Session`, on up to five maps at a time. The generator of [the mixed edits](../../crates/editor-model/tests/mixed_map_histories.rs) makes them: Floor, Erase, Wall, Door, Opening and Clear dragged over a rectangle, fills, copy, cut, paste and turns, removals with their question, settings, Undo, Redo, Save, and adding, renaming and deleting maps. In between, the project is closed, with saving and without, and opened again from the disk.
- **[Requests](../../crates/editor-model/tests/given_numbers/requests.rs).** 16 histories of 200 steps and more with `Project::edit_map`, on two maps. They make, change and remove all five kinds, also Custom Surfaces and anchors, which no tool makes. They skip numbers, use a number up in one change without leaving anything, and ask for numbers in the other order. They also ask for numbers that something has, had, or had last, for one number twice in a change, and for the number of what the same change removes. Those have to be refused.

After every step, and for every map, the test compares in any order:

- **Which numbers there are,** each of them once.
- **What has each number:** the place of a floor, the edge and sort of a side, the places of a portal's two floors, the whole record of a Custom Surface or an anchor. So a number that comes to belong to something else is seen.
- **Which change made it.** That is its mark in the model. The game has none, so the test follows each thing by itself, with a reference that never asks the game. The things that one change makes have the same mark.
- **The next free number** of each kind.

What a tool draws, moves and removes comes from that reference before the `Session` is asked, and so do the new numbers. Only which of a change's new things gets which of its new numbers is up to the editor. Since [#167](https://github.com/TrainerX493/BDRPG/issues/167) the reference also knows which walls a change of floors opens and which ones Auto Wall adds, and that their numbers go by where they are. After closing without saving, the model goes on from the history up to the last save. The tests have a list of [119 things that have to come up](../../crates/editor-model/tests/given_numbers/mod.rs) in the editor and 136 in the requests, and fail if one never does: each kind made, changed, removed and brought back, a new thing right after the last one went by Undo, by a removal or before opening, each sort of refused number for each kind, more than 50 steps, and Redo.

Left out of these histories:

- Floor's "Finish only" ([#389](https://github.com/TrainerX493/BDRPG/pull/389)), which makes nothing with a number, freehand and line strokes, and the wider brushes. The generator doesn't make them
- requests that the game refuses for another reason than a number, such as a second floor in the same place. In the editor's histories they are in, and nothing happens
- number 0 for a Custom Surface or an anchor. The game never takes it, the model would once
- clearing a side where there is none, which the game takes and the model refuses. No tool asks for it
- one request that changes a thing twice, which could be there and back again
- files that were made by hand, Save As, and the end of the numbers at 2^64 - 1
- the numbers of the maps themselves

**The code changes:** [59 faults in the game's code](../../docs/reviews/evidence/2026-12-30-i161-given-numbers/README.md), each made alone, all fail one of the tests or both, and the model's answers alone notice each. Every law has some.

**The model changes:** the pinned hashes fail, and these tests too, until `histories.txt` is made again.

They found no bug, also not in [2,000 more histories](../../docs/reviews/evidence/2026-12-30-i161-given-numbers/README.md#a-larger-run). This is agreement on those histories, not a proof about the Rust code.

To make `histories.txt` again, with the pinned Bend, from the repository root (in parts, because Bend runs out of stack on much more than 20 maps at once):

```sh
cargo test --locked -p editor-model --test mixed_map_histories write_numbers -- --ignored
rm -rf target/tmp/numbers && mkdir target/tmp/numbers && split -l 20 target/tmp/given-numbers.txt target/tmp/numbers/
cd verification/given-numbers-161
for part in ../../target/tmp/numbers/*; do bend answers.bend "$part" || break; done > ../../target/tmp/answers.txt
{ sha256sum answers.bend statements.bend subject.bend; cat ../../target/tmp/answers.txt; } > histories.txt
```

Then [pin it](#pinned-files).
