# Finite public history comparison with signed D2 (#161)

This checks one ordinary typed tape against a public projection of the
independent D2 reference, not the complete signed relation. See
[the signed model evidence](I161-mixed-two-map-proof.md), its
[sign-off][sign], and [the coverage inventory](I161-PRODUCTION-COVERAGE.md).
The declaration, checker and proof sources are unchanged.

## Fixed inputs and derivation

Use the [concrete Shared ID seed][fixture] represented by D2's `Shared18`,
initially B: A has flat #7 at (0,0) and #18 at (2,0), with Start #7/East
and its north wall #23. B has flat #16 at (4,0) and its distinct #18 at
(6,0), with Start #16/West and its north wall #31. The initial wall and door heights are 3,000 and 2,200 mm on each map.
The remaining ordinary schema fields are fixed synthetic authored data.
A fresh temporary copy is created and opened once to construct the public
Session; the subsequent tape is in memory and no edits are saved.

The two chronological lines below follow the signed [seed][port],
[admission][admission] and [independent reference][reference], transcribed
before running Rust. There are 14 known typed calls, within the 24-call
bound. The intended map for every non-Open call is the initial B or the
last preceding Open's destination; each requested tile is #18 on that map.
Start changes the selected tile and resets facing to North. A changed
edit keeps the line through the cursor and appends a fresh frame named by
the current input row. Undo and Redo move the cursor to a retained frame
without minting one. An exhausted Redo leaves both lines unchanged.

| Row | Typed call | Result | Open | A current | B current |
| --- | --- | --- | --- | --- | --- |
| 0 | Initial observation | — | B | A0 | B0 |
| 1 | Set Start #18 | Changed | B | A0 | B1 North |
| 2 | Face #18 South | Changed | B | A0 | B2 South |
| 3 | Undo | Moved | B | A0 | B1 North + |
| 4 | Open A | Opened | A | A0 | B1 North + |
| 5 | Set Start #18 | Changed | A | A5 North | B1 North + |
| 6 | Face #18 South | Changed | A | A6 South | B1 North + |
| 7 | Undo | Moved | A | A5 North + | B1 North + |
| 8 | Face #18 West | Changed | A | A8 West | B1 North + |
| 9 | Redo | Exhausted | A | A8 West | B1 North + |
| 10 | Open B | Opened | B | A8 West | B1 North + |
| 11 | Redo | Moved | B | A8 West | B2 South |
| 12 | Open A | Opened | A | A8 West | B2 South |
| 13 | Undo | Moved | A | A5 North + | B2 South |
| 14 | Redo | Moved | A | A8 West | B2 South |

A0/B0 are the initial maps; all other current frames start at #18. A
nonzero symbol has Undo available, and `+` denotes Redo. Row 8 truncates
A's South future but leaves B's pending South future, which row 11
actually restores. If row 6 instead turned B's own #18 South, it would be
a valid typed edit on that map: it would leave A at A5, change B and consume
its old Redo future. The same successful return or displayed open map
would not hide the mismatch in the two public readbacks. This is a
written discrimination control, not an executed production fault.

## Public observations

The test feeds only the typed operation and its arguments to the Session
(a map ID only for Open). It checks each exact typed result, the actual
open map and both maps' current authored records, Start facing and
[Undo/Redo availability][history]. The [typed Start methods][start]
take a tile ID but no map ID. Opaque active revision labels are bound to
map-qualified D2 symbols when first observed on an initial open or a new
commit. A commit cannot reuse a label on that map, including an
abandoned one; a move must restore the previously bound label. The raw
numbers, inactive revision labels, dispatch receipts and private history
frames are not compared. In this tape, which map changed is observed from
both public readbacks, not from a private selected-map field.

## Author stock result

On Linux with Rust 1.100.1, the author ran this exact locked, offline
selector against [base `363ad28c`][run-base] plus the pinned test below.
Acceptance is **exactly one named test passed**. The integration target
is Linux-only because its synthetic fixture uses the Linux project
creation path. A zero-test run on another platform is not evidence.

```sh
cargo test --locked --offline -p editor-model --test d2_public_history \
  d2_shared18_public_rows_match_reference -- --exact --test-threads=1
```

The stock run exited 0: one test passed, none failed, ignored or
filtered out. The test completed all 14 typed calls and 15 public
readbacks (the initial observation and one after each call), including
A's exhausted Redo and B's restoration to its original South revision.
No independent replay or production mutation is reported here.

| Pinned input or receipt | SHA-256 |
| --- | --- |
| [Test source][test-source] | `93b83be85afef512d80508f374ef266e1f860b16579bcd8c7f84f8892dfcb097` |
| [Cargo.lock][run-lock] | `ca6caa9a48a46a5e47fae38cf809ee08d2c017bf723ebc6205f76ee909ea3313` |
| [D2 approval packet manifest][packet] | `7f68cf767dfc198a4eb92e1f84a217bd278e8475f5e1cd39f071de90039326a4` |
| Author stock-run receipt | `c15c9a23d5eb2d1757702580d50247008c86c6291a8002702fdd3f76af3a311c` |

Unlike [#198](I161-SHARED-TILE-ID-HISTORY.md), this uses the full D2 seed
and a target-local fork that actually exhausts one map's Redo while the
other map's earlier future remains available. This is one bounded
comparison, not a proof about Rust or the running editor. It covers no
Wall Height calls, GUI or native input, authorization, allocation,
private-history equivalence, persistence behavior or cap eviction.

[sign]: https://github.com/TrainerX493/BDRPG/pull/196#issuecomment-7829264208
[fixture]: https://github.com/TrainerX493/BDRPG/blob/363ad28c049bbc6a6ad53b724747a428a538c77d/verification/mixed-history-161/approval/M4-STATEMENT.md#L7-L14
[port]: https://github.com/TrainerX493/BDRPG/blob/363ad28c049bbc6a6ad53b724747a428a538c77d/verification/mixed-history-161/source/port.bend#L82-L95
[admission]: https://github.com/TrainerX493/BDRPG/blob/363ad28c049bbc6a6ad53b724747a428a538c77d/verification/mixed-history-161/source/admission.bend#L15-L53
[reference]: https://github.com/TrainerX493/BDRPG/blob/363ad28c049bbc6a6ad53b724747a428a538c77d/verification/mixed-history-161/source/reference.bend
[start]: https://github.com/TrainerX493/BDRPG/blob/363ad28c049bbc6a6ad53b724747a428a538c77d/crates/editor-model/src/lib.rs#L555-L569
[history]: https://github.com/TrainerX493/BDRPG/blob/363ad28c049bbc6a6ad53b724747a428a538c77d/crates/editor-model/src/lib.rs#L713-L742
[run-base]: https://github.com/TrainerX493/BDRPG/commit/363ad28c049bbc6a6ad53b724747a428a538c77d
[test-source]: ../../crates/editor-model/tests/d2_public_history.rs
[run-lock]: https://github.com/TrainerX493/BDRPG/blob/363ad28c049bbc6a6ad53b724747a428a538c77d/Cargo.lock
[packet]: https://github.com/TrainerX493/BDRPG/blob/363ad28c049bbc6a6ad53b724747a428a538c77d/verification/mixed-history-161/approval/PACKET.sha256
