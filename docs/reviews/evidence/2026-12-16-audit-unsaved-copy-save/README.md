# Save on the unsaved-changes prompt for a bound graded copy (S2-D1, PR #116)

These captures close review finding R3-M1. They show the real native editor before and after S2-D1, driven through remote control on Xvfb as [remote-control.md](../../../agents/remote-control.md) and the Capturing section of [z-stack.md](../../../agents/z-stack.md) describe.

The change: before, Save on the "Save changes?" prompt for a graded copy that the editor itself created with **Create copy** opened the "Save a new copy" form. After, it saves in place and then runs the pending Quit. If the copy changed outside the editor, nothing is written and the status bar says "This copy changed outside BDRPG. Not saved. Use Save As to keep your edits in a new folder."

Remote input goes through Bevy's input messages, not the operating system. These captures show what the editor draws and writes for that input. The kittest tests in `desktop/src/dialogs/copy.rs` remain the interaction check.

## Builds

| Side | Commit | Tree | Binary sha256 |
| --- | --- | --- | --- |
| Before | `625431f6d3c2cf9fe12d75c84bcf3dd4839348b6` (master) | clean detached worktree | `39e589a0e37806115b7cb095f26aa50e02eb965e86925d7de229a9a47e0fe9ee` |
| After | `806129b8ee583b2dccbbc88146054ce15d18c33b` (`audit/state-machines`) | clean detached worktree | `5fa04d13df0d2df67923c9c035875bcea752fe0459b52a16b887e9272a29b2c5` |

Each side was built on its own, in turn, with `cd desktop && CARGO_BUILD_JOBS=2 CARGO_TARGET_DIR=~/.cache/bdrpg/review-desktop-target cargo build --locked --features remote` (debug profile, rustc 1.100.1), and the binary was copied out before the next build. `git status --short` was empty in both worktrees before and after the builds.

The after binary's embedded commit label is stale: it reports `625431f` (dirty false), because both sides were built from separate worktrees into one shared target folder and Cargo reused the before side's build-script output. Review round 4 found this and recorded it as S2-P11 in the audit, with a probe in [2026-12-16-build-rs-stale-label](../2026-12-16-build-rs-stale-label/README.md). The after binary does hold the `806129b` code: it contains the "Use Save As to keep your edits in a new folder" message and `perform_after_unsynced`, which exist only on the branch, its source paths are all in the after worktree, and it behaves as the after side should. The round 4 reviewer reran steps 1 to 3 with that exact binary and got the same copy hashes and a pixel-identical prompt. The before binary was deleted after the run, so its hash above can no longer be checked.

## Setup shared by every capture

- Display: `xvfb-run -a -s "-screen 0 1366x768x24"` (xvfb 2:21.1.12-1ubuntu1.9), no window manager. Each editor ran with `BDRPG_REMOTE=1`, its own port (`BRP_EXTRAS_PORT=15801` before, `15802` after) and `--size 1366x768 --scale 1`. The log reports window scale factor 1, so screenshot pixels equal the logical positions in the requests. The window was marked focused over the protocol.
- Renderer from the logs: llvmpipe (LLVM 20.1.2, 256 bits), device type Cpu, driver llvmpipe, Mesa 25.2.8-0ubuntu0.24.04.5, Vulkan backend.
- Theme: dark. The editor was started without `--theme`, which it accepts only with `--capture` or `--tour`.
- View: the opening camera, never panned or zoomed. Overlays and View menu settings were left at their defaults. The Diagnostics panel shows the fixture's one "Missing start" diagnostic.
- Map: map 1, "Map 1". Elevation field set to 0.05 by typing into it. The JSON stores this as `"level_tenths": 5` (the editor shows ticks divided by 100). The status bar shows Band 0.1.
- Fixture: `fixture-project.json`, a hand-written synthetic project with one empty map (`cardinal_version` 1, no floors). It was copied to `project.json` in a fresh folder under `~/.cache/bdrpg/capture-116/work/{before,after}/source`, and the editor was started on that folder. Copies went to `.../work/{before,after}/graded`. All folders were deleted afterwards.
- Every remote request after start-up is listed, with a timestamp, in `requests-before.txt`, `requests-after.txt` and `requests-after-changed-outside.txt`. `brp.sh` holds the helper that sent and logged them (the `brp` function from remote-control.md plus small wrappers). Clicks are a `move_mouse` followed 0.3 s later by `click_mouse`. Text was entered with `brp_extras/type_text`, which queues about one character per frame, so the driver waited 8 s before clicking **Create copy**. The `rpc.discover` polls that wait for the editor to start are not logged. Screenshots in the request logs that go to `work/*.png` were working checks of the typed text and are not kept. The before run used an earlier `start_editor` that did not record the exit status; the after runs used the version in `brp.sh`.
- PNGs are full-window 1366x768 screenshots from `brp_extras/screenshot`, re-encoded losslessly with Pillow (`optimize=True`, pixel data checked identical) to cut their size by about 80%.

