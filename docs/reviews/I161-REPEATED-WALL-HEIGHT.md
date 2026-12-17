# Restore distinct revisions at the same wall height

[PR #185](https://github.com/TrainerX493/BDRPG/pull/185) · [Issue #161](https://github.com/TrainerX493/BDRPG/issues/161)

One ordinary in-memory map uses a configured door height of 2000 mm and starts with a wall height of 3000 mm. Both public `Session::set_wall_height` calls return `Ok(true)`: first to 3375 mm, then back to 3000 mm. The two 3000 mm states have different displayed revisions. Two public Undo calls restore 3375 mm and the initial 3000 mm at their original labels; two Redo calls restore 3375 mm and the newer 3000 mm at their original labels. Each move returns true. The test checks the active map and Undo/Redo availability at every state. It does not read private history IDs.

The exact default, locked/offline `editor-model` library selector was `height_cursor_readback_probe::wall_height_undo_redo_preserves_equal_height_revisions`. From source commit `1eab835205962a6e0c3d65fe88b359282bf1feca` (tree `fc696fd3e66e35dd318ce5761b09e91b27bf6117`), the worker and independent reviewer each ran one test: one passed and five were filtered out. The worker receipt manifest is `927e024e9b6537ba0c19c6d2b882b9c03f3b5dcf48130eaff9543f0366b11b52`.

[Independent R1: PASS](https://github.com/TrainerX493/BDRPG/pull/185#issuecomment-7822802639). The independent receipt manifest is `1f67fc7572ecd15f38c7598279e158bc00cb2e89f269c75819ede90ad4a993ad`.

| R1 run | Recorded test executable SHA-256 | Stdout SHA-256 |
| --- | --- | --- |
| Unchanged test, passed (exit 0) | `fb6c78c2d49f287d28afbdaf66f47315ddcad4f7b486c985f575a68df18b30c7` | `3ee04f8cbdeaf89243d42712deba936c9598bcb013a42402574fd01d1129da88` |
| Wrong-label-only control, expected rejection (exit 101) | `14f3b2e4cfab98280bed3a9e9eda05d26d37e61927662f91e2c8c63919598a3c` | `99c8bc871a5b6514cbbb09ef8b6a65ca27781b9c14f25a8a1b63fd42e98b8608` |

The independent control changed only what the test expected after the second Redo: the initial displayed revision, 0, instead of the later label, 2. It failed at that assertion. The map, 3000 mm height and history flags matched. This was a deliberately wrong expectation in a disposable test copy, not a production mutation or an observed defect.

[Head Verify](https://github.com/TrainerX493/BDRPG/actions/runs/50169292842) and [PR Verify](https://github.com/TrainerX493/BDRPG/actions/runs/50169302683) passed. This note does not report a Desktop result.

This is one public Rust model regression. It does not establish broader Bend-to-Rust correspondence, native input behavior, authorization or persistence. It does not alter the Bend law or its signature.
