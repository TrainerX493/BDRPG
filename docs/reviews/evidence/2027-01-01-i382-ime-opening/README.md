# Real input method at a new numeric click (#382)

Everything runs on a private headless Sway through `tools/native-check.py`.

- `ime.py`: a `zwp_input_method_v2` client types 9 in Find, the pointer opens Elevation, and the client types 0.63.
  The editor is held so one update reads all of it. Separate updates are the control. The one update runs again with an extra empty update after each text, as an input method may send. Then the first paint is saved and its level read from the project file.
- `numbers.py`: the ordinary keyboard run prepared by the Second Lead (source `87dff5b8`, [commit c2b5210e](https://github.com/TrainerX493/BDRPG/tree/c2b5210e10af8d1349fc4b71a3a3ed0d6031b34f/pr-467/portable-native-handoff)): wall height typed, Enter, Apply, save; Find, Elevation typed, cancelled, typed again; paint, save, undo, save, redo, save. Every step checks the status bar, the drawn numbers and the exact project file.
  Changed here only in how it reads the screen: the pointer and the text caret move off Elevation's digits first, the caret's color is blanked, and the font's 0 and 7 are no longer read as a letter and a slash. Inputs, order and expected values are unchanged, apart from Home and the pointer move before reading Elevation.
- `answer_packets.py OUT SIZE-SCALE`: answers `numbers.py`'s packets with points measured once per window size. It doesn't look at the pictures; a person or agent looks through them afterwards.
- `mutations.py WORKTREE`: deliberate breaks of the rule; each must fail an `i382_` test.
