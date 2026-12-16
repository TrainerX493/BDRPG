# Map wall height: opening comparison and test receipts

Both original PNGs are unedited 1280 × 720 desktop opening frames at 1×, with the same synthetic **Terrace Court** cardinal-v2 map, Map List active, display elevation −0.2, Revision 0 and Saved. No owner project, window, or account information is shown. The before Inspector does not have a wall-height setting. The after Inspector shows **Wall height: 3.000 m** and **Change wall height…**.

Native scope: opening frames/control visibility only. The interaction capture did not complete; native Apply, Undo, and 3D Preview were not verified. The initial pair received no input. A bounded after-only run stopped after the control-opening click when the capture check could no longer find its expected Map View landmark. No setting was entered or applied. All disposable fixture copies stayed byte-identical.

## Exact pins

| Item | Before | After |
| --- | --- | --- |
| Source commit | `335941a21aaf5e9046c2bde19dd604bac9f1a215` | `8eebfe649c3659b4fde794f14d4d44c9d5949dfc` |
| Source tree | `fd34673d90eba2699cfebead866527b06b0b2f7f` | `749177e16fb66ab7bdf7133edc90ac83eeef8365` |
| Release executable SHA-256 | `52534f722ae6b63f18de066d54b6328e755ade42bad34874c0a0f0c085ce9173` | `d6ebe6b8e82790c2a6155e00f842b8f038d4c9023db0a6a168c03f6e99d13eec` |
| Opening PNG SHA-256 | `5fc9a6637e8faa7fd999420fed18e594d1e5c551952e06a4c36f1424c3763731` | `b5f53576985644e404ac8d97be0c6a7d530c718c557143019aef43cbdcf5c7de` |

Synthetic fixture SHA-256 (same both sides): `50f3aeb721a06b522d5df3f84f1bed1482f135dde9a6dac6afc87b77b8f9346b`. Both locked default release executables were built offline with Rust/Cargo 1.100.1 and verified embedded source commits.

## Exact targeted test receipts

The five cases each passed individually on the candidate, detected the stated omission in a disposable build, and passed individually again after restoration. The model commands each selected one integration test and filtered 57; the desktop commands each selected one egui unit test and filtered 270. This is scoped local evidence, not full-suite or hosted CI.

| Case | Candidate result | Behavior-negative control |
| --- | --- | --- |
| `wall_height_apply_is_map_local_undoable_and_reopens_in_v2` | Wrong map, invalid value and unchanged value cannot edit; valid value keeps the start and other map unchanged, supports Undo/Redo and reopens in v2. | Skip height commit while reporting success: model remains at 3.000 m, not 3.500 m. |
| `wall_height_recompiles_painted_and_generated_walls_without_changing_door_aperture` | Both types of wall rebuild to 3.500 m with the same door aperture and boundary IDs. | Skip height commit: compiled wall top stays at 3.000 m. |
| `wall_height_saves_inside_existing_v3_copy_without_touching_source` | A bound v3 copy reopens at 2.751 m; the original remains byte-identical. | Skip height commit: reopened copy remains at 3.000 m. |
| `meters_are_parsed_as_exact_millimeters` | Exact decimal meters convert to integer millimeters; malformed/over-precise inputs reject. | Drop final millimeter digit: 2.201 m becomes 2200 mm. |
| `only_explicit_apply_changes_the_named_map` | Enter in the field does not commit; Apply sets 3.751 m on the named map only, with one edit. | Let Enter apply: height changes when it must stay at 3.000 m. |

The compiled geometry test does not establish same-start native 3D rendering or a distinct end-to-end clearance scenario.
