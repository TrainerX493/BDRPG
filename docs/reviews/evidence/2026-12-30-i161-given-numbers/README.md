# #161: breaks of the game's code against ID1's model

What [the comparison with the model of ID1](../../../../verification/given-numbers-161/README.md#the-model-and-the-real-code) relies on. Made on 2026-12-30, on a 4-core x86_64 Linux machine with Rust 1.100.1, Bend 2.0.41 and Lean 4.34.0. The game's code is that of master `45b9885`. The list was made again on 2026-12-31, with the one wall type of [#167](https://github.com/TrainerX493/BDRPG/issues/167) (`c276e8ba`) and the histories that it changed. The same tests notice the same changes.

| File | Shows |
| --- | --- |
| [breaks.json](breaks.json), [breaks.txt](breaks.txt) | 59 small changes to the kernel and the editor model, each made alone, and what the two tests of `given_numbers` then say first: the one with the editor, and the one with requests to `Project::edit_map`. And one change that makes no difference |
| [breaks.py](breaks.py) | Makes both |

Each of the 59 is noticed, and by the model's answers alone (`model:` in the list): after a step the test asks the model first, and only then hears what its own reference found. 26 are noticed in both tests, 26 only in the requests and 7 only in the editor.

| Law | Changed |
| --- | --- |
| 1. Undo forgets which numbers were given out since, Redo or opening counts only what is on the map | `undo-forgets-*`, `redo-forgets-*`, `opening-forgets-*`, each for floors, sides, portals, Custom Surfaces and anchors |
| 1. A used number is taken again: the highest one, any that nothing has now, one that a removal freed, one that is twice in a change | `highest-again-*`, `used-is-free-*`, `removing-frees-*`, `twice-in-one-change-*`, each for all five kinds |
| 1. Others | `two-sides-one-number`, `replaced-in-one-change`, `forgets-with-the-oldest-step`, `sides-count-as-floors`, `undo-swaps-two-floors`, `opening-swaps-two-sides` |
| 2. The next numbers are refused, or aren't the next ones | `next-is-refused-*` for all five kinds, `offers-one-too-high`, `a-stroke-counts-once`, `a-stroke-reuses-*`, `a-fill-reuses-floors`, `a-paste-reuses-*` |
| 3. A copy stays behind, or a thing gets another number | `a-moved-wall-stays`, `a-moved-side-is-renumbered`, `a-moved-floor-is-renumbered`, `undo-numbers-sides-anew`, `opening-numbers-sides-from-1` |

- **Law 3 is an upper limit.** It doesn't say that a thing stays on the map. The tests do notice a lost thing, since they compare all that is there.
- **`undo-forgets-*`** changes the step that Undo and Redo share. `redo-forgets-*` is about Redo alone.
- **`redo-takes-nothing-along`** breaks nothing, and nothing notices it. A change ends Redo, so the state that Redo brings back always knows the highest numbers already.
- **The 26 that only the requests notice** are about wrong requests, about Custom Surfaces and anchors, or about removing a portal by itself. No tool does any of these.

The histories run side by side. When several fail, the one that `breaks.txt` names can differ from run to run.

## A larger run

1,000 other histories of 260 steps with the editor (seeds 20,000 to 20,999) and 1,000 of 200 steps with requests (30,000 to 30,999), in a disposable copy of the same code: all agree. That is 7,639 maps. How often a new floor, side, portal, Custom Surface or anchor came when the thing with the number just before was gone:

| Gone by | Editor | Requests |
| --- | --- | --- |
| Undo | 5,736 | 7,708 |
| Redo | 2,087 | 111 |
| A removal | 3,619 | 1,357 |
| Any of these, and the project was opened since | 7,059 | 6,579 |

In the requests 53,946 of the changes had to be refused, and all were: 40,775 for the number of something new, and 13,171 for moving or removing a floor that isn't there. That goes by the first thing wrong in the change. A number was wrong when something has it, when it isn't higher than the highest one used before the change, also if it had only been skipped, or when the same change used it already.

## Again

From the root of a disposable copy, with this folder in `$here`:

```sh
python3 -I $here/breaks.py $here/breaks.json results.txt    # 20 minutes
```

For the larger run, change `EDITOR` in `crates/editor-model/tests/given_numbers/mod.rs` and `REQUESTS` in `requests.rs` beside it, and [make the answers again](../../../../verification/given-numbers-161/README.md#the-model-and-the-real-code).
