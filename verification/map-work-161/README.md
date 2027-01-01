# Every map keeps its own work (#161)

**Signed by the owner on 2026-12-29** ([comment](https://github.com/TrainerX493/BDRPG/pull/387#issuecomment-8202274461)). A Bend proof about a model of how the editor changes the maps of a project. After any list of steps, every map holds what [the eight points of MH1](laws/MH1.md) say: a step changes only the map on the screen, a refused change changes nothing, nor does a Yes when another map is open or its own map holds something else by then, and Undo and Redo bring back exactly what was there. It proves nothing about the Rust code, which is [compared with the model](#the-model-and-the-real-code) on 24 generated histories instead. [MH1](laws/MH1.md) has the exact law, what it leaves out, and where the model and the game differ. Changing the law, or a definition that it uses, needs the owner's signature.

| File | Holds |
| --- | --- |
| [subject.bend](subject.bend) | The model: maps with their Undo and Redo, a drag, a question, and one step at a time |
| [statements.bend](statements.bend) | What the words of the law mean, and the law. It goes by what the user did and what each map holds, never by a version number |
| [facts.bend](facts.bend), [steps.bend](steps.bend), [rows.bend](rows.bend) | What one step does to each map |
| [history.bend](history.bend) | Along every history the model has the same map open, the same drag and the same question as the law |
| [names.bend](names.bend) | No two versions of a map with different contents ever have the same number. That makes a late Yes safe |
| [yes.bend](yes.bend) | What a Yes does |
| [proof.bend](proof.bend) | The law, from these |
| [examples.bend](examples.bend) | Short stories with outcomes worked out by hand, and the law applied to a late Yes |
| [controls/](controls/controls.py) | 48 broken models, each with a history that makes the law false, and weakened definitions |
| [replay.py](replay.py) | Runs the kernel directly on the pinned books, and on two wrong proofs |
| [answers.bend](answers.bend), [histories.txt](histories.txt) | A program that runs the model on histories, and its answers |

## The model and what it stands for

| Step in the model | In the code |
| --- | --- |
| The start | `Session::open`: what the project's file has on each map |
| `Open` | `Session::open_map` |
| `Edit` | `fill`, `paste`, `set_wall_height`, `set_exterior_walls`, `set_start`, `set_start_facing`, `set_smooth_uphill`, and a Cut or Delete that takes nothing more than was picked, and along with floors no side of a floor that stays (`cut`, `remove`). In the editor each ends a drag first, itself or by `cancel_stroke` |
| `Grab`, `Release` | `begin_stroke` and `finish_stroke` with a brush |
| `Ask`, `Yes` | `Session::removal` with losses, which opens `Dialog::RemoveSelection`, and its button: `finish_removal` in `desktop/src/selection.rs` |
| `Cancel` | Escape during a drag: `cancel_stroke`. With a question up, "Cancel", Escape and a click outside: the dialog goes, and nothing is called |
| `Undo`, `Redo` | `Session::undo` and `redo` |
| The number of a version | The map's revision |

A plain number stands for everything on a map.

## Checks

With the pinned [Bend 2.0.41 and Lean 4.34.0](../toolchains/bend-2.0.41/README.md), on Linux x86_64. `bend`, `base.bend` and the built kernel match that lock.

| Entry | `--verdict` | Emitted book | Definitions | Kernel run on the book |
| --- | --- | --- | --- | --- |
| `proof.bend` | ALL PROOFS CHECK | `7ec95ad68e051f2252bffc4e529d09111b44843897d880cadfee9635a27ba7ef` | 253 | ALL PROOFS CHECK |
| `examples.bend` | ALL PROOFS CHECK | `d48f379e45d24d84683510ede7f1a5dde353e475eee788bb4af5bf787f55810b` | 320 | ALL PROOFS CHECK |

There is no `@unsafe` definition, foreign code or `?` placeholder. In a copy of the first book, two wrong proofs of the law are refused by the kernel, at the law: the proof for the next map, and the one for a project that was just opened. `python3 -IB replay.py BEND KERNEL` runs all of this but the second column.

### Broken models

For each of these, `controls/` changes the model and proves the law itself false, from one written-out history. The proof checks against the changed model, with the kernel too, and not against the real one. [law_is.bend](controls/law_is.bend) shows that the claim that is refuted is the law. `python3 -IB controls/controls.py BEND verdict` runs them. The point is the one of [MH1](laws/MH1.md) that is false. Map 0 starts with 10 and map 1 with 20.

| Point | Changed | After | Then |
| --- | --- | --- | --- |
| 1 | The project opens without its maps | nothing | the project opens |
| 1 | Every map opens empty | nothing | the project opens |
| 1 | The maps open in each other's place | nothing | the project opens |
| 1 | A map opens with something to undo | nothing | the project opens |
| 2 | A change goes to map 0 | Open 1 | Edit 21 |
| 2 | Undo goes to map 0 | Edit 11, Open 1 | Undo |
| 2 | Redo goes to map 0 | Edit 11, Undo, Open 1 | Redo |
| 2 | A drag goes on after another map is opened | Grab, Open 1 | Release 21 |
| 2 | A Yes goes to whatever map is open | Ask 11, Open 1 | Yes |
| 2 | A Yes changes its map while another one is open | Ask 11, Open 1 | Yes |
| 2 | A change clears Redo of every map | Edit 11, Undo, Open 1 | Edit 21 |
| 2 | Opening a map clears Redo of the last one | Edit 11, Undo | Open 1 |
| 2 | A map that isn't there opens, and changes go nowhere | Open 2 | Edit 11 |
| 2 | Only the first map can be opened, and changes go there | Open 1 | Edit 11 |
| 3 | A change does nothing | nothing | Edit 11 |
| 3 | A change leaves the old Redo | Edit 11, Undo | Edit 12 |
| 3 | Undo keeps 49 steps | 49 changes of map 0 | Edit 60 |
| 3 | Undo keeps 51 steps | 50 changes of map 0 | Edit 61 |
| 3 | With 50 steps for Undo, a change doesn't become one | 50 changes of map 0 | Edit 61 |
| 4 | A change that gives what is there is a step for Undo | nothing | Edit 10 |
| 4 | A refused change clears Redo | Edit 11, Undo | Edit refused |
| 5 | Letting go changes the map without a drag | nothing | Release 11 |
| 5 | A drag goes on after Escape | Grab, Cancel | Release 11 |
| 5 | Undo during a drag also undoes | Edit 11, Grab | Undo |
| 5 | A drag goes on after Undo | Grab, Undo | Release 11 |
| 5 | Redo during a drag also redoes | Edit 11, Undo, Grab | Redo |
| 5 | A drag goes on after Redo | Grab, Redo | Release 11 |
| 5 | A drag that drew nothing allowed goes on | Grab, Release refused | Release 11 |
| 6 | A Yes does nothing | Ask 11 | Yes |
| 6 | A Yes counts though the map has changed | Ask 11, Edit 12 | Yes |
| 6 | Every change has the same number | Edit 12, Ask 13, Edit 14 | Yes |
| 6 | A number comes again after Undo | Edit 12, Ask 13, Undo, Edit 14 | Yes |
| 6 | A Yes that comes too late clears Redo | Edit 12, Ask 13, Undo | Yes |
| 6 | No leaves the question open | Ask 11, Cancel | Yes |
| 6 | Yes leaves the question open | Ask 11, Yes, Undo | Yes |
| 6 | A Yes throws the steps for Undo away | Edit 12, Ask 11 | Yes |
| 6 | Letting go closes a question that came up during the drag | Grab, Ask 11, Release 12 | Yes |
| 6 | A change that does nothing closes the question | Ask 11, Edit refused | Yes |
| 6 | Opening another map closes the question | Ask 11, Open 1, Open 0 | Yes |
| 7 | Undo leaves nothing to redo | Edit 11 | Undo |
| 7 | Redo comes back in the wrong order | Edit 11, Edit 12, Undo | Undo |
| 7 | Redo does nothing | Edit 11, Undo | Redo |
| 7 | Redo leaves nothing more to redo | Edit 11, Edit 12, Undo, Undo | Redo |
| 7 | Redo leaves nothing to undo | Edit 11, Undo | Redo |
| 8 | Escape or No clears Redo | Edit 11, Undo | Cancel |
| 8 | Escape or No undoes the last change | Edit 11 | Cancel |
| 8 | A new drag clears Redo | Edit 11, Undo | Grab |
| 8 | The question itself makes the change | nothing | Ask 11 |

### Weakened definitions

A law can also be hollowed out by weakening a definition that it uses. `controls.py BEND definitions` makes 60 such changes to `statements.bend` and 16 to `subject.bend`, one at a time, such as "only map 0 counts", "a drag goes on after Undo" and "nothing is said of the other maps". The unchanged proof refuses 73 of them, and the examples one more. Two still go through, `opened` and the limit of 50, each taken from the model itself: then the law no longer refuses one of the broken models. This can't catch every such change, so the files are pinned too.

### Pinned files

`tools/verify.sh`, and so every GitHub run, checks the exact hashes of `statements.bend` and `subject.bend`, and through `SOURCES.sha256` every other file here but this page. No file can be added or left out. It also compares the hashes on MH1's page with the two files and the [toolchain lock](../toolchains/bend-2.0.41/evidence.json), and those at the top of `histories.txt` with the files that gave its answers. None of this runs Bend, so only checking the proof again shows whether it still holds.

To make `SOURCES.sha256` again after a change, from this folder, and then put its hash in `tools/verify.sh`:

```sh
git ls-files -- . ':!README.md' ':!SOURCES.sha256' | LC_ALL=C sort | xargs sha256sum > SOURCES.sha256
```

## The model and the real code

[`every_map_keeps_what_the_model_says`](../../crates/editor-model/tests/map_work/mod.rs) runs in the normal suite on Linux. It plays 24 histories of 250 steps on three maps with a real `Session`, made by the generator of [the test of every kind of edit](../../crates/editor-model/tests/mixed_map_histories.rs): brushes, fills, copy, cut, paste, removals with their question, settings, Undo, Redo and Save. `answers.bend` runs this folder's own `subject.bend` on the same histories, and the test compares:

- **At the start and after every step:** which map is open, everything on every map but the numbers of floors, sides and portals, and whether each has something for Undo and for Redo.
- **At the end:** everything that Undo and Redo bring back on every map, and that nothing comes after it. One long history ends with 50 changes, two Undos and a change, because more changes would hide a step that got lost with the last one.

What a change would make of a map comes from that test's reference, which is written in Rust and never asks the `Session`. So a wrong drawing can't agree with itself. Since [#167](https://github.com/TrainerX493/BDRPG/issues/167) that includes the walls that a change of floors opens, and those that Auto Wall adds. Where the law says that nothing happens, the model gets a result that would show: letting go without a drag, a Yes on another map, and a Yes to an old question. The test has a list of 90 pairs of a step and its result, and fails if one of them never comes up. The `Session` is called in the way that the editor calls it.

The generator doesn't make strokes of Floor's "Finish only" ([#389](https://github.com/TrainerX493/BDRPG/pull/389)), which came later and has its own tests. The law covers what they do, like every change. Also left out, because the model has them otherwise or not at all:

- adding, renaming and deleting maps
- a new drag while a question is up. The model closes the question. A `Session` doesn't know of it, and the editor has a dialog in the way
- a Yes to a Cut "at the active elevation" when that is another one by then. A `Session` refuses it. The editor always asks about fixed heights
- Wall Height for a map that isn't open, which a `Session` ignores

A setting during a drag is in, in the way of the editor, which ends the drag first. A `Session` alone would let it go on.

- **The code changes:** [44 faults in the editor's code](../../docs/reviews/evidence/2026-12-28-i161-map-work/README.md), each made alone, all fail it, and the model's answers alone notice each. Every point of the law has some.
- **The model changes:** the pinned hashes fail, and this test too, until `histories.txt` is made again.

It found no bug, also not in [1,000 more histories](../../docs/reviews/evidence/2026-12-28-i161-map-work/README.md#a-larger-run). This is agreement on those histories, not a proof about the Rust code. The editor's own dialog isn't part of it: [a desktop test](../../desktop/src/workspace/tests/selection.rs), `no_escape_and_a_click_outside_a_removal_question_keep_every_map_and_redo`, shows that each way to say No changes no map and keeps Redo available on both maps, and that Redo then works on the open one.

To make `histories.txt` again, with the pinned Bend, from the repository root (in parts, because Bend runs out of stack on much more than these 24 at once):

```sh
cargo test --locked -p editor-model --test mixed_map_histories write_histories -- --ignored
rm -rf target/tmp/histories && mkdir target/tmp/histories && split -l 8 target/tmp/map-work-histories.txt target/tmp/histories/
cd verification/map-work-161
for part in ../../target/tmp/histories/*; do bend answers.bend "$part" || break; done > ../../target/tmp/answers.txt
{ sha256sum answers.bend statements.bend subject.bend; cat ../../target/tmp/answers.txt; } > histories.txt
```

Then [pin it](#pinned-files).
