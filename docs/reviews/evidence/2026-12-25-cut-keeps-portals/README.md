# Cut keeps portals

Before is `master 984f99c`, after is `5b845b9` on `cut-keeps-portals`. Only tests and docs changed after it. Both are release builds (`cargo build --release --locked`) from clean checkouts, each carrying its own commit stamp. `binaries.sha256` hashes them.

**Fixture:** the Archive map that `cargo run --release --example walk -- create DIR` writes: five floors, one door, the Start on (0, 1) and one portal from (2, 0) to (0, 1). It has no random input.

**Display:** `tools/native-check.py` on private headless Sway, pixman, software Vulkan, no Xwayland, dark theme (`host.txt`). The window fills 1280×720 at scale 1 and 1366×768 at scale 1.5. Clicks and keys go through the compositor. **Overlays → Links** is on, which draws a portal as a violet arrow. Each run starts with an empty home folder and its own copy of the project.

**Run it:** `bash run.sh BIN_DIR FIXTURE OUT BEFORE_SHA AFTER_SHA`, with `editor-before` and `editor-after` in `BIN_DIR`. `drive.py` holds the steps and `points.json` the positions. `outcomes.txt` has the floors and portals that each run saved, `traces/` each run's input with the hash of every capture, and `screenshots.sha256` hashes the captures.

| Case | What it does | Before | After |
|---|---|---|---|
| `move` | Paste a second room, which has no Start. Press Delete, cancel, then cut the room and paste it three rows lower | Delete and Cut both ask about 1 portal. The moved room has none | Delete still asks. Cut goes ahead and says "plus 1 portal". The moved room has its portal, with a new ID and the same direction |
| `whole` | Cut all five floors, paste twice, undo three times, redo three times | Asks about "1 portal and the Start". No portal in either paste | Asks about the Start only. Each paste has its own portal. Undo gives back the first room and its portal, ID 1; Redo gives both pastes with the same IDs as before |
| `part` | Cut the floors without the one where the portal ends | Asks about 1 portal, which is lost | The same: "The copy left out 1 portal" |

Both windows give the same results.

**Mutations** (`mutate.py`, output in `mutations.txt`): 15 deliberate breakages, such as a cut that counts every portal as lost, a delete that asks as a cut does and a cut that never asks. Each fails a named test. Review R1 found three gaps, now M13 to M15: a cut that asks only about portals, a portal from a floor to itself counted as lost, and a cut that keeps the last copy's turn.

**Other checks:** `cargo fmt --check` in both workspaces; Clippy in both with warnings as errors; `tools/verify-desktop.sh` exits 0, including 530 desktop tests in release; `tools/native-check.py` reports `passed` for paint, save, pan and zoom at both sizes. GitHub's Verify and Desktop jobs ran the full suite. Builds and tests ran under a 6 GiB memory cap without swap.

The first two runs of `verify-desktop.sh` stopped at the folder picker probe, because this machine's default Python 3.13 can't load the PyGObject that Ubuntu builds for 3.12. The result above is the whole script again with Python 3.12 first in `PATH`.

**Not shown:** cutting to another map, turning or mirroring a cut and other heights in the real window (`crates/editor-model/tests/clipboard.rs` covers them), the light theme, macOS, a real GPU and the owner's desktop. The green paste preview doesn't draw portals.
