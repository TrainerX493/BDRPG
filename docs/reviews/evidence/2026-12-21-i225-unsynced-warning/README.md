# #225 native check: unconfirmed disk sync after Save and Create copy

Real-input runs of the release editor on private headless Sway, before (`c431f41`, master) and after (`4fe877e`, this PR's first commit), clean trees. A real directory sync can't be made to fail on demand, so `failsync.c`, loaded with `LD_PRELOAD` into the editor process only, makes `fsync` and `fdatasync` return EIO for the directories listed in `FAILSYNC_DIRS`: the run folder (Create copy's parent), `project` and `copy`. Every other sync, including the staged copy folder's and each file's, runs normally, so the save itself completes and only its final directory sync is unconfirmed.

## Conditions

- Host: Ubuntu 24.04 cloud machine, no GPU. Sway 1.9 headless with the pixman renderer (`WLR_RENDERER=pixman`), one 1280×720 output at scale 1 (`sway.conf`). The editor ran on Mesa's software Vulkan driver, `--scale 1`, dark theme, map 7.
- Input: `seat.py`, the virtual pointer and keyboard from [the i160 harness](../2026-12-18-i160-publication-order/seat.py), with letter keys added for typing a folder name.
- Fixtures: `seed-legacy.json` (one whole-level floor) and `seed-v3.json` (the same map as unmarked v3 at 0.06, so Save asks for a new copy). Both are synthetic.
- Binaries and the shim: `binaries.sha256`. Captures: `screenshots.sha256` (the PNGs are on the `z-stack-evidence` branch, linked from the PR).

## Steps

`python3 scenes.py SIDE SCENE [X,Y ...]` opens the seed, clicks one empty cell to paint a floor (an unsaved edit), then:

- `save-quit`, `save-stay`, `copy-quit`, `copy-stay`: Ctrl+Q, **Save** in the unsaved-changes prompt; the `copy-*` scenes then type `copy` and press **Create copy**.
- `save-only`: Ctrl+S.

Then it clicks each `X,Y` given (the warning's buttons, located from the first captures) and records whether the editor is still running. `results.jsonl` holds one line per run.

| Run | After the save | After the click | On disk |
|---|---|---|---|
| before `save-quit` | Editor quit at once; the warning went only to stderr | | Project saved (2 floors) |
| before `copy-quit` | **Copy created** with OK only | OK: still running, the Quit dropped | Copy created (2 floors) |
| before `save-only` | No dialog; status bar only | | Project saved |
| after `save-quit` | **Project saved** with Quit and Stay in the editor | Quit: editor exits | Project saved |
| after `save-stay` | Same dialog | Stay in the editor: still running | Project saved |
| after `copy-quit` | **Copy created** with Quit and Stay in the editor | Quit: editor exits | Copy created |
| after `copy-stay` | Same dialog | Stay in the editor: still running | Copy created |
| after `save-only` | **Project saved** with OK only | OK: still running | Project saved |

The status bar keeps the warning on both sides. Save inside a bound copy, and the New and Open pending actions, are covered by the in-memory tests in `desktop/src/dialogs/unsynced_tests.rs`, not by these native runs.
