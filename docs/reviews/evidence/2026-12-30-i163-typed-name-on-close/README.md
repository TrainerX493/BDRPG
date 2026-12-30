# A map name still being typed when the window closes (#163)

Before is master `5a7c05a8`, after is `3391670d`. Both are clean release builds (binary hashes in each `result.json`), driven on private headless Sway, 1280×720, scale 1, llvmpipe (Mesa 25.2.8), dark theme, on the demo project (`cargo run --release --example demo_project`).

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

[mutate.py](mutate.py) breaks one thing at a time. The three new tests in `desktop/src/workspace/tests/guards.rs` pass on the change, and at least one fails under each of the 8 mutations ([output](mutations.txt)).

## Still open

The editor looks at a close before it reads the keys of the same frame. [one-frame.py](one-frame.py) stops the process, sends a whole name and a close, and lets it go on: the editor quits without a question ([trace](one-frame/actions.jsonl)). If only the last letters share the frame with the close, it asks, but those letters are missing. That takes a frame slow enough to hold both, so it is left as it is here.
