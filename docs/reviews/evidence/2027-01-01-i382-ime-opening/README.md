# Real input method at a new numeric click (#382)

Everything runs on a private headless Sway through `tools/native-check.py`.

- `ime.py`: a `zwp_input_method_v2` client types 9 in Find, the pointer opens Elevation, and the client types 0.63.
  The editor is held so one update reads all of it. Separate updates are the control. The one update runs again with an extra empty update after each text, as an input method may send. Then the first paint is saved and its level read from the project file.
- `numbers.py`: the ordinary keyboard run prepared by the Second Lead (source `87dff5b8`, [commit c2b5210e](https://github.com/TrainerX493/BDRPG/tree/c2b5210e10af8d1349fc4b71a3a3ed0d6031b34f/pr-467/portable-native-handoff)): wall height typed, Enter, Apply, save; Find, Elevation typed, cancelled, typed again; paint, save, undo, save, redo, save. Every step checks the status bar, the drawn numbers and the exact project file.
  Changed here only in how it reads the screen: the pointer and the text caret move off Elevation's digits first, the caret's color is blanked, and the font's 0 and 7 are no longer read as a letter and a slash. Inputs, order and expected values are unchanged, apart from Home and the pointer move before reading Elevation.
- `answer_packets.py OUT SIZE-SCALE`: answers `numbers.py`'s packets with points measured once per window size. It doesn't look at the pictures; a person or agent looks through them afterwards.
- `mutations.py WORKTREE`: deliberate breaks of the rule; each must fail an `i382_` test.
- `wrong_numbers.py`: types wrong numbers and has `numbers.py` read them.

## Results

Before is master `b315a081`, after is `a506ec0a`. Release builds, sway 1.9 with pixman, llvmpipe, 1280×720 and 1366×768, each at scale 1 and 1.5 ([all 16 runs](results.json)).

| Run | Before | After |
| --- | --- | --- |
| `ime.py`, separate updates | 9 and 0.63 | 9 and 0.63 |
| `ime.py`, one update, with and without the extra empty update | 90.63 and 0.0, paint saved at 0.0 | 9 and 0.63, paint saved at 0.63 |
| `numbers.py` | 4 of 4 pass | 4 of 4 pass |

![Find and Elevation in separate updates, in one update before, and in one update after](one-update.png)

**What the script answered, and what was looked at.** `numbers.py` stops 22 times a run for an operator who reads the picture before the next input. Here a script answered, so those answers show nothing. The agent that ran it looked through all 88 pictures of the after runs afterwards, and compared them with the 88 before pictures pixel by pixel.

- Wall height opens at 1.2 and 3.000 m with Apply off. Typing 1.5 shows 3.750 m with Apply on. Enter leaves the dialog open and nothing changed.
- The Outliner selects Pointer. Floor then selects Pencil and Floor, with Auto Wall, Steps and Finish only off, Freehand and Draw Size 1.
- Find has the focus frame and then shows 1, which stays to the end. Elevation has the focus frame, shows 0.63, goes back to 0.0 with Escape, and shows 0.63 again.
- The target cell is empty before the click. The tile appears there, goes with Undo and comes back with Redo.
- Before and after differ only in the project path in the status bar and in the blinking text caret.

**Reading numbers.** With wrong numbers really on the screen, the reading refused 90.63, 063, 0.36 and .63 in place of 0.63, and 3.000, 3.800 and 37.500 m in place of 3.750 m. Asked for 200 wrong values on the runs' own pictures, such as 063, 3750 and the wrong revision, it refused all 200, and it accepted all 48 right ones.

**Breaks.** 14 deliberate breaks, 14 caught.

**Standard checks at `a506ec0a`, which has master `b315a081` in it.** `tools/verify-desktop.sh` passes: 754 release tests, 12 input probes and the folder picker. `tools/native-check.py` passes last, at its default size and scale: paint, save, pan, zoom, and walking and turning in Preview. An extra run at scale 1.5 passes paint, save, pan and zoom and then stops at "Play showed no picture", also on master: Preview's picture is there, but narrower than the strip that the script looks at.