## Flow and results

Steps 1 to 3 are the same on both builds.

1. Set the Elevation field to 0.05, click one cell to paint a floor, press Ctrl+S. The "Save a new copy" form opens. Type the copy folder path and click **Create copy**. Screenshot: the status bar says "Created copy in ...". Both builds wrote byte-identical copies (`626d6062...`, one floor at level_tenths 5, with the `created_copy` marker). The after copy is kept as `after-copy-after-create.json`; the before copy's hash was observed during the run but the file was not kept.
2. Click the next cell to paint a second floor, press Ctrl+Q. Screenshot: the "Save changes?" prompt ("graded has unsaved changes. Save them before quitting?"). The two prompt screenshots are byte-identical across builds.
3. Click **Save** on the prompt.
   - Before: the "Save a new copy" form opens again, with an empty path and **Create copy** disabled. The copy on disk was unchanged (`626d6062...`), observed during the run; the before copy was not kept. The form was then cancelled and the editor shut down over the protocol.
   - After: the editor quits. A screenshot request sent 24 ms after the click got an empty reply (curl exit 52) because the editor was already exiting. `xvfb-run` exited with status 0 at 22:21:38.513 UTC, 0.27 s after the click, and no editor or Xvfb process was left (`after-step3-exit.txt`, `editor-exit-status.txt`). The log shows no error. The copy on disk changed from `626d6062...` to `bf6755ed...` and now holds the second floor: `copy-floors.txt` lists floors 1 and 2 at (0,-1) and (1,-1), level_tenths 5, and the only differences in `project.json` are the new floor row and `"nodes": 2`.
4. After build only, the changed-outside case. Start the editor again on the bound copy (`.../work/after/graded`); it reopens it bound, and the camera opens centred on the two floors. Paint a third floor. Then rename the map in the copy's `project.json` from outside with `rename_outside.py` (rewrites the file in place as valid JSON with the map named "Changed on disk"). Press Ctrl+Q and click **Save**. The prompt closes, the editor stays open with "Unsaved" and three tile spaces, and the status bar says "This copy changed outside BDRPG. Not saved. Use Save As to keep your edits in a new folder." The file on disk is `6ed0a619...` after the outside change and still `6ed0a619...` after the Save click, so the editor wrote nothing (`after-changed-outside-sha256.txt`). The editor was then shut down over the protocol, which discards the third floor.

A first full run of the after build behaved the same and produced the same copy hashes. It was redone only to record the exit status, so its files are not kept.

## Files

| File | sha256 |
| --- | --- |
| `before-1-created-copy.png` | `15e036dfd51b219141ac4f0087a86f53cef207e53b876032566c6f281211865f` |
| `before-2-save-changes-prompt.png` | `80f867dc881b346a53a31188350b3ea8e50b6f12b0d518d8047795387e4d3b31` |
| `before-3-after-save-click.png` | `b41e86ea6528a707431f580c30eac766f299eea22b223babe00afb572731c591` |
| `after-1-created-copy.png` | `a15cfc4952562112c7b8f9c9a078853f6d75a67b3207a0245b6ffd18cd712ab0` |
| `after-2-save-changes-prompt.png` | `80f867dc881b346a53a31188350b3ea8e50b6f12b0d518d8047795387e4d3b31` |
| `after-4a-reopened-bound-copy.png` | `31c7f4db3d874b66cd6167a8debd0199b9559c8bd9e72def7bbd93446e8a1107` |
| `after-4b-third-floor-unsaved.png` | `adfe65cf0e32b6679d991e35ace3244950775b7d8028b7e3b307e5032e979302` |
| `after-4c-save-changes-prompt.png` | `f31348c7ea553689490a8491ffb0f9770a30e23a8489b8a90bff7c9b8cdce832` |
| `after-4d-changed-outside-not-saved.png` | `4bc7189e181f8e96f858750c71a1669b4d877106859504587fd5e18d7ce4401e` |

There is no after-3 PNG: the editor had quit. Other files: `editor-before.log`, `editor-after.log` and `editor-after-outside.log` (editor output with colour codes removed), the three request logs, `brp.sh`, `rename_outside.py`, `read_floors.py`, `fixture-project.json`, the after-build copy at each stage (`after-copy-after-create.json`, `after-copy-after-save-and-quit.json`, `after-copy-changed-outside.json`), `copy-floors.txt`, `after-step3-exit.txt`, `after-changed-outside-sha256.txt` and `editor-exit-status.txt`. `SHA256SUMS` covers every file here except itself and this README.

Not captured: the Ctrl+S path on a copy changed outside the editor. Its message gained the same "Use Save As" sentence (before: "This copy changed outside BDRPG. Not saved."), but only the after side through the prompt is captured here (`after-4d`). The desktop test `unsaved_prompt_keeps_edits_when_the_bound_copy_changed_outside` checks the new text.

The canvas floors are not drawn while a modal prompt is open (steps 2 and 4c, both builds). This is the same on both sides and unrelated to S2-D1.
