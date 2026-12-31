# "Saved" is always true (issue 163, PR 430)

[PR #430](https://github.com/TrainerX493/BDRPG/pull/430) adds two Bend laws, [SM1](../../verification/saved-mark-163/laws/SM1.md), about the editor's unsaved mark: without it, the project's file has everything in the project, and it goes away again when everything is as it was saved, unless a map was renamed since. With them come their proof and a test that compares the real editor's `Session` with their model. It changes nothing in the editor. [#163](https://github.com/TrainerX493/BDRPG/issues/163) stays open. Claude Code wrote it.

**The owner signed both laws on 2026-12-31** ([comment](https://github.com/TrainerX493/BDRPG/pull/430#issuecomment-8239403473)), with the hashes of `statements.bend`, `subject.bend` and Bend 2.0.41's `base.bend`. None of them has changed since `3df206f9`, the commit that R1 reviewed.

| Round | Reviewed commit | Verdict |
|---|---|---|
| [R1](https://github.com/TrainerX493/BDRPG/pull/430#issuecomment-8238550747) | `3df206f9` | PASS WITH FOLLOW-UPS: four Low, three suggestions |
| [SL1](https://github.com/TrainerX493/BDRPG/pull/430#issuecomment-8239564941), by Codex | `3bef7495`, source only | PASS WITH FOLLOW-UPS: two Low |

**Fixed after R1:**

- **L1, `ef3d2b06`:** SM1's page said that the shortcuts are in no file. The editor keeps them in a file of its own. The page now says that they aren't in the project's file.
- **L2, `ef3d2b06`:** the page left out one wrong editor that both laws allow: its Save As empties the file in the old folder. The page now names it, and UW1, which rules it out.
- **L3, `c7cbbec9`:** after a save that another program stopped, the test put the old file back without looking. So a save that replaced that program's file and then said that it stopped was only noticed because later saves went differently. Now the test looks first. This fault is the 47th in [faults.py](evidence/2026-12-30-i163-saved-mark-law/faults.py).
- **L4, `090a92e9`:** the test's check for new functions that can change a `Session` missed those in a new folder, in `impl crate::Session` and with `pub const fn`. Now any `impl` of `Session` outside `lib.rs` fails it, and so does any kind of `pub` function with `&mut self` there that the histories don't use. The [package's README](../../verification/saved-mark-163/README.md#the-model-and-the-real-code) says exactly what it looks for, and what it still doesn't see.
- **S1, `ef3d2b06`:** the page names two differences between the model and the editor that can't be seen.
- **S2, `a6a2699f`:** the [evidence](evidence/2026-12-30-i163-saved-mark-law/README.md) says that the test wouldn't notice a mark that ignores portals, anchors, Custom Surfaces and the old smooth flags. It matters once there is a tool for portals or surfaces.
- **S3, `c7cbbec9`:** when only a fact told to the model differs, the test's message says that either `histories.txt` is out of date or the editor broke.

**Fixed after SL1:**

- **L1:** the comparison didn't look at whether the model gave as many answers as there are states, so a last answer that was missing or one too many went unnoticed. Now it fails. All 80 pinned rows had the right number.
- **L2:** `faults.py` only failed when a fault was missed with the pinned answers. Now it also fails when the model, asked anew about the broken editor, finds nothing. All 47 faults still pass both.

Both rounds found only Low, so the fixes had no reinspection. Nothing is deferred.

[#420](https://github.com/TrainerX493/BDRPG/pull/420) was merged first. The page says that closing the window, New and Open enter a map name that is still being typed, and that is true since then.

Methods and results: [the package](../../verification/saved-mark-163/README.md#checks) and [faults in the editor](evidence/2026-12-30-i163-saved-mark-law/README.md). Not covered: the Rust code by the proof itself, the dialogs and the bar, power loss, and other systems than Linux.
