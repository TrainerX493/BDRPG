# #161: a valid atomic batch that ends unchanged preserves Redo

[Issue #161](https://github.com/TrainerX493/BDRPG/issues/161) ·
[History coverage inventory](I161-PRODUCTION-COVERAGE.md)

The [regression](../../tests/project_atomic_history.rs) uses one synthetic
in-memory map with an authored Tile Space. It commits a 3,860 mm wall
height and undoes that edit. One valid batch then sets 3,375 mm and
restores 3,000 mm, without issuing new IDs. The batch returns
`EditOutcome::Unchanged`, keeps the full dungeon and its allocation
cursors intact, and adds no Undo step. A real Redo restores the earlier
3,860 mm snapshot exactly.

This case is distinct from a singleton that already equals the current
height, an empty or invalid batch, and two separately committed edits.
The expected outcomes were fixed before the first run.

| Exact pin or receipt | Identity |
| --- | --- |
| Base commit | `14d54e2142f46c46020484e560558add6824045b` |
| Tested tree before this note | `99e6c65b43d4d6f8baeb8ad84e5aae155ce8bad3` |
| Test SHA-256 | `13bf0dfa6e01a942695a20a55012971a0f0586173c6770304472c071ad954d18` |
| Cargo.lock SHA-256 | `ca6caa9a48a46a5e47fae38cf809ee08d2c017bf723ebc6205f76ee909ea3313` |
| Author receipt SHA-256 | `dbdc1c189f621f00f12eb991d1899ddd93362bfbe634fd144563a2627e9158e4` |
| Independent replay receipt SHA-256 | `31fb07d718840305d8742acce6e547426e591a4732071442649439bb3a374ccb` |

Both Linux runs used Rust/Cargo 1.100.1, locked offline, one CPU quota,
one build job and test thread, 6 GiB RAM, zero swap and a 295-second
runtime plus three-second stop limit. Each exact selector
`valid_net_zero_dimension_batch_preserves_pending_redo` ran once:
**1 passed, 0 failed, exit 0**. The pins matched before and after.
No mutation control or full-suite result is recorded here.

This is one finite check at the typed Project boundary. It does not pair
retained revision labels with payloads or establish Session/editor
routing, full production correspondence, persistence, or an R2 proof.
