# Without the unsaved mark, everything is saved (#163)

**Signed by the owner on 2026-12-31** ([comment](https://github.com/TrainerX493/BDRPG/pull/430#issuecomment-8239403473)). Two Bend laws about a model of how the editor knows when to show its unsaved mark, both proved for every history. [SM1](laws/SM1.md) has the exact laws, what they leave out, and where the model and the editor differ. They prove nothing about the Rust code, which is [compared with the model](#the-model-and-the-real-code) on 88 generated histories instead. The laws say that without the mark the project's file has everything in the project, and that the mark goes away again when everything is as it was saved. After a map was renamed, the second one says nothing until the next save. Changing the laws, or a definition they use, needs a new signature.

| File | Holds |
| --- | --- |
| [subject.bend](subject.bend) | The model: the editor's memory, the files, and one step at a time |
| [statements.bend](statements.bend) | What the words of the laws mean, and the laws. They go by what the user did, by the file and by the mark, never by what the editor remembers |
| [facts.bend](facts.bend) | Facts about numbers and Bools |
| [marks.bend](marks.bend) | Which maps are in the list of the marked ones after a comparison |
| [maps.bend](maps.bend) | The project and the copy side by side: what differs, and what changing one map does to that |
| [places.bend](places.bend) | Once a map was added or deleted, the project isn't as it was saved until the next save |
| [steps.bend](steps.bend) | A step on a map keeps the marks right |
| [history.bend](history.bend) | Six facts that hold after every history |
| [proof.bend](proof.bend) | The two laws, from these, and a [supporting result](#a-supporting-result) |
| [examples.bend](examples.bend) | Short stories with ends worked out by hand, and the laws applied to one, with every premise met |
| [controls/](controls/controls.py) | 36 wrong editors, each with a history that makes a law false, six that pass, and weakened definitions |
| [replay.py](replay.py) | Runs the kernel directly on the pinned books, and on five wrong proofs |
| [answers.bend](answers.bend), [histories.txt](histories.txt) | A program that runs the model on histories, and its answers |

## The model and what it stands for

| In the model | In the code |
| --- | --- |
| `Editor` | `Session`: `project`, `saved`, `unsaved` and `maps_changed` |
| `mark` | `Session::unsaved`, which the bar and the question before Quit, New and Open go by |
| `content`, `used` | Everything that two equal `Dungeon`s share. `used` is the numbers that they gave out: `Allocations`, `last_surface_id` and `last_anchor_id` |
| An empty place, and how long the list is | A map number that was given out before, up to `last_map_id` |
| `compare` | `Session::refresh` |
| `Change` | `Session::commit`, in which every edit of a map ends |
| `Undo` | `Session::undo` and `redo` |
| `Open` | `Session::open_map` |
| `Add`, `Rename`, `Delete` | `Session::add_map`, `rename_map` and `delete_map` |
| `Save`, `SaveAs` | `Session::save` and `save_as`, then `mark_saved` |
| `Refused` | Any of these when nothing comes of it |
| `run(start, home, [])` | `Session::open` and `create` |

## Checks

With the pinned [Bend 2.0.41 and Lean 4.34.0](../toolchains/bend-2.0.41/README.md), on Linux x86_64. `bend`, `base.bend` and the built kernel match that lock.

| Entry | `--verdict` | Emitted book | Definitions | Kernel run on the book |
| --- | --- | --- | --- | --- |
| `proof.bend` | ALL PROOFS CHECK | `8b37b6346d2d8e0bd610f2133a62354f1ed44dda9643fc7267dce7177501c100` | 184 | ALL PROOFS CHECK |
| `examples.bend` | ALL PROOFS CHECK | `f80ba08d3603adec567206261cf04b94ee4831c6a962a6525f0624105d70f839` | 238 | ALL PROOFS CHECK |

`answers.bend`, `facts.bend`, `marks.bend` and `subject.bend` also get ALL PROOFS CHECK. The other files hold parts of the proof and import the statements without it, so alone each says `2 TODOs found`: the two laws. There is no `@unsafe` definition, foreign code or `?` placeholder. In a copy of the first book, five wrong proofs are refused by the kernel, at the law and for what they claim:

- law 1, by the proof for a project in the next folder
- law 1, by the proof for a project that was just opened
- law 2, from only one of the two premises
- law 2, by the proof for a project that was just opened
- the supporting result, for the project instead of the last save

`python3 -IB replay.py BEND KERNEL` runs all of this but the second column.

### A supporting result

`the_file_is_the_last_save`, at the end of `proof.bend`, says that the file in the project's folder always has what the project had at the last save that worked, or when it was opened, with or without the mark. It is why law 1 holds. It isn't a law and isn't for signing.

### Wrong editors

For each of these, `controls/` changes the model and proves the law itself false, from one written-out history. The proof checks against the changed model, with the kernel too, and not against the real one. [law_is.bend](controls/law_is.bend) shows, with the real proofs, that the claims that are refuted are the laws. `python3 -IB controls/controls.py BEND verdict` runs them.

| Law | Changed | What happens |
| --- | --- | --- |
| 1 | The mark is never there | Change map 0 |
| 2 | The mark is always there | Nothing |
| 1 | The mark comes a step late | Change map 0 |
| 2 | A change marks its map also when that is as it was saved | Change map 0 to what it has |
| 1 | Opening a map forgets the changes of the others | Change map 0, open map 1 |
| 1 | One map that is as it was saved takes every mark away | Change map 0, change map 1, Undo there |
| 1 | Two changed maps hide each other's mark | Change map 0, change map 1 |
| 1 | Undo isn't compared | Change map 0, save, Undo |
| 2 | Undo never takes the mark away | Change map 0, Undo |
| 1 | Used numbers aren't compared | Change map 0 with a new number, Undo |
| 1 | A new name isn't noted | Rename map 1 |
| 1 | Undo back to the saved map also forgets a new name | Rename map 1, change map 0, Undo |
| 1 | A new map isn't noted | Add a map |
| 1 | A deleted map isn't noted | Delete map 1 |
| 1 | A new map that is deleted again counts as nothing, although its number is used | Add a map, delete it |
| 1 | Deleting a map forgets every change | Change map 0, delete map 1 |
| 2 | Something that the editor refuses brings the mark | Something refused |
| 1 | A change is dropped without a word | Change map 0 |
| 1 | Opening a map brings back its saved copy | Change map 0, open it |
| 1 | Undo gives used numbers back | Change map 0 with a new number, Undo |
| 1 | A save that fails takes the mark away | Change map 0, a save fails |
| 1 | A Save As that fails still moves the project to that folder | A Save As fails, change map 0, save |
| 1 | A save that fails empties the file | Change map 0, a save fails, Undo |
| 1 | A save says that it worked, and writes nothing | Change map 0, save |
| 1 | Save As writes into the old folder | Save As |
| 1 | After Save As, Save still writes into the old folder | Save As, change map 0, save |
| 1 | Save As writes nothing when there is no mark | Save As |
| 2 | A save leaves the marks of changed maps | Change map 0, save |
| 2 | A save doesn't forget that a map was renamed | Rename map 0, save |
| 1 | A save doesn't renew the copies | Change map 0, save, Undo |
| 1 | The file gets only the map that was changed last | Change map 0, change map 1, save |
| 1 | The file gets the old names | Rename map 0, save |
| 1 | The file doesn't say which numbers were used | Save |
| 1 | The file gets a deleted map from the copy | Delete map 1, save |
| 1 | The file doesn't say that a deleted map's number was used | Delete map 1, save |
| 1 | In the file, the maps after a deleted one get other numbers | Delete map 0, save |

These pass both laws. `controls.py BEND allowed` tries every history of up to four steps on them, out of 22 steps on up to three maps, and none makes a law false. That is no proof.

| Changed | Why it passes |
| --- | --- |
| Renaming a map to the name that it has brings the mark | The second law says nothing after a rename. The editor doesn't do it, and the comparison below would notice |
| A rename back takes the mark away | It's better than today's editor. The second law only allows the mark to stay |
| The editor saves by itself after every change | There is no mark, and the file has everything. [UW1](../unseen-work-163/laws/UW1.md) rules it out |
| After a rename, a save that fails empties the file | The mark stays, and the first law speaks only of a file without it. UW1 rules it out |
| Save As empties the file in the old folder | It isn't the project's file any more. UW1 rules it out |
| `file` tells what the editor has, and not what was written | This isn't an editor but a hollow word. The unchanged proof and the stories refuse it, but both could be changed too. What guards it is the signature on `subject.bend` |

### Weakened definitions

A law can also be hollowed out by weakening a definition that it uses. `controls.py BEND definitions` makes 30 such changes to `statements.bend` and 18 to `subject.bend`, one at a time, such as "a deleted map counts as a rename", "a save that fails counts" and "there is never a mark". The unchanged proof refuses all 48. It prints where, and which story is false. This can't catch every such change, so the files are pinned too.

### Pinned files

`tools/verify.sh`, and so every GitHub run, checks the exact hashes of `statements.bend` and `subject.bend`, and through `SOURCES.sha256` every other file here but this page. No file can be added or left out. It also compares the hashes on SM1's page with the two files and the [toolchain lock](../toolchains/bend-2.0.41/evidence.json), and those at the top of `histories.txt` with the files that gave its answers. None of this runs Bend, so only checking the proof again shows whether it still holds.

To make `SOURCES.sha256` again after a change, from this folder, and then put its hash in `tools/verify.sh`:

```sh
git ls-files -- . ':!README.md' ':!SOURCES.sha256' | LC_ALL=C sort | xargs sha256sum > SOURCES.sha256
```

## The model and the real code

[A test](../../crates/editor-model/tests/saved_mark.rs) in the normal suite plays 88 histories in a real `Session` on real folders, on Linux. `answers.bend` runs this folder's own `subject.bend` on the same ones. The histories have 6,480 states: the beginning of each, and one after every move. In 1,530 of them there is no mark. 496 saves work and 167 fail. The test takes about two seconds.

In the original 80 histories, a new project begins 20 sessions, and [a project with every kind of record](../../fixtures/project-v3.json) another 20. Each of these is then opened again in the folder where it ended, which begins one more. That fixture has a portal, a Custom Surface, two anchors, metadata, a map numbered 9 after eight that are gone, and one more number that is used up. A move is one of these:

- **Edits:** strokes with Floor, Erase, Wall, Door, Opening and Clear, one or two tiles wide and in every shape, with Step, Ramp and "Finish only"; fills; Auto Wall, Wall Height, Smooth uphill, one connection's Step or Ramp, the Start and its facing; copy, turn, mirror, cut, delete and paste. Some are refused, some change nothing, and some strokes are given up. Portals are erased, cut and pasted, anchors go with their floor, and both come back with Undo.
- **Undo and Redo,** in some histories after more edits than the 50 that Undo keeps.
- **Maps:** new, renamed, renamed back, deleted and opened.
- **Saves:** Save, and Save As to a new folder, an empty one, over a project, over a damaged file, and to the project's own folder, also by a link. About one in four fails. Then another program changes the file before the first look or before the second, or the system refuses the lock, the write, the sync or the rename, as in [failed_saves.rs](../../crates/editor-model/tests/failed_saves.rs). After a save that another program stopped, the test checks that the file still has what that program wrote. Then that program puts the old file back. When only the folder's sync fails, the save has worked.

#434 appends eight histories of 24 moves (four pairs of sessions), starting from the same rich fixture; the original 80 question and answer rows are unchanged byte for byte. It chooses the finish between floors 22 and 23 from both faces, with a default or an explicit prior finish, repeated and stale requests (both no-ops), Undo, Redo, failing and successful saves, and reopening the saved project. Seeded choices also mix Step, Ramp, Undo, Redo and Save. An independent check of the map records requires just the one finish to change, with no new numbers. The model receives a Change for the accepted edits and a Refused step for each no-op; it checks the file, project and mark as before, not the geometric meaning of the finish.

After every move the test compares four things with the model's answer:

- **The mark.**
- **The project's folder.**
- **The file there,** read by a new `Project::open`: every map with its name, content and used numbers, and which map numbers were used.
- **The whole project,** in the same way, also the maps that aren't open.

A name and a content are numbers here. Two maps get the same content exactly when all their records are equal but for the used numbers. Those are counted together, and the test also sees when a count comes from other numbers than before. It checks at every move that two maps are the same in this way exactly when the game says that their `Dungeon`s are equal. The metadata isn't in the model. The test compares it with what the project began with.

Some things are told to the model, and it takes them as they are:

- what a tool draws, how many numbers that uses, and what Undo brings back. [MH1](../map-work-161/README.md) is about that
- whether a save says that it worked
- what the project has when it is opened. A reader that always loses the same thing from the fixture isn't noticed here. [Another test](../../tests/project.rs) checks that this file opens as it is written and saves unchanged

The model works out the rest: what every other map has, that Undo keeps the used numbers, the file, the folder and the mark.

A second test in that file looks for new ways to change a `Session`. It goes by the text of the files in `crates/editor-model/src` and in the folders there, and fails in two cases:

- A line that begins with `impl` names `Session`, and isn't `impl Session {` in `lib.rs`.
- The histories don't use a `pub` function with `&mut self` from one of those blocks in `lib.rs`.

So it doesn't notice a field that becomes public, a function outside these blocks that is given a `&mut Session`, or a function that the test only names in a comment.

A list of 87 things has to come up in the histories (the original 73 and 14 for one connection’s finish), such as each kind of save failing at each step, Undo ending and bringing the mark, and a mark only for a used number.

Left out of the histories:

- the dialogs, the bar and everything else on the screen
- a Custom Surface that is made, changed or removed. No tool does that
- a project file that another program changes for good, a power cut, and other systems than Linux
- a project whose map numbers are used up

**The historical code changes:** the [47 faults in the real code](../../docs/reviews/evidence/2026-12-30-i163-saved-mark-law/README.md) were all caught on the original 80 histories, including the pre-merge #167 rerun (the historical data and replay script are preserved at merged master 785a6ef5). For 46 of them, the model also said no when it was asked anew about what the broken editor did. The other replaced another program's file and then said that it stopped; the test itself stopped because that program's text was no longer there. That campaign is a historical receipt, not a new execution on #434. The [appended history evidence](../../docs/reviews/evidence/2027-01-01-i434-connection-finish/README.md) records the new comparison.

**The model changes:** the pinned hashes fail, and this test too, until `histories.txt` is made again.

The original run found no bug, also not in [2,920 more histories](../../docs/reviews/evidence/2026-12-30-i163-saved-mark-law/README.md#a-larger-run) at #167. The 88 histories above agree on #434. This is agreement on those histories, not a proof about the Rust code.

To make `histories.txt` again, with the pinned Bend, from the repository root (in parts, because Bend runs out of stack on all of them at once):

```sh
cargo test --locked -p editor-model --test saved_mark -- --ignored
rm -rf target/tmp/marks && mkdir target/tmp/marks && split -l 20 target/tmp/saved-mark.txt target/tmp/marks/
cd verification/saved-mark-163
for part in ../../target/tmp/marks/*; do bend answers.bend "$part" || break; done > ../../target/tmp/answers.txt
{ sha256sum answers.bend statements.bend subject.bend; cat ../../target/tmp/answers.txt; } > histories.txt
```

Then [pin it](#pinned-files).

## Reviews

[The summary](../../docs/reviews/I163-saved-is-true.md) has every round, what it found and what changed.
