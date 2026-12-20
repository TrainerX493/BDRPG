# #125 / PR #156: elevation precision and floor-scale wall height

Native real-input checks in a private headless Sway (1280×720, scale 1, dark theme), driven by `harness/drive.py` with the #160 `seat.py` (extended with more keys). Fixture: `walk create` (Cardinal and Archive). Renderer: Sway with `WLR_RENDERER=pixman`, editor on a software-only adapter (Bevy warned that the driver supports software rendering only). Binaries in `binaries.sha256`: `before-57676ee` is master 57676ee, `after-7d685d5` the first wall-height commit, `after-final` 5944791. Action logs are in `runs/`; screenshots are on the `z-stack-evidence` branch at `07b0db3` (`branch-p4-i125-elevation-precision/`) or were inspected locally.

| Run | Binary | What happened | Result |
|---|---|---|---|
| run1 | after-7d685d5 | Type 0.45 with Exact height off; turn it on; type 0.45 and paint twice; Ctrl+S; Create copy `graded` | Tenths hint and no edit; retry hint; two floors at 0.45 with the checkbox locked on; the copy form; saved. `project.json`: floors `level_tenths` [0,0,0,0,45,45]. |
| run2 | after-7d685d5 | Reopen `graded`; type 0.4 and paint beside the 0.45 floors; wall dialog: 1.35 refused in tenths, Exact height, = 3.375 m, Apply; Ctrl+S | Brush opens at 0.0 with Exact height off. Saved `project.json`: floors [0,0,0,0,40,45,45], `wall_height_mm` 3375; Archive unchanged. |
| run3 | after-7d685d5 | Reopen the run2 copy; open the wall dialog | Inspector "Wall height: 1.35 (3.375 m)"; dialog text 1.35 with Exact height checked and disabled. |
| run6 | after-final | Floor 0.45 refused; wall 1.35 refused, then accepted with the dialog's "Exact height (same switch as Brushes)", applied; floor 0.45 painted with the shared switch on | Matches; Brushes shows the shared switch on behind the dialog. |
| R1 L1 | after-7d685d5 | Reviewer dragged the left column to its 150 px minimum | `r1-l1-b-narrow.png`: Exact height drew over the Brushes title. Fixed in 5944791 (own row) with `exact_height_keeps_clear_of_the_brushes_title_in_the_narrowest_column`. |

Desktop tests at 5944791: 340 passed; Clippy `-D warnings` and `cargo fmt --check` clean.
