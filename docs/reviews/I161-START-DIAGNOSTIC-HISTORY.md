# Start diagnostics across typed Undo and Redo (#161)

[#81][diagnostics] showed that moving Start can clear its Start warning while
leaving the former Start floor's obstruction in place. This follow-up checks
that distinction through Undo and Redo in the same open typed Session,
without reopening the map or changing its geometry.

In synthetic map A, Floor #3 is 1 m above Start Tile Space #1, inside the
default 1.8 m standing height. Tile Space #2 is clear, three cells away.
Every row compared the full authored map with its expected state, the active
revision and Undo/Redo availability, the typed Start diagnostic, and both
cached playability and the result of constructing a model Preview.

| State of A | Authored Start | Revision | Undo / Redo available | Start diagnostic | Cached playability and compiled Preview |
| --- | --- | ---: | --- | --- | --- |
| Initial | #1, North | 0 | No / No | Blocked by Floor #3 | Blocked by Floor #3 |
| Set Start | #2, North | 1 | Yes / No | None | Playable; Preview starts at #2 |
| Undo | #1, North | 0 | No / Yes | Blocked by Floor #3 | Blocked by Floor #3 |
| Redo | #2, North | 1 | Yes / No | None | Playable; Preview starts at #2 |

The separate obstruction on Floor #1 remained in the diagnostics in all
four rows. Inactive map B kept its exact name and authored dungeon in every
row; its revision, history, diagnostics, and playability were not inspected.
The [mixed-history reference][mixed] checked a broader set of typed history
operations but did not compare diagnostics.

## Verification and limits

The author and a fresh independent reviewer each ran the one focused
positive test on stock production code at
[`4f914ff175db045e2531f50d654c5a5b96ea5937`][baseline]. The private test-only
tree was `6e10ea52f87932fc75e19b23a954d856f81a53af`. The author receipt
records Rust and Cargo 1.100.1, offline and locked, with warnings denied.

| Run | Result | Log SHA-256 |
| --- | --- | --- |
| Author | 1/1 passed, 60 filtered | `8ae116df96b7ba7fed3c5bc0d8f2e8819060b7c02675208b459143ec970c41fe` |
| Independent Max review | 1/1 passed, 60 filtered | `6d6bde8ac5da9a254d7cf23a22349085b0fe0cbc450f39291925d351e32c596f` |

Test-only patch SHA-256:
`63cbc7a3b8749c01a280d9e72c270b453c3b45612cb38f85b0df7430d55954f8`.

This is a finite typed Rust result, not a Bend proof or general editor
correspondence. It does not check Saved status or persistence, popup or UI
routing, diagnostic selection, native Preview rendering, or the full stored
history payload. The test and raw execution receipts were not published.

[diagnostics]: https://github.com/TrainerX493/BDRPG/pull/81
[mixed]: I161-MIXED-HISTORY-REFERENCE.md
[baseline]: https://github.com/TrainerX493/BDRPG/commit/4f914ff175db045e2531f50d654c5a5b96ea5937
