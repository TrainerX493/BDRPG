# #118: hold Forward to keep walking, real-input check

Before is `master f559bf6`, after is `i118-hold-forward 7159a51` (clean trees). Both are release builds (`cargo build --release --locked --offline`), hashed in `binaries.sha256`. Commits after `7159a51` change tests and docs only.

**Display:** private headless Sway (`sway.conf`, 1366×768 at scale 1, pixman renderer, no Xwayland), Mesa software Vulkan (lavapipe), editor at `--scale 1`, dark theme, 1× walking speed, default shortcuts. The project is Lantern Abbey from `examples/demo_project.rs`; no random seed. `seat.py` is the #131 virtual seat with arrow keys and separate key-down and key-up added, so a key stays physically down and the editor's own key repeat runs. `host.txt` lists the host.

**Runs:** `python3 drive.py CASE before|after`, with `abbey/`, `editor-before` and `editor-after` beside it. `actions.jsonl` has each key event, each capture's hash and the time of each sampled frame (about every 16 ms).

- `manual`: Play, then Up pressed and released eight times. These frames are the reference for `read.py`. `at0`, `at1`, `at4`, `at7` and `at8` are byte-identical before and after.
- `hold`: Play, hold Up for 6 s, release.
- `early`: hold Up for 0.7 s, release, wait, tap once.
- `pace`: hold Up; add Shift at 0.8 s, let go at 1.3 s, add it again at 4.3 s against the wall.
- `turn`: hold Up, tap Right, leave Up down for 1.5 s more.

For every run but `turn`, `read.py` names the Tile Space in every sampled frame by comparing the status line with the `manual` frames, which all face North, and counts a nudge each time the picture at #127 leaves its resting frame. Its output is `timeline.jsonl` (milliseconds after the first key down). The `turn` row comes from the `turned-up-still-down` capture, whose hash is in that run's `actions.jsonl`.

| Run | Before | After |
|---|---|---|
| Hold Up from #288 | #265, then nothing for the rest of the 6 s | #265, 242, 219, 196, 173, 150, 127 (283 to 331 ms apart), then 13 nudges 264 to 332 ms apart until release |
| Release at 0.7 s | not run | stops at #219, the step under way; one tap then takes one step to #196 |
| Add Shift at 0.8 s, during the step to #219 | not run | that step takes its full 333 ms, then #196 and #173 take 165 and 166 ms. Letting go of Shift during the step to #150 leaves it at 182 ms, and the next one, to #127, is back to walking time |
| Add Shift against the wall | not run | the nudge under way finishes, then 151 to 199 ms apart |
| Turn right with Up still down | not run | #242 facing East, still there 1.5 s later |

A step takes 240 ms (walk) or 120 ms (run) plus the update that draws the arrival and the one that starts the next; software rendering makes those updates slower here than on a GPU. Run already worked this way before this change.

**Mutations** (`mutate.py WORKTREE`, output in `mutations.txt`): each of fourteen changes to the new behaviour fails at least one named test.

**Not shown:** 0.5× and 1.5× speed in the running editor (tests cover the timing), scale 1.5, the light theme, macOS, a real GPU or keyboard, and the owner's desktop.
