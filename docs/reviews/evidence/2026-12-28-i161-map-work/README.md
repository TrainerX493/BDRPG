# #161: breaks of the editor's code against MH1's model

What [the comparison with the model of MH1](../../../../verification/map-work-161/README.md#the-model-and-the-real-code) relies on. Made on 2026-12-28, on a 4-core x86_64 Linux machine with Rust 1.100.1, Bend 2.0.41 and Lean 4.34.0. The first list and the larger run were made again on 2026-12-29, after [review R1](../../I161-PRODUCTION-COVERAGE.md#reviews) gave one history another end. The editor's code is that of master `35529d2`. The first list was made once more on 2026-12-31, with the one wall type of [#167](https://github.com/TrainerX493/BDRPG/issues/167) (`c276e8ba`) and the histories that it changed. The list for the desktop editor was too, after a merge with master `08a12d35`, with the same result.

| File | Shows |
| --- | --- |
| [breaks.json](breaks.json), [breaks.txt](breaks.txt) | 44 small changes to the kernel and the editor model, each made alone, and what `every_map_keeps_what_the_model_says` then says first |
| [breaks-desktop.json](breaks-desktop.json), [breaks-desktop.txt](breaks-desktop.txt) | 6 more in the desktop editor's removal question, against `no_escape_and_a_click_outside_a_removal_question_keep_every_map_and_redo` |
| [breaks.py](breaks.py) | Makes both |

Every one is noticed. For the 44, the model's answers notice each by themselves (`model:` in the list): after a step the test asks the model first, and only then hears what its own reference found. Each point of [the law](../../../../verification/map-work-161/laws/MH1.md#in-plain-words) has some:

| Point | Kernel and editor model | Desktop editor |
| --- | --- | --- |
| 1. A project opens as it is | `opens-changed`, `opens-with-a-redo`, `opens-another-map` |  |
| 2. Only the open map changes | `edit-goes-to-the-first-map`, `redo-goes-to-the-last-map`, `undo-falls-through-to-another-map`, `undo-also-on-the-last-map`, `other-maps-lose-redo-on-edit`, `opening-forgets-redo` |  |
| 3. A change makes the map what the tool drew, as one step for Undo, and nothing is left to redo | `undo-keeps-51`, `undo-keeps-49`, `limit-counts-redo-too`, `undo-drops-the-newest`, `redo-stays-after-a-change`, `a-stroke-is-several-steps`, `door-brush-opens`, `new-floors-get-no-finish`, `fill-crosses-walls`, `paste-loses-a-portal` |  |
| 4. A refused or an equal change does nothing | `equal-change-is-a-step`, `equal-change-clears-redo`, `refused-change-clears-redo`, `refused-change-keeps-its-good-part` |  |
| 5. A drag counts when it's let go | `open-keeps-the-drag`, `escape-keeps-the-drag`, `escape-lets-go`, `undo-during-a-drag-undoes`, `redo-keeps-the-drag`, `paste-keeps-the-drag`, `read-only-fill-keeps-the-drag`, `release-changes-without-a-drag` |  |
| 6. Yes | `yes-on-any-map`, `yes-to-any-version`, `a-revision-comes-again`, `yes-stops-after-another-map-changed`, `yes-stops-after-undo-and-redo` | `cut-asks-nothing` |
| 7. Undo and Redo | `undo-comes-in-the-wrong-order`, `redo-comes-in-the-wrong-order`, `undo-leaves-nothing-to-redo`, `redo-leaves-nothing-to-undo`, `undo-keeps-the-settings` |  |
| 8. Everything else changes no map | `opening-undoes`, `escape-clears-redo`, `a-drag-clears-redo-at-once` | `no-removes`, `closing-removes`, `no-undoes`, `no-redoes`, `clicks-outside-do-nothing` |

- **`yes-stops-after-undo-and-redo`** breaks no law. When a map was changed and Undo and Redo brought back what it held, the law allows a Yes to work or to do nothing. The model has it work, as the editor does, so the test is stricter here than the law.
- **`limit-counts-redo-too`** shows only when a history ends right after it. That is why the second one ends with 50 changes, two Undos and a change.
- **`door-brush-opens`, `new-floors-get-no-finish`, `fill-crosses-walls` and `paste-loses-a-portal`** are about what a tool draws, which the law takes as given. The test notices them by its reference for what each tool should draw.
- **`refused-change-keeps-its-good-part`** was a change to the kernel until 2026-12-31. Since #167 the editor finds out that a stroke is refused before it asks the kernel, so this test no longer sees a kernel that keeps a part of a refused change. Others do, such as [edit_batches.rs](../../../../tests/edit_batches.rs) and the requests of [ID1's test](../../../../crates/editor-model/tests/given_numbers/requests.rs). The change is now in the editor, where the stroke is refused.

The histories run side by side. When several fail, the one that `breaks.txt` names can differ from run to run.

## A larger run

1,000 other histories of 250 steps (seeds 20,000 to 20,999), in a disposable copy of the same code: all agree. How often the answers to a question came late:

| When Yes is pressed | Yes | |
| --- | --- | --- |
| Another map is open | 1,315 | Nothing happens |
| The map has changed | 1,117 | Nothing happens |
| Other things happened, and the map is as it was | 939 | It works |
| The map was changed and holds the same again | 612 | It works, after Undo and Redo |
| | 556 | Nothing happens, after changes by hand |

The button was let go without a drag 1,002 times, and nothing happened.

## Again

From the root of a disposable copy, with this folder in `$here`:

```sh
python3 -I $here/breaks.py $here/breaks.json results.txt                    # 10 minutes
python3 -I $here/breaks.py $here/breaks-desktop.json results-desktop.txt    # 2 minutes after the first build, needs Bevy's Linux packages
```

For the larger run, change `SEEDS` in `crates/editor-model/tests/map_work/mod.rs` and [make the answers again](../../../../verification/map-work-161/README.md#the-model-and-the-real-code).
