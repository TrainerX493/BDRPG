# Save As asks again (issue 163, PR 352)

[PR #352](https://github.com/TrainerX493/BDRPG/pull/352) makes Save As replace only what the user agreed to replace, and puts every save of `project.json` behind the same lock and checks. It is the first step of [#163](https://github.com/TrainerX493/BDRPG/issues/163), which stays open for the law about never replacing unseen work. Claude Code wrote it (`bbf550d` to `7243374`).

| Round | Reviewed commit | Verdict |
|---|---|---|
| [R1](https://github.com/TrainerX493/BDRPG/pull/352#issuecomment-8024961000) | `33d79f5` (code `7243374`) | PASS WITH FOLLOW-UPS: one Medium, four Low, two suggestions |
| [R1b](https://github.com/TrainerX493/BDRPG/pull/352#issuecomment-8032888047) | `7957efa` (code `2a0f502`) | PASS WITH FOLLOW-UPS: three Low, three suggestions. All R1 findings are closed |
| [SL1](https://github.com/TrainerX493/BDRPG/pull/352#issuecomment-8033839295), Codex, source only | `8159d02` (code `b81e30d`) | PASS WITH FOLLOW-UPS: two Low |

**Fixed after R1, and confirmed by R1b:**

- **F1 (Medium), `4dd4dd7`:** a save that found no `project.json` now renames with `RENAME_NOREPLACE`, so a file that another program creates after the last check stays, and Save As asks about it. File systems without that flag get the plain rename as before.
- **F2 (Low), `73ebe06`:** the button that answers a Save As question ignores clicks and keys until the question has been there for half a second. Before, only a double click within egui's 0.3 s was ignored.
- **F3 (Low), `b887685`:** the ADR amendment, ARCHITECTURE, DATA-MODEL and UI say what is Linux only and what the last instant can still lose.
- **F4 (Low), `4dd4dd7` and `73ebe06`:** tests for a `project.json` that is a dead link, and for Save As to the open project's own busy folder.
- **S1, `4dd4dd7`:** a test for the order of the file sync, the rename and the folder sync.
- **S2, `73ebe06`:** in a busy folder, Save As says that another program is saving in that folder.

**F5 (Low)** is about the PR description: two pictures there were links, not images.

**Found after R1, not by it, `d4f3d18`:** the copy that **Keep a copy and save** keeps was written by the folder's path. If another program moved the folder away and back during the save, the damaged file was replaced and its only copy ended up in the other folder. The copy now goes into the folder that the save locked. This came up while modelling the save for the law in #163, and R1b reviewed it as new code.

**Fixed after R1b, all Low or suggestions, so without another reinspection:**

- **N1 (Low), `8245c72`:** the second click of a double click on **Save** could land just outside the question and close it without a word. For the first half second, a click outside is ignored too. **Cancel** and Esc work at once.
- **N2 (Low), `752e7b1`:** the test for `d4f3d18` now goes through `Project::save_as`, so it fails if either half of that fix is undone.
- **N3 (Low), `02b91a9`:** the fallback test now fails if the plain rename still asks for the flag.
- **S-a, `6086540`:** the test hook sees every sync of a save, and a test shows that a copy that can't be synced stops the save.
- **S-b, `246aaf3`:** DATA-MODEL says that **Keep a copy and save** needs a mounted `/proc`.
- **S-c, `b97840a`:** Enter or Space held down doesn't answer a Save As question. The button still looks active during the half second: dimming it so briefly would only flicker.

**Fixed after SL1, both Low, so without another reinspection:**

- **SL1-L1, `ded94ed`:** Esc closes the question even in the same frame as a click outside that is still ignored.
- **SL1-L2, `6f235c7`:** a refused save no longer says that nothing changed. It says that no project was replaced and that the edits are still open. After **Keep a copy and save** it adds that a copy of the old file may be left in the folder.

All checks and captures were rerun at `4bb8285`, which also merges master `493b285` (#353). Nothing is deferred. Known limits, stated in [DATA-MODEL](../DATA-MODEL.md#saving): a program that ignores the lock can still change an existing `project.json` or move the folder between the last check and the rename, and macOS, Windows and file systems without `RENAME_NOREPLACE` don't have the protection of F1.

Method, results and scripts: [evidence](evidence/2026-12-24-i163-save-as-asks-again/README.md). Not covered: a real macOS or Windows, network file systems, a real GPU, the light theme, Save As through the system's folder picker, and the owner's desktop.
