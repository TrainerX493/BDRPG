# #282: the warning says which file is in doubt

Before is `master ab3e5d8`. After is `7e0b292`, which holds master `2a615f8` (docs only). One Linux machine, software Vulkan (llvmpipe), private headless Sway with real pointer and key input through [`tools/native-check.py`](../../../../tools/native-check.py), 1366×768 at scale 1, dark theme, on `fixtures/project-v2.json`.

`run.sh` opens the project, chooses **File → Save As** for a folder whose `project.json` holds `not a project`, and presses **Keep a copy and save**. `failsync.c`, preloaded into the editor alone, makes the last sync of that folder fail with EIO, after the kept copy has been synced and the project written. The second pair runs without it. `OUT` was `/tmp/k`: the pictures show the path, so another folder gives other hashes than `sha256.txt`.

| Run | Before | After |
|---|---|---|
| Sync unconfirmed, pop-up and status bar | "Saved …. The old file is kept as project.unreadable-1.json, but the system could not confirm the file reached the disk: …" | "Saved …. The old file is kept as project.unreadable-1.json, but the system could not confirm the **new** file reached the disk: …" |
| Sync confirmed, status bar only | "Saved …. The old file is kept as project.unreadable-1.json" | The same: the pictures are identical |

In every run the kept copy holds the damaged file's exact bytes and the project is saved.

The standard check of `native-check.py` (paint, save, pan, zoom) passes on the after build at 1280×720 and at 1366×768 with display scale 1.5. `mutate.py` breaks the message in eight ways, one at a time; a named test fails each time (`mutations.txt`).

**Not shown:** a disk that really fails, a real GPU, macOS, Windows and the owner's desktop.
