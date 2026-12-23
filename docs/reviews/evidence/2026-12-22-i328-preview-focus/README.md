# #328: Preview keeps playing on focus loss, plays on Reload and resumes on a click

Before is `master 5132b26`, after is `48b2630` on `i328-preview-focus-reload-click`: that master, with #338 (repeating nudges), merged into this change. Both are release builds (`cargo build --release --locked --offline`) from clean checkouts and carry their own commit stamp. They are hashed in `binaries.sha256` with the fixture.

**Fixture:** the Cardinal corridor from `cargo run --example walk -- create DIR`: #10, #20 and #30 from west to east, a wall at the east end, start #10. Every case plays from Start and turns Right first.

**Display:** private headless Sway, no Xwayland, pixman, software Vulkan (`host.txt`), dark theme. Each case runs at 1280×720 and 1366×768, each at `--scale 1` and `1.5`. The other window is a small terminal floating over the Map View. `seat.py` sends real compositor pointer and key events, and a key stays physically down until the script lets it go.

**Run it:** `bash run.sh BIN_DIR CARDINAL OUT BEFORE_SHA AFTER_SHA`, with `editor-before` and `editor-after` in `BIN_DIR`, then `python3 summary.py OUT`, `python3 checks.py OUT` and `python3 motion.py OUT DEST`. They need Pillow and tesseract, which reads the buttons, status line and status bar out of each frame. `trace.json` in the [published runs](https://github.com/TrainerX493/BDRPG/tree/1ff2036f7c1c109c02c9949fe179c17d7b919091/branch-i328-preview-focus-reload-click/runs) lists every key, click and window switch with its time, and at each stop the playback state, Tile Space, facing and revision in the dock and the window that Sway says has focus. `screenshots.sha256` hashes every frame kept.

`summary.txt` has every stop on both builds. All four sizes agree at every one.

| Case | What it does | Before | After |
|---|---|---|---|
| `focus` | Hold Up, switch windows mid-step, come back with Up still down | Paused partway to #20 | Playing. The step finishes at #20 while the other window has focus, and nothing more moves |
| | Let Up go and press it | Still paused | One step, to #30 |
| | The same with Left held | Still paused | One turn, no second one on return |
| | Drag to look around, switch away and back with the button still down | (paused, no look) | The view faces forward as focus goes and stays there |
| | Another workspace and back | Paused | Playing |
| `resume` | Pause mid-step, then Ctrl+click, right-click and drag in the view, and click below and outside it | Paused | Paused, the picture unchanged |
| | One click in the view | Nothing | Playing. The step finishes at #20, and the click adds no step, turn or look |
| | A click while playing | (paused) | Nothing |
| `reload` | Paint a floor, Pause, Reload | Paused on r1 | Playing on r1 |
| | Erase the player's own tile and Reload while playing | Pauses and gives the reason | Keeps playing and gives the reason |
| | Reload again while paused | Paused, with the reason | The same |
| `input` | Paint, middle-drag and Ctrl+wheel in the Map View while playing | | The whole window matches the old build byte for byte after each |

`checks.py` compares the pictures behind the look, mid-step, refused-gesture and Map View rows (`checks.txt`).

**X11:** `x11.sh` repeats the held key on a private Xvfb with an X11 window (`x11-before.txt`, `x11-after.txt`). X11 goes on repeating a key that was down before the window had focus, and winit passes the first repeat on as a fresh press. Without `focus_keys.rs` the walk went on to #30 and bumped its wall as soon as focus returned. With it the player stays at #20, and a key let go while away works on its next press, also when the editor had focus for a moment in between.

**Mutations** (`mutate.py`, output in `mutations.txt`): each of fifteen changes to the new behaviour fails at least one named test. Two parts have no test that can fail alone. Focus loss also ends a look through `inventory::allowed`, so the reset in `release_inputs` is a second guard. And no test sends winit's synthetic key press, because it can't be built outside winit, so `x11.sh` covers that link.

**Other desktop checks at `48b2630`:** `tools/verify-desktop.sh` exits 0 with 456 tests.

**Earlier runs** compared `master 13e4bbc` with `09cff3d`, before #338 merged. Every stop read the same then, and reviewer R1 repeated them with the same result.

**Known gap:** Ctrl or Shift pressed in another window and still down on return isn't seen, on X11 and Sway alike, so such a Ctrl+click resumes. Bevy doesn't report it, and every shortcut is affected the same way, before this change too.

**Not shown:** the light theme, macOS, Windows, a real GPU, keyboard or window manager, and the owner's desktop.
