# T17 · Read the floors above and below

[PR #77](https://github.com/TrainerX493/BDRPG/pull/77) tests the ordinary 2D Map View. The separate elevation tab, distances between overlapping surfaces and 3D wall treatments are not part of this change.

| Clean release | Executable SHA-256 |
|---|---|
| Detached base `670c19118cf64c06dee70cc5e51c612862f3fd38` | `d212c4c67b327cb819f1004e822f85b8667c9056df8a0f4a51070f147fb2c2ab` |
| Candidate `b1afd6c0ff79a4ec942a025694c68afef7eb2f1f` | `bbcc1cfcd02f59b8f4e2fa560b68818c39ddf6f4836dfb19b0a7e41e48800043` |

## Replay

Build both revisions with `cargo build --release --locked --offline --manifest-path desktop/Cargo.toml`. Run [fixtures.py](fixtures.py) once in a new directory. The sample is Terrace Court, 125 tiles on five levels and six authored boundaries. Its manifest SHA-256 is `50f3aeb721a06b522d5df3f84f1bed1482f135dde9a6dac6afc87b77b8f9346b`.

From that directory on a working display, run each editor with `terraces --size 1366x768 --map 1 --elevation 0 --scale 1 --view 0.5,0.5,44`. At 1.5× change zoom to 24. Use the dark theme, grid and generated walls.

1. Read the five separate tiles on the bottom row at Z = 6. Before, only the center shows. Now one floor below appears faint red and one above blue. Switch on **View → Color by elevation** for all five. At (0, 0) the lower floor wins the tie. At (−2, 0) the active floor covers the lower one.
2. Append `--capture NAME.png` with a new name each time. At both scales the default PNG and JSON matched explicit `--color-elevations off` byte for byte. Two captures with `--color-elevations on` also matched. The regular window's map crop after clicking the checkbox matched the command at 1.5×. At 1280×720, light theme, 1.5×, levels −1 and +1, omit `--view`: neither the neighboring floors nor the color toggle moved the opening camera. [Capture records](https://github.com/TrainerX493/BDRPG/blob/1e5599d489dae80114a225513d2b00c38793d7f4/branch-p2-i28-floor-elevations/captures.json).
3. In a fresh copy with colors on at 1.5×, erase at (−3, 6), then save. Tile Space #114 at −1 survives. Erase at (−2, 0), then save. Only #60 at 0 was removed. #120 beneath it and all six boundaries survived. Undo, save and reopen restored every project record and the map crop.
4. On separate copies shift every tile's level by −5 or +5. Set the matching active elevation and use `--grid off --color-elevations on`. Hold a rectangle across (−4, −1) to (2, −1). Measured contrast on the painted row was 3.27:1 for Floor at −5 and 5.01:1 for Erase at +5. Erase left empty cells alone.

## Timing

Build `cargo build --release --locked --offline --example dense_project`. In a new scratch directory run the resulting `dense_project` example with `density 128`. Run each release with `density --size 1366x768 --view 64,64,4 --bench pan` and repeat with `--bench paint`. Default overlays, one application at a time, 6 GiB cap, no swap. The order for each mode was base, candidate, candidate, base. [Raw percentiles and sample counts](samples.json).

p95 in ms | Before | After
---|---|---
Pan | 2.22, 1.83 | 2.75, 1.91
Dragging | 1.90, 2.14 | 1.88, 2.19
All paint frames | 41.77, 41.01 | 41.52, 41.07
Commit to view | 48.32, 48.58 | 48.17, 64.66

One commit run was slower. Both stayed below 100 ms. Active pan and drag met 16.7 ms, but frames that include committing the stroke still stall. This is a flat 128² map, not a stress test of densely stacked levels.
