# Save As asks again (issue 163, PR 352)

[PR #352](https://github.com/TrainerX493/BDRPG/pull/352) makes Save As replace only what the user agreed to replace, and puts every save of `project.json` behind the same lock and checks. It is the first step of [#163](https://github.com/TrainerX493/BDRPG/issues/163), which stays open for the law about never replacing unseen work. Claude Code wrote it (`bbf550d` to `7243374`).

| Round | Reviewed commit | Verdict |
|---|---|---|
| [R1](https://github.com/TrainerX493/BDRPG/pull/352#issuecomment-8024961000) | `33d79f5` (code `7243374`) | PASS WITH FOLLOW-UPS: one Medium, four Low, two suggestions |
| R1b | pending | pending |

**Fixed after R1, to be reinspected in R1b:**

- **F1 (Medium), `4dd4dd7`:** a save that found no `project.json` now renames with `RENAME_NOREPLACE`, so a file that another program creates after the last check stays, and Save As asks about it. File systems without that flag get the plain rename as before.
- **F2 (Low), `73ebe06`:** the button that answers a Save As question ignores clicks and keys until the question has been there for half a second. Before, only a double click within egui's 0.3 s was ignored.
- **F3 (Low), `b887685`:** the ADR amendment, ARCHITECTURE, DATA-MODEL and UI say what is Linux only and what the last instant can still lose.
- **F4 (Low), `4dd4dd7` and `73ebe06`:** tests for a `project.json` that is a dead link, and for Save As to the open project's own busy folder.
- **S1, `4dd4dd7`:** a test for the order of the file sync, the rename and the folder sync.
- **S2, `73ebe06`:** in a busy folder, Save As says that another program is saving in that folder.

**F5 (Low)** is about the PR description: two pictures there were links, not images.

**Found after R1, not by it, `d4f3d18`:** the copy that **Keep a copy and save** keeps was written by the folder's path. If another program moved the folder away and back during the save, the damaged file was replaced and its only copy ended up in the other folder. The copy now goes into the folder that the save locked. This came up while modelling the save for the law in #163, and R1b reviews it as new code.

All checks and captures were rerun at `2a0f502`, which also merges master `493b285` (#353). Nothing is deferred. Known limits, stated in [DATA-MODEL](../DATA-MODEL.md#saving): a program that ignores the lock can still change an existing `project.json` or move the folder between the last check and the rename, and macOS, Windows and file systems without `RENAME_NOREPLACE` don't have the protection of F1.

Method, results and scripts: [evidence](evidence/2026-12-24-i163-save-as-asks-again/README.md). Not covered: a real macOS or Windows, network file systems, a real GPU, the light theme, Save As through the system's folder picker, and the owner's desktop.
