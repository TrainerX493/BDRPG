# A map name still being typed when the window closes (#163)

Before is master `5a7c05a8`, after is `9121d72e`. Both are clean release builds (binary hashes in each `result.json`), driven on private headless Sway, 1280×720, scale 1, llvmpipe (Mesa 25.2.8), dark theme, on the demo project (`cargo run --release --example demo_project`).

[steps.py](steps.py) renames the map, types "garden" without Enter and has Sway close the window.

| | Before | After |
|---|---|---|
| Name typed | [the bar says Saved](before/typed.png) | the same picture, byte for byte |
| Window closed | the editor quits, exit 0 | [it asks](after/asked.png) |
| Cancel | | [the name is entered and marked Unsaved](after/cancelled.png) |
| Closed again, Save | | the editor quits, exit 0 |
| Name in the file | Lantern Abbey: the typed name is lost | garden |

The traces are [before](before/actions.jsonl) and [after](after/actions.jsonl).

```sh
tools/native-check.py EDITOR PROJECT OUT --steps docs/reviews/evidence/2026-12-30-i163-typed-name-on-close/steps.py
```

`tools/native-check.py` without `--steps` passes on the after build ([result](standard/result.json)).

`passed` in a `result.json` means that the script ran to its end. `steps.py` and `one-frame.py` only record what the editor did, so read their traces and pictures. `just-before.py` also checks it.

[mutate.py](mutate.py) breaks one thing at a time. The five new tests in `desktop/src/workspace/tests/guards.rs` pass on the change, and at least one fails under each of the 12 mutations ([output](mutations.txt)).

## Keys right before the close

The editor looks at a close before the name field reads the keys of the same frame. So the first version of this change (`3391670d`) could still lose a pasted name or a last letter. Now a close waits one frame while a name is being typed.

- [one-frame.py](one-frame.py) stops the process, sends a whole name and a close, and lets it go on. `3391670d` quit without a question. Now it asks, with the whole name: the picture is [the same](after/asked.png), byte for byte ([trace](one-frame/actions.jsonl)).
- [just-before.py](just-before.py) closes the window 0 to 20 ms after the last letter, after a burst of five letters, and after a paste. It fails unless all 81 tries keep the whole name. They did, on `470bc17a`, which is this change with master `b07e1284` ([tries](just-before/tries.jsonl)). On `3391670d` it fails: the first try lost the last letter, and at the second the editor quit without a question ([tries](just-before/tries-without-the-wait.jsonl)).

## What can still be lost

- Text that an input method hasn't handed to the editor yet when the close arrives. This was not tried with a real one.
- Keys that arrive after the close. The question is already on its way.
