# #167: breaks of the wall rule

Which tests notice when the editor treats walls in another way than [the data model](../../../DATA-MODEL.md) says. Made on 2026-12-31, on a 4-core x86_64 Linux machine with Rust 1.100.1. The game's code is that of `c276e8ba` ([#422](https://github.com/TrainerX493/BDRPG/pull/422)).

| File | Shows |
| --- | --- |
| [breaks.json](breaks.json), [breaks.txt](breaks.txt) | 70 small changes to the editor model and the kernel, each made alone, and which tests then fail: those of single cases, by their files, and the generated histories of [mixed_map_histories.rs](../../../../crates/editor-model/tests/mixed_map_histories.rs) |
| [breaks.py](breaks.py) | Makes both |

| Part | Changed |
| --- | --- |
| 2. When the rule runs | `the-setting-walls-the-map`, `exact-hits-count-as-painted`, and for Paste `paste-*` |
| 3. Which walls a painted or moved floor opens | `opens-*`, `old-neighbor-*`, `one-old-neighbor-keeps-the-side` |
| 4. Which sides get a wall | `no-floor-*`, `no-wall-*`, `fills-old-gaps*`, `floor-that-stays-at-another-height-forgotten`, `walls-between-near-floors`, `walls-with-auto-wall-off`, `walls-are-doors`, `the-first-wall-is-forgotten`, `a-fill-has-no-walls` |
| 4, for Cut and Delete | `cut-*`, `a-picked-side-*`, `removing-a-side-walls-the-rest` |
| 5. Which one stays when several walls, doors or openings come to one side | `meet-*`, `moves-a-side-that-another-floor-holds`, `raw-move-lets-walls-meet`, `preview-forgets-that-walls-meet`, `hint-forgets-that-walls-meet` |
| 6. One step, or nothing at all | `walls-are-a-second-step`, `walls-after-erase-are-a-second-step`, `a-refused-cut-still-copies` |
| 7. Numbers | `numbers-*`, `last-number-is-never-given`, `one-number-is-skipped`, `out-of-numbers-leaves-walls-out`, `hint-*-numbers` |
| 8. The order of sides | `order-by-*` |

## Result

69 of the 70 are noticed. The generated histories alone notice 60, and the tests of single cases 68:

- **By single cases only (9):** `raw-move-lets-walls-meet`, `preview-forgets-that-walls-meet`, `hint-forgets-that-walls-meet`, `no-wall-at-the-end-of-the-grid`, `a-refused-cut-still-copies`, `last-number-is-never-given`, `out-of-numbers-leaves-walls-out`, `hint-never-looks-at-the-numbers` and `hint-looks-at-too-few-numbers`. The histories have no raw edits, no floor at the end of the grid and no map that runs out of numbers, and they don't ask for the hints.
- **By the histories only (1):** `old-neighbor-only-if-a-pair`.
- **By nothing (1):** `a-picked-side-keeps-the-whole-floor-open`. By reading, it changes no answer. With it, a floor that stays gets no wall at all when one of its sides was picked. A selection is one rectangle, so a floor outside it touches it on one side only, and that side was picked.

In the first run no test noticed `no-wall-at-the-end-of-the-grid` and `hint-looks-at-too-few-numbers`, and only the histories noticed `no-floor-within-0.71`. The last three tests of [i167_unified_walls.rs](../../../../crates/editor-model/tests/i167_unified_walls.rs) are for these. `breaks.txt` has the results with them.

The rule itself was compared too. A second program, written from the agreed words and without the editor's planner, gave the same floors, sides, kinds, numbers, highest numbers, copies, Undo and Redo as the real `Session` in 110,000 random histories with 6.6 million steps. That program isn't in the repository. Its rule is also in the reference of [mixed_map_histories.rs](../../../../crates/editor-model/tests/mixed_map_histories.rs), which runs in the normal suite.

## Again

From the root of a disposable copy, with this folder in `$here`:

```sh
python3 -I $here/breaks.py $here/breaks.json results.txt    # 25 minutes
```
