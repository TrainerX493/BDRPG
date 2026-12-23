# #292: the cooler Preview colors

Before is `master 7d35ab7`, after is `f44d3d3` on `codex/292-preview-palette`, which is that master with seven RGB constants changed in `desktop/src/preview/scene.rs`. Both are release builds (`cargo build --release --locked`) from clean checkouts, each carrying its own commit stamp with `dirty: false`. `binaries.sha256` hashes them.

**Fixtures:** `fixture/`, written by `fixture.rs`, is a 3×3 room that shows every colored material from its middle: a painted wall, a door with nothing behind the floor beyond it and an automatic wall to the north, an ordinary Step to the east and a stair flight to the west. Lantern Abbey and Culvert Crossing are `cargo run --release --example demo_project -- abbey` and `bridge_project -- bridge`.

**Display:** private headless Sway, pixman, no Xwayland, software Vulkan (`host.txt`). The live runs use the dark theme, with input through the compositor (`seat.py` from the [#314 evidence](../2026-12-22-i314-lower-camera/) and `Run` from the [#335 evidence](../2026-12-23-i335-camera-height/)). Both builds get exactly the same input.

**Run it:** `bash run.sh BIN_DIR fixture ABBEY BRIDGE OUT BEFORE_SHA AFTER_SHA`, with `editor-before` and `editor-after` in `BIN_DIR`, then `python3 compare.py OUT`. `screenshots.sha256` hashes every frame recorded here, and `traces/` holds each live run's input trace.

| Case | What it does | Result (`comparison.txt`) |
|---|---|---|
| `look`, 4 windows | Play with the starting (High) camera, then turn right four times: 1280×720 and 1366×768, each at scale 1 and 1.5 | Every material is drawn in its new color. Only pixels inside the 3D picture change. |
| `input` | With the walk running, Ctrl+F: click a floor, drag a stroke of floors. Ctrl+W: click a wall. Middle-drag to pan, Ctrl+wheel to zoom out and in, then turn and step in Preview | Each edit, pan and zoom changes the Map View, the same way in both builds. Only pixels inside the 3D picture differ between them. |
| `tour-abbey`, `tour-bridge` | `fixtures/abbey-tour.json` (82 frames) and `bridge-tour.json` (190 frames): doors, ramps, a stair, turns, and passing under and over the deck | `trace.jsonl` is byte-identical. Only the 3D picture changes. |
| `tour-abbey-light` | The Abbey tour with the light theme at scale 1.5 | The same. |

**Can you still tell things apart?** `comparison.txt` ends with the contrast ratio and color difference of neighboring materials, before and after. The floor checker, walls against floors, doors against both kinds of wall and Step fronts against walls and floors are all at least as distinct as before. These are closer:

- **Painted and automatic walls:** color difference 13 to 8, with the same brightness ratio. Direction shading can bring them closer still: where a painted east wall meets an automatic north wall, it goes from 5.8 to 2.7, with a contrast ratio of 1.10 before and 1.09 after (measured in review R1 on `corner-fixture/`; the pictures are with the PR's evidence). The corner still shows, because the height marks bend there, but you can hardly tell which of the two walls is the painted one.
- **Stair treads:** against their own fronts, 22 to 12, and against painted walls in brightness only, 1.41 to 1.03, now teal against blue-gray. Both are easy to tell apart in the pictures.
- **Floors against the void:** contrast 3.19 to 2.86 for the darker floor and 4.01 to 3.70 for the lighter one, still ample.

In a simulation of red-green color blindness (deuteranopia, review R1) the teal turns nearly gray beside the walls. Steps and stairs can still be recognized by their shape and because they have no height marks.

**Other desktop checks at `f44d3d3`:** `cargo fmt --check` in both workspaces; Clippy with `-D warnings`, default and `--features remote`; 487 tests, 493 with `remote`; `tools/verify-desktop.sh` exits 0. Later, `tools/native-check.py` (#342) ran on the build merged with `master 1795284`, which changes no editor code: `passed` on this fixture at 1280×720 and on Lantern Abbey at display scale 1.5.

**Earlier captures:** the owner approved these exact seven colors from [matched captures](https://github.com/TrainerX493/BDRPG/tree/943d809b3b81610033ba3dc1efd6ac62b43684b4/branch-codex-292-preview-palette) of `adc376a`, made on Intel Iris Xe before #312 (ramp walls) and #340 (camera height). The colors haven't changed since.

**Not shown:** macOS, a real GPU on this revision and the owner's desktop.
