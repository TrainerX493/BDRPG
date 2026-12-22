# #131: brushes on Ctrl, real-input check

Before is `master dd21d49`, after is `i131-ctrl-brush-shortcuts fb64060` (clean trees). Both are release builds (`cargo build --release --locked --offline`), hashed in `binaries.sha256`.

**Display:** private headless Sway (`sway.conf`, 1366×768 at scale 1, pixman renderer, no Xwayland), editor at `--scale 1`, dark theme, map 7 of the #160 seed (`../2026-12-18-i160-publication-order/seed.json`, hash in `binaries.sha256`). `seat.py` is the #160 virtual seat with Shift and letter keys added; input is real compositor key and pointer events, not remote control. `host.txt` lists the host.

**Runs** (`python3 drive.py keys|old-file before|after`, with `seed.json` copied beside it):

- `keys`: plain W, Ctrl+W, Ctrl+Shift+D, Ctrl+D; click the Elevation field (`points.json`), Ctrl+B there, Esc, Ctrl+B again; open **Edit → Shortcuts**.
- `old-file`: start with `old-shortcuts.conf`, a full file in the pre-#131 format with the Quick Tool Palette moved to Ctrl+F; then Ctrl+W, plain F, Ctrl+F, and hover Wall in the palette.

Each run's `actions.jsonl` records every key, click and capture with the PNG hash; `screenshots.sha256` hashes the frames. The frames are on the `z-stack-evidence` branch under `pr-<n>/`.

| Step | Before | After |
|---|---|---|
| Plain W | Wall | Floor stays (no brush on plain letters) |
| Ctrl+W | Wall stays | Wall |
| Ctrl+Shift+D | Wall stays | Door |
| Ctrl+D (Clear Select area) | Wall stays | Door stays |
| Ctrl+B in the focused Elevation field | n/a (no binding) | Door stays; after Esc, Ctrl+B picks Fill |
| Shortcuts dialog | brushes F E W D O C B M | Ctrl+F, Ctrl+E, Ctrl+W, Ctrl+Shift+D, Ctrl+Shift+O, Ctrl+Shift+C, Ctrl+B, Ctrl+M; Open, Copy, Clear Select area unchanged |
| Old file | loads as saved | brushes move to Ctrl; Floor keeps F because the palette holds Ctrl+F; status line: "Brush shortcuts now use Ctrl; Floor kept F: Quick Tool Palette uses Ctrl+F (Edit > Shortcuts)"; plain F and Ctrl+F (palette) both work; the palette tooltip reads "Wall Ctrl+W"; the file on disk is unchanged (`cmp` with `old-shortcuts.conf`) |

**After R1** (`b87556f`, `python3 drive.py save-cycle after`, in `runs/after-save-cycle/`): start with the old file (palette on P). The notice shows and **Save shortcuts** is enabled with no edit; save; restart: no notice, and `shortcuts.format` now sits beside the file. Give Floor F and save, then G and save again in the same session: both saves work (`after-second-save.conf` differs from `after-first-save.conf` only in `Floor=G`). Restart: Floor keeps G and no notice shows. G isn't Floor's own letter, so this restart doesn't test the marker; the R1b reviewer's `own-letter` run (`drive-r1b.py`, `runs/after-own-letter/`) does: Floor saved on F keeps F after a restart with no notice, Ctrl+W picks Wall and plain F picks Floor again. `binaries.sha256` names the `b87556f` binary `editor-after-r1`. The `keys` and `old-file` runs above are from `fb64060`; R1 changed nothing they show except the notice behaviour this run covers.

**Mutations** (`mutate.py`, output in `mutations.txt`): each new or extended test fails under a change to the behaviour it protects: brushes back on plain letters (M1), no migration (M2), the clash not reported (M3), an unnamed brush not stepping aside (M4), a focused text field passing keys to shortcuts (M5), the format marker ignored (M6), Save not offered after a load change (M7) a brush stepping aside to a non-Ctrl key (M8), the dialog ignoring the load change (M9), a failed marker write dropping the saved keys (M10) and a save leaving the load notice on the status line (M11). M9 to M11 also run the `dialogs::` tests.

**Not shown:** macOS (Cmd), scale 1.5, the light theme, and the owner's desktop.
