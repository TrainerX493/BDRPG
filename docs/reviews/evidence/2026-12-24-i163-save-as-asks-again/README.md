# #163: Save As asks again when what it asked about has changed

Before is `master 493b285`, which this branch has merged. After is `4bb8285`: the answers to [reviews R1, R1b and SL1](../../I163-save-as-asks-again.md) with that master, and one more fix, `d4f3d18`. Later commits of #352 change only this folder and the review summary. The branch of the Bend model (#355) then changed one look of the save, see [below](#a-folder-that-is-swapped-away-and-back). `race.sh` and `elsewhere.sh` ran at `b81e30d`, which has the same `src/` but for one test. Both are release builds (`cargo build --release --locked`) from clean trees, each carrying its own commit stamp. `binaries.sha256` hashes them.

## In the real editor

`run.sh BEFORE_EDITOR AFTER_EDITOR /tmp/k` drives both builds through [`tools/native-check.py`](../../../../tools/native-check.py): private headless Sway, real pointer and key input, software Vulkan, dark theme, 1366×768 at display scale 1 and 1.5 (`host.txt`), on `fixtures/project-v2.json`. It chooses **File → Save As** for a folder that holds another project. In the first two cases, it changes that project while the question is open, the way a second editor saves: a new file renamed over the old one. Then it presses the button. In the third, nothing changes, but **Save** in the folder question is clicked twice at the same spot, which is also on **Replace** in the question that follows.

| Case | What happens | Before | After |
|---|---|---|---|
| `replaced` | The project there is saved again. Press **Replace** | The newer version is replaced, and the status bar says "Saved" | Nothing is written. **Replace project?** comes back with "Nothing was saved: this folder changed in the meantime." **Replace** then saves |
| `repaired` | The damaged file there is a whole project again. Press **Keep a copy and save** | The repaired project is replaced, with no copy | Nothing is written. **Replace project?** asks about the project that is there now. **Replace** then saves |
| `doubled` | The two clicks are 0.4 s apart | The second click replaces the project there | Nothing is written, and **Replace project?** stays open. A later press on **Replace** saves |

Both scales give the same results. At `7243374`, before R1, the `doubled` case still replaced the project at both scales: egui counts only 0.3 s as a double click. `steps.py` holds the steps, `outcomes.txt` what the folder held at each point, and `screenshots.sha256` hashes the captures. The pictures show the path, so another output folder gives other hashes. So can the blinking cursor in the folder question. The pictures in the PR were taken at `2a0f502`, and the same steps still show the same pixels at `4bb8285`.

## Two saves at the same moment

`race.sh CLONE [before]` runs `race.rs` in a disposable clone under `strace`, which holds renames back for two seconds. A second editor's save then starts between the first one's last check and its rename. Results: `race-before.txt` and `race-after.txt`.

| Second save | Before | After |
|---|---|---|
| Save As during a Save | Both report success, and one version is gone | The second is refused: another program is saving in this folder |
| Save during a Save As | The same | The same |
| Save As during a Save As | The same | The same |

The suite holds the same moment open without `strace`: `no_save_lands_between_another_ones_last_check_and_its_rename` tries 32 combinations of a first save, a second save and what the folder holds.

## A file that appears at the last instant

`race.sh` then has another program, which ignores the lock, create `project.json` at varying moments of a Save As into an empty folder, 20,000 times. This is finding F1 of R1. "Lost" means that both were told that it worked, and the other program's file is gone.

| Build | Save As refused | Save As was first, and the other program was told | Lost |
|---|---|---|---|
| `493b285` (`race-before.txt`) | 18 | 8,503 | 11,479 |
| `7243374` (`race-r1.txt`) | 7,124 | 11,026 | 1,850 |
| `b81e30d` (`race-after.txt`) | 13,993 | 6,007 | 0 |

The split depends on timing and differs from run to run. File systems that can't refuse an existing file in the rename, such as NFS, can still lose it. None was available here. In their place, `strace -e inject=renameat2:error=EINVAL`, and the same with `ENOSYS`, made every such rename fail in the workspace's save tests. Saving still works, and only three tests fail, as they should: the one for this last instant, and the two for sidecars that rely on that rename where there are no hard links either.

## Mutations

`mutate.py`, run from a disposable clone, breaks the rules in 64 ways, one at a time. A named test fails each time (`mutations.txt`). The K and M ones were run again at `0d7579e`. The D ones change only the desktop editor, which is the same as at `4bb8285`. K23 to K25 cover the order of the file sync, the rename and the folder sync. The test sees each sync through a hook in the save, so it proves that they are called at the right moment, not what the disk does with them.

K32 to K44 go on after a step that failed or stopped halfway, hide or misreport a failed sync of the folder, look for the last time too early, or delete the old file or move it aside before the rename. Only the tests of `0e18581` and `0d7579e` notice them. In [failed_saves.rs](../../../../crates/editor-model/tests/failed_saves.rs) the system really refuses to write, sync, rename or lock, and M2 and M3 also fail there: they have the editor take a failed save for a good one. In [storage/tests.rs](../../../../src/storage/tests.rs), `a_change_while_the_new_file_is_synced_is_noticed` is about the last look, `a_save_whose_folder_does_not_sync_worked_and_says_so` about the last sync, and `the_old_file_stays_in_place_until_the_rename` about the old file.

## Where the copy of a damaged file goes

`a_kept_copy_stays_in_the_locked_folder` moves the folder away during the save, puts another one in its place while the copy is written, and moves the first one back. Before `d4f3d18` the save replaced the damaged file and its only copy was left in the other folder. The copy now goes through the open folder, by its `/proc/self/fd` name. Mutations K26 and K27 put the old way back, each in its own place, and the test fails. Without a mounted `/proc`, saving over a damaged file is refused before anything is written.

## A folder that is swapped away and back

A save where nothing was found looked for a new file only by its path. Another program could save into that folder, swap it away, and swap it back after that look. Where the file system can't refuse an existing file in the rename, that file was then lost. Since `607f9b9` the save also looks in the folder that it has locked. `a_folder_swapped_away_and_back_hides_no_file` plays this story, and mutation K31 takes the new look out. With this change, `race.sh` was run again: the same outcomes, and 0 of 20,000 lost.

## The branch for other systems

macOS and Windows take no lock and compare only bytes. `elsewhere.sh NEW_DIR` checks that code in a scratch copy with the `target_os = "linux"` conditions in `src/storage*` reversed. Clippy passes there, and so do the unit tests, `tests/project.rs`, `session.rs` and `clipboard.rs`, without the tests that need the lock. It was run again with the change of `607f9b9`, after the script had learned to leave out the hooks and the test of #355, and at `0e18581`, now also with a full disk and a failed sync. At `0d7579e` it also had a disk with no room at all. `tools/verify.sh` also runs Clippy on the real branch for wasm32.

**Not shown:** a real macOS or Windows, a real GPU, network folders and other file systems than ext4, the light theme, Save As through the system's folder picker, and the owner's desktop.
