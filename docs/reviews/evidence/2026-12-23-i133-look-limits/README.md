# #133: limits on looking up and down, and when the view faces forward

Before is `master 4dca61d`, after is `7b63350` on `i133-preview-look-limits`, with that master merged in. Both are release builds (`cargo build --release --locked`) from clean checkouts, and `run.sh` checks that each binary carries its own commit. `binaries.sha256` hashes them.

**Fixture:** the 3×3 room of the [#335 evidence](../2026-12-23-i335-camera-height/), at elevation 0.50 with automatic walls and a step and a smooth rise to its east. The player starts in the middle, Tile Space #5, facing North.

**Display:** [`tools/native-check.py`](../../../../tools/native-check.py) `--steps steps.py`: private headless Sway, pixman, no Xwayland, dark theme, software Vulkan (`host.txt`). Input goes through the compositor. The window fills a 1280×720 or 1366×768 output at scale 1 or 1.5. Each run starts with an empty home folder. The pointer is part of a frame.

**Run it** from the repository root: `bash run.sh BIN_DIR OUT BEFORE_SHA AFTER_SHA`, with `editor-before` and `editor-after` in `BIN_DIR`, then `python3 compare.py OUT`. `screenshots.sha256` hashes the frames recorded here, and `traces/` holds each run's input trace with the hash of every capture.

| Case | What it does | Result (`comparison.txt`) |
|---|---|---|
| `same`, 4 windows, both builds | With the settings Preview starts with: hold six drags in Limited and two in Full, let go, then step, back up, turn and walk onto the smooth rise, and drag there | In every window the whole frames match master: 57 of 60 byte for byte, and the other three, all held drags, with no pixel off by more than 1 of 255 levels. |
| `look`, 4 windows, both builds | Drag right as far as Limited goes, let go, press Up. After first chooses **When you walk or turn** | The same drag gives both builds the same picture. Before faces forward on release, and Up steps North to #2. After stays turned, and Up turns East and steps to #6. |
| `menu`, 4 windows, both builds | Open **View → Preview free-look** | The two limits and the three choices fit in every window. |
| `limits`, 4 windows, after only | Choose the key, type 90 and 90, look straight up and down, then type 20 for down with the view still tilted | The menu stays open while typing. The tilted view follows the smaller limit. The file holds `limited`, `up 90`, `down 20`, `return key`. |
| `wall`, after only | With **When you walk or turn**: step North and East into the corner #3, look left at the north wall, and hold Up | The player turns North and stays on #3, the view comes round to the wall, and then it nudges. The hint reads **North: exterior wall**. Ten frames, 03 to 12, show it. |
| `taps`, after only | With **Full** and **When you walk or turn**: look right along the passage and tap **Up** twice, the second time within the first step | The player walks two steps to #10, and in all 14 frames the view looks straight along the passage (0.1% of its pixels differ from its mirror image at most). On `1af5455`, before review R2, it swung to the right wall and back: up to 51%. |
| `key`, after only | With **Full** and the key: look right, step, turn left, pause, resume, drag on, press V | The view stays turned through all of it until V. |

**Mutations** (`mutate.py`, output in `mutations.txt`), at `7b63350`: 43 deliberate breakages, such as a shared limit, a drag remembered past its limit, a view that jumps, a wall that leaves you facing ahead, a save during a drag and a menu that closes on a number. Each fails a named test. M29 to M43 cover what the reviews found.

**Other desktop checks at `7b63350`:** `cargo fmt --check` in both workspaces; Clippy with `-D warnings`, default and `--features remote`; 518 tests, 524 with `remote`; `tools/verify-desktop.sh` exits 0; `tools/native-check.py` without `--steps` paints, saves, pans and zooms on both builds. Their frames match except for the pointer position in the status bar after the pan, which also differs between runs of the old build.

**Earlier rounds:** the recordings, checks and mutations of the time passed at `479916a` against `master 06ef585`, before review R1 (folder at `fb90bcf`). At `1af5455` the recordings and checks passed too, but two of 39 mutations didn't: one failed to compile and one went unnoticed. R2 reported both.

After `7b63350` one test changed, `the_click_that_closes_the_look_menu_leaves_the_map_and_the_paused_picture_alone` (review R3). Clippy and that test pass, and M42 and M43 still fail it.

**Not shown:** the light theme, macOS, a real GPU, touch, a narrower dock and the owner's desktop. The easing back is checked frame by frame in a test (`walking_turns_to_the_side_in_view_and_the_view_faces_forward_again`), because software rendering catches only a few frames of a 0.24 s step.
