# PR 324: copying floors carries the portals between them

Before is `master ab3e5d8` (`84e13cb`, merged since, adds only a kernel test and docs), after is `1cc3e11` on `p4-copy-internal-portals`. Both are release builds (`cargo build --release --locked`) from clean checkouts, each carrying its own commit stamp. `binaries.sha256` hashes them.

**Fixture:** the Archive map that `cargo run --release --example walk -- create DIR` writes: five floors, one door, the Start on (0, 1) and one portal from (2, 0) to (0, 1). It has no random input.

**Display:** `tools/native-check.py` on private headless Sway, pixman, software Vulkan, no Xwayland, dark theme (`host.txt`). The window fills 1280×720 at scale 1 and 1366×768 at scale 1.5. Clicks and keys go through the compositor. **Overlays → Links** is on, which draws a portal as a violet arrow. Each run starts with an empty home folder and its own copy of the project.

**Run it:** `bash run.sh BIN_DIR FIXTURE OUT BEFORE_SHA AFTER_SHA`, with `editor-before` and `editor-after` in `BIN_DIR`. `drive.py` holds the steps and `points.json` the positions. `outcomes.txt` has the floors and portals that each run saved, `traces/` each run's input with the hash of every capture, and `screenshots.sha256` hashes the captures.

| Case | What it does | Before | After |
|---|---|---|---|
| `whole` | Select all five floors, copy, turn right once, paste at (6, 0), undo, redo | The paste has no portal. The message says a portal was left out | The paste has its own portal, ID 2, from (7, 2) to (6, 0): the same two floors after the turn. One Undo takes the floors and the portal back, Redo returns both. The message says "plus 1 portal. Left out the Start" |
| `part` | The same without the floor where the portal ends | No portal | No portal, and the message says "Left out 1 portal" |
| `cut` | Cut all five floors, confirm, paste | No portal | No portal, as before: "The copy left out 1 portal and the Start" |

Both windows give the same results.

**Mutations** (`mutate.py`, output in `mutations.txt`): 18 deliberate breakages, such as a portal that runs backwards, one that leads out but is carried anyway, a reused ID and a cut that carries portals. Each fails a named test. In earlier runs M12 (a refused paste also blames its portals) and M16 (two pasted portals share an ID) passed every test, so the history test now checks which problems a refused paste names, and a new test copies five portals at once. Review R1 found two more gaps, now M17 and M18, each with its own test.

**Other checks at `1cc3e11`:** `cargo fmt --check` in both workspaces; `tools/verify-desktop.sh` exits 0, including 510 desktop tests in release; `tools/native-check.py` reports `passed` for paint, save, pan and zoom at both sizes. GitHub's Verify and Desktop jobs ran the full suite, Clippy and the debug desktop tests, with and without `remote`. Builds and tests ran under a 6 GiB memory cap without swap.

**Not shown:** pasting on another map, mirroring and other heights in the real window (`crates/editor-model/tests/clipboard.rs` covers them), the light theme, macOS, a real GPU and the owner's desktop. The green paste preview doesn't draw portals.

**Earlier run:** review R1 inspected the captures of `724a003`. The run at `1cc3e11`, after its fixes, gave the same 48 pictures byte for byte. The pictures in the PR are those.

**From review R1:** `probe_r1.rs` (copy it into `crates/editor-model/tests/`) compares random copies and pastes with a naive reference, and passes at `1cc3e11` too. `mutate_r1.py` holds the reviewer's own breakages for `44d8197`.
