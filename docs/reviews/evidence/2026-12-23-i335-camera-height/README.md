# #335: set and read the Preview camera height

Before is `master 5562a31`, after is `f31aed9` on `i335-preview-eye-height`. Both are release builds (`cargo build --release --locked`) from clean checkouts, each carrying its own commit stamp with `dirty: false`. `binaries.sha256` hashes them.

**Fixture:** `fixture/`, written by `fixture.rs`, is a 3×3 room at elevation 0.50 with automatic walls, and a step to 0.60 and a smooth rise to 0.80 to its east. The player starts in the middle of the room facing the north wall, 2.9 m from its face. The strong line at 1.00 on that wall is the mark being measured. `abbey` is `cargo run --release --example demo_project -- abbey` (Lantern Abbey).

**Scale:** both maps use the default dimensions, where 1.00 of elevation is 2.50 m and a cell is 2 m.

**Display:** private headless Sway, pixman, no Xwayland, dark theme, software Vulkan (`host.txt`). The window fills a 1280×720 or 1366×768 output at scale 1 or 1.5. The input goes through the compositor (`seat.py` from the [#314 evidence](../2026-12-22-i314-lower-camera/)). Each run starts with an empty home folder.

**Run it:** `bash run.sh BIN_DIR fixture ABBEY OUT BEFORE_SHA AFTER_SHA`, with `editor-before` and `editor-after` in `BIN_DIR`, then `python3 compare.py OUT`. `points.json` holds the click positions and picture bounds. `screenshots.sha256` hashes the frames recorded here, and `traces/` holds each run's input trace with the hash of every capture.

| Case | What it does | Result (`comparison.txt`) |
|---|---|---|
| `heights`, 4 windows | Play, then Low and High. After only: type 0.5, nudge it up and down, drag it, go back to Low, then High, then 0.50 with the menu closed | Low and High show exactly the pictures the checkbox gave, and the rest of the window matches too, apart from the new Eye readout. The menu never covers the picture. Going back to a height gives the same picture again. |
| `dismiss`, after only | Paint a floor, rest on Low for its hint, type 0 and press Esc, open the menu again and click an empty cell, then click it once more | The hint leaves the other numbers in view. Esc goes back to the height before typing. The click that closes the menu paints nothing, and the next one paints. |
| `title_hint`, 4 windows, after only | Rest on the menu's title for its long hint | The hint shows and covers none of the numbers. |
| `walk` | In the room, then over the step and the smooth rise and into the end wall: 14 keys at the default height | After every key, both builds show the same whole window apart from Eye: Tile Space, facing, revision, gold marker and picture. |
| `abbey` | Lantern Abbey, seven steps from Start | The same. |
| `input` | With the walk running, Ctrl+F and a click paint a floor, a middle drag pans, Ctrl+wheel zooms | Each changes the Map View, and both builds match. One edge pixel of the gold marker can differ after a zoom, also between two runs of the old build; `comparison.txt` names it when it does. |

**Where the 1.00 line appears**, measured in the captured pixels from the middle of the 3D picture, with level pitch from the same spot:

| Window | Picture | Low, 0.30 (0.75 m), Eye 0.80 | High, 0.66 (1.65 m), Eye 1.16 | 0.50 (1.25 m), Eye 1.00 |
|---|---|---|---|---|
| 1280×720 at 1 | 344×194 | 35.5 px above | 28.5 px below | on the middle |
| 1280×720 at 1.5 | 325×183 | 33 px above | 27 px below | on the middle |
| 1366×768 at 1 | 344×194 | 35.5 px above | 28.5 px below | on the middle |
| 1366×768 at 1.5 | 368×207 | 38 px above | 30 px below | on the middle |

The number moves in hundredths, so 0.01 is 2.5 cm here. Limits are 0.02 (5 cm) and 0.72 (1.80 m, the body's height).

**Approved height:** none yet. #335 stays open until the owner tries it and approves a number, recorded in both units.

**Scripted tours:** `tour.sh` from the #314 evidence recorded `fixtures/abbey-tour.json` on both builds. `trace.jsonl` and all 82 frames are byte-identical, so tours keep the High view.

**Mutations** (`mutate.py`, output in `mutations.txt`): 22 deliberate breakages, such as a wrong default, a wrong unit, a height past its limits, a closing click that paints or resumes a paused walk, a hint that covers a number, Preview keys that act while a height is typed and a walk that moves with the camera. Each fails a named test.

**Other desktop checks at `f31aed9`:** `cargo fmt --check`; Clippy with `-D warnings`, default and `--features remote`; 486 tests, 492 with `remote`; `tools/verify-desktop.sh` exits 0.

**Earlier runs:** review R1 inspected captures of `cface0e` and R1b of `7922079`, both against `master 13e4bbc`, before #338 was merged in. R2 inspected `a00ff97` against `5132b26`. R3 inspected `7e554b5` against `5562a31`, with #341 and #339 merged in. This run follows the fixes after R3. The pictures at each height are the same in all five.

**Not shown:** the light theme, macOS, a real GPU, a narrower dock and the owner's desktop.
