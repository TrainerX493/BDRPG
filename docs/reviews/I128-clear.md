# #128 Clear is the intentional-opening brush

[Owner's feature issue](https://github.com/TrainerX493/BDRPG/issues/128). The one visible Clear brush still uses Ctrl+Shift+C. It makes an intentional opening instead of removing the boundary override. Existing Opening data still loads; painting Wall and Undo remain available. Retired shortcut records no longer claim a key or reset the active settings; a user's Clear binding is kept.

| Round | Exact implementation and decision |
|---|---|
| R2 | Base 23060735aad757fb136c17b4d08cd876f3f38b72, source tree 4e27cb74ff621c46de812446077b09dac7ec715a, canonical patch SHA-256 4680c559dd4dde167481ba67216a575ec2ee010e9cdb4e73add6f552bc7179a3. [Independent PASS, receipts and limits](https://github.com/TrainerX493/BDRPG/blob/f20b71666abf8e01f23bc8efc81ce5033dc998cc/branch-codex-128-clear-openings/independent-r2.md). |

Author: Desktop formatting/type check, release build, all 421 native release tests, 12 Linux input batches, isolated picker and its intended controls passed. Independent: seven clean tests; three expected test failures under two isolated behavior changes. Native private Sway: visible brush, both intentional edges, Undo and Redo, saved and reopened snapshot, pan and zoom, and Preview walk from #1 to #2. Only the intended boundary records and the allocation counter changed.

[Capture conditions and exact synthetic files](https://github.com/TrainerX493/BDRPG/tree/f20b71666abf8e01f23bc8efc81ce5033dc998cc/branch-codex-128-clear-openings), including the matching old and new brush lists. The review covers this implementation, not a project format rewrite, other workflows or physical input hardware.
