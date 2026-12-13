# Keep save status in view

The [paired captures](https://github.com/TrainerX493/BDRPG/blob/898f6190681e0e4fc7a37bf32f13a86925efced5/branch-fix-status-readability/captures.json) give the release and input hashes, driver, window sizes, cameras, overlays and exact difference bounds for 12 native frames. All inputs were disposable.

## Replay

Build clean base `09fa80a8270b092600e9d6bb76c640b26625c430` and candidate `6a1bf58f4008f26904a373f4502451a2f6b1e394` separately using `cargo build --release --locked --offline --manifest-path desktop/Cargo.toml`. Follow the [Lantern Abbey fixture instructions](../2026-12-13-inspector-names/#native-check) in a new directory, changing the destination and map name as below. Use the same JSON formatting for each copy.

| Folder | Map name (Python expression) |
|---|---|
| `wide-name` | `"Lantern Abbey: " + "the stairs to the north tower, " * 7 + "west landing"` |
| `single-word` | `"Upper" + "Gallery" * 15` |
| `short-name` | `"Lantern Abbey"` |
| `lantern-abbey` | As in the linked instructions |

Run each editor with `FOLDER --map 1 --elevation E --size WIDTHxHEIGHT --scale SCALE --theme THEME --capture NAME.png`. Choose a new PNG name each time. Start with the default camera and overlays. The two releases used identical map, camera and overlay settings in each pair.

| Folder | E | Window | Scale | Theme | Result |
|---|---:|---|---:|---|---|
| wide-name | 13 | 800×450 | 1 | dark | Full read-only warning and Saved visible |
| wide-name | −32768 | 1366×768 | 1.5 | dark | Full read-only warning and Saved visible |
| single-word | 0 | 1280×720 | 1.5 | light | Full playability message, not just its first letter |
| short-name | 0 | 1366×768 | 1 | dark | Identical PNG |
| short-name | 0 | 1280×720 | 1.5 | light | Identical PNG |
| lantern-abbey | 0 | 1366×768 | 1 | dark | Identical PNG |

For `wide-name` at 1.5×, omit `--capture` and use the regular dark window. Hover at (135, 751) for the [complete sample name](https://github.com/TrainerX493/BDRPG/blob/898f6190681e0e4fc7a37bf32f13a86925efced5/branch-fix-status-readability/wide-name-hover.png). Moving away restored the resting frame exactly. Every changed resting pixel was in the bottom bar.

`cargo test --manifest-path desktop/Cargo.toml --release --locked --offline long_map_names_leave_status` uses a synthetic unsaved map and a 316-character refusal. At 800 logical points the previous bar painted the Unsaved label from x=1769.2 to x=1834.8. With the change, all four tested combinations kept the save state and elevation warning visible, and the refusal appeared in full on hover.

## Timing

Repeat the [128² runs](../2026-12-13-i28-map-heights/#timing) in base, candidate, candidate, base order. [Raw samples](samples.json) include the fixture and executable hashes.

p95 in ms | Before | After
---|---|---
Pan | 1.82, 2.13 | 1.91, 2.71
Drag | 1.85, 1.93 | 1.97, 1.98
All paint frames | 41.66, 41.13 | 41.32, 41.27
Commit to view | 47.50, 52.39 | 46.32, 47.57

Active pan and drag stayed below 16.7 ms. Commit frames still exceeded that target.
