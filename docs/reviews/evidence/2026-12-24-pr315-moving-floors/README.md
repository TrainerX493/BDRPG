# PR 315: Paint moves a nearby floor instead of stacking another

Before is `master 41033eb`, after is `95eeb0e` on `i124-paint-replacement`. Both are release builds (`cargo build --release --locked`) from clean checkouts, each carrying its own commit stamp. `binaries.sha256` hashes them.

**Fixture:** `fixture.py` writes two small maps. Its docstring lists their floors, walls and Start. It has no random input.

**Display:** `tools/native-check.py` on private headless Sway, pixman, software Vulkan, no Xwayland, dark theme (`host.txt`). The window fills 1280×720 at scale 1 and 1366×768 at scale 1.5. Clicks and keys go through the compositor. **Color by elevation** is on. Each run starts with an empty home folder and its own copy of the project.

**Run it:** `bash run.sh BIN_DIR OUT BEFORE_SHA AFTER_SHA`, with `editor-before` and `editor-after` in `BIN_DIR`. `drive.py` holds the steps and `points.json` the positions. `outcomes.txt` has the floors and sides that each run saved, `traces/` each run's input with the hash of every capture, and `screenshots.sha256` hashes the captures.

| Case | What it does | Before | After |
|---|---|---|---|
| `raise` | Drag 0.30 over three floors at 0.20 with a wall, a door and a clear gap on their north sides. Undo, redo, then walk there in Preview | Three more floors, #16 to #18, 25 cm above the old ones. The sides stay at 0.20, Diagnostics lists 25 problems and the walker can't go on: "multiple routes this way" | #2, #3 and #4 are at 0.30 with their three sides, under the same IDs. One Undo takes it all back. No problems, and the walker steps up onto #3 |
| `shared` | Paint 0.30 on one side of a shared wall, then on the other | Two more floors | The wall stays with the floor that hasn't moved, then follows it. It is wall #4 throughout |
| `far` | Paint 1.00 over a floor at 0.20 | A second floor | The same: 0.80 is out of range |
| `refused` | Paint 0.50 between floors at 0.20 and 0.90, then next to a floor whose own wall is in the way | Adds a floor each time | Nothing changes. The status bar says which cell or side is the reason, in full at both sizes |

Both windows save the same floors and sides.

**Mutations** (`mutate.py`, output in `mutations.txt`): 25 deliberate breakages, such as a range that ends at 0.69 or 0.71, a shared side that leaves with either floor, a moved side that replaces another and a hint that ignores the typed height. Each fails a named test. A first run found three gaps, now each with its own test: M9 (a line pulled back off a refused column stayed refused), and M11 and M12 (`would_change_at` said yes to a click that Paint refuses). There is no M7 or M26, because those two change nothing a user could see: moving the floors one by one instead of as a group (every floor of a stroke goes to one height), and looking up a moved side's new place each time instead of remembering it.

**Other checks at `95eeb0e`:** `cargo fmt --check` and Clippy in both workspaces; `tools/verify-desktop.sh` exits 0, including 515 desktop tests in release; `tools/native-check.py` reports `passed` for paint, save, pan and zoom at both sizes. GitHub's Verify and Desktop jobs ran the full suite, Clippy and the debug desktop tests, with and without `remote`. Builds and tests ran under a 6 GiB memory cap without swap.

**Not shown:** Rectangle and Line, wider brushes, a portal or anchor on a moved floor and an edit under a walk that is already playing, in the real window (`crates/editor-model/tests/i124_paint_replacement.rs` covers all but the last), the light theme, macOS, a real GPU and the owner's desktop.
