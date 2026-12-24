# #286: stair flights retired, one project format

Before is `master b719690`. After is `7ba8632`; later commits only change docs. Everything ran on one Linux machine with software Vulkan and synthetic projects.

| Question | Check | Result |
|---|---|---|
| Do maps without stairs still compile the same? | `compile_parity.rs` compiles 40,000 random maps on each side: steps, ramps, stacked floors, walls, doors, openings, portals, custom surfaces, odd dimensions. It prints what each map came to and a hash of its links, walk verdicts, obstructions, blocks, ramps and routes, and tries every step. | Both outputs are identical, byte for byte (SHA-256 `b851a645794905f492940e632c4af36de348f7d6a55ad4be7cc1a986324d62d2`): 992,604 clear walks, 1,360,487 blocked links, 72,547 portals, 50,385 ramps, 175,829 floors without headroom. |
| What happens to earlier projects? | `formats.py` opens seven of them with the new build, three of them with stairs, and the new samples with the old build. | Every one is refused and no file changes (`formats.txt`). |
| Did the samples lose anything? | `formats.py` compares each sample's records across the two formats. | The same content. Culvert Crossing and B2F Cistern no longer count the IDs of two stairs they once held. |
| Does the editor work? | `run.sh` sends real keys and clicks on a private headless Sway through [`tools/native-check.py`](../../../../tools/native-check.py), 1366×768 at scale 1. | See below. |
| Would the tests notice a broken save? | `mutate.py` breaks the format check and the saves in fifteen ways, one at a time. | A named test fails each time (`mutations.txt`). |

The standard check of `native-check.py` (paint, save, pan, zoom) passes on the new Lantern Abbey at scale 1 and 1.5. `inputs.sha256` hashes both editors and every project, and `traces/` holds the input and the hash of each capture.

**In the editor**

- `save`: a floor is painted at 0.07 and saved with Ctrl+S. Before, that asked for a new folder. Now it saves in place. Then the file is changed from outside and Ctrl+S is pressed again: a warning shows and the outside bytes stay.
- `outliner`: the list of links reads "Portals" instead of "Stairs and portals".
- `walk`: Lantern Abbey from Start #288 up its ramp to #173, a turn, and back. All pictures are identical before and after.
- `open` and `save-as`: File > Open on a Lantern Abbey from before its stairs were replaced, and Save As over it. Both are refused and the folder doesn't change. `portal.py` stands in for the system's folder picker.

**Run it:** put `compile_parity.rs` in `examples/` of each side and compare `cargo run --release --example compile_parity -- 40000`. `formats.py`, `run.sh` and `mutate.py` say what they need at the top. The stair samples come from the generators at `161eb94` (Lantern Abbey), `3ef5e73` (Culvert Crossing) and `06ef585` (Strata), the others from `master b719690` and this change.

**Not shown:** a real GPU, macOS, Windows and the owner's desktop.
