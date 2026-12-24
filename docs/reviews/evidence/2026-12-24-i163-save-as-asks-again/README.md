# #163: Save As asks again when what it asked about has changed

Before is `master 533f1ee`, which this branch has merged. After is `7243374`; later commits add only this folder. Both are release builds (`cargo build --release --locked`) from clean trees, each carrying its own commit stamp. `binaries.sha256` hashes them.

## In the real editor

`run.sh BEFORE_EDITOR AFTER_EDITOR /tmp/k` drives both builds through [`tools/native-check.py`](../../../../tools/native-check.py): private headless Sway, real pointer and key input, software Vulkan, dark theme, 1366×768 at display scale 1 and 1.5 (`host.txt`), on `fixtures/project-v2.json`. It chooses **File → Save As** for a folder that holds another project. While the question is open, it changes that project the way a second editor saves: a new file renamed over the old one. Then it presses the button.

| Case | What changes while the question is open | Before | After |
|---|---|---|---|
| `replaced` | The project there is saved again. Press **Replace** | The newer version is replaced, and the status bar says "Saved" | Nothing is written. **Replace project?** comes back with "Nothing was saved: this folder changed in the meantime." **Replace** then saves |
| `repaired` | The damaged file there is a whole project again. Press **Keep a copy and save** | The repaired project is replaced, with no copy | Nothing is written. **Replace project?** asks about the project that is there now. **Replace** then saves |

Both scales give the same results. `steps.py` holds the steps, `outcomes.txt` what the folder held at each point, and `screenshots.sha256` hashes the captures. The pictures show the path, so another output folder gives other hashes.

## Two saves at the same moment

`race.sh CLONE [before]` runs `race.rs` in a disposable clone under `strace`, which holds renames back for two seconds. A second editor's save then starts between the first one's last check and its rename. Results: `race-before.txt` and `race-after.txt`.

| Second save | Before | After |
|---|---|---|
| Save As during a Save | Both report success, and one version is gone | The second is refused: another program is saving in this folder |
| Save during a Save As | The same | The same |
| Save As during a Save As | The same | The same |

The suite holds the same moment open without `strace`: `no_save_lands_between_another_ones_last_check_and_its_rename` tries 32 combinations of a first save, a second save and what the folder holds.

## Mutations

`mutate.py`, run from a disposable clone, breaks the rules in 26 ways, one at a time. A named test fails each time (`mutations.txt`).

D5 and D8 cover double clicks. In the folder dialog **Save** sits where **Replace** then appears, so on `533f1ee` a double click on it replaces the project there before anyone can read the question (tried with the steps of `a_double_click_answers_only_one_question`).

## The branch for other systems

macOS and Windows take no lock and compare only bytes. `elsewhere.sh NEW_DIR` checks that code in a scratch copy with the `target_os = "linux"` conditions in `src/storage*` reversed. Clippy passes there, and so do the unit tests, `tests/project.rs`, `session.rs` and `clipboard.rs`, without the tests that need the lock. `tools/verify.sh` also runs Clippy on the real branch for wasm32.

**Not shown:** a real macOS or Windows, a real GPU, network folders, the light theme, Save As through the system's folder picker, and the owner's desktop.
