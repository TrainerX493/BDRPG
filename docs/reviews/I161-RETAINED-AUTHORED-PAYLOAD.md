# Retained authored snapshot payloads (#161)

## Scope

The [kernel unit test](../../src/dungeon/retained_payload_tests.rs) observes
the current dungeon and reads each retained `Dungeon` directly from
`UndoLog`. It tests one finite, below-cap sequence on one already-current,
in-memory map. It does not infer stored payloads by replaying the history or
by inspecting only the map returned after restoration.

## Frozen expectations

The seed explicitly sets the wall height to 3,000 mm and the door height to
2,200 mm before history begins. It contains exactly one authored floor,
`NodeId(7)` at `(x=2, z=-1, level=0)`. Each checked current or retained
payload must contain the exact door height and that singleton floor record,
along with the wall height below. The paper expectations were recorded
before the run.

| Row | Operation | Current wall (mm) | Past (mm), oldest first | Redo (mm), next first |
| --- | --- | --- | --- | --- |
| 0 | Seed | 3,000 | none | none |
| 1 | Set 3,375 mm | 3,375 | 3,000 | none |
| 2 | Set 3,550 mm | 3,550 | 3,000, 3,375 | none |
| 3 | Undo | 3,375 | 3,000 | 3,550 |
| 4 | Undo | 3,000 | none | 3,375, 3,550 |
| 5 | Redo | 3,375 | 3,000 | 3,550 |
| 6 | Set 3,860 mm | 3,860 | 3,000, 3,375 | none |

The observer converts Redo to next-first order because the kernel takes
the next entry from the end of its internal container. The 3,550 mm payload
is checked while retained; the branch at row 6 discards it without restoring
it. The test checks these authored fields, not private revision labels or
their relationship to payloads. It does not cover allocation history, cap
eviction, arbitrary authored records, persistence, or editor behavior.
It is not a new law or a correspondence proof.

## Author stock run

Linux, Rust and Cargo 1.100.1, locked and offline. The named root-library
unit `dungeon::retained_payload_tests::retained_wall_height_snapshots_keep_authored_payloads`
ran once using the exact filter: **1 passed, 0 failed, exit 0**. The actual
limits were one CPU quota, one build job and test thread, 6 GiB memory,
no swap, and a 295-second runtime limit plus a 3-second stop limit. Source,
lockfile, patch, oracle and tree identities matched before and after.

| Exact input or record | Identity |
| --- | --- |
| Base commit | `91b6f3ee106673d8481f67eb875e43f73693dcc7` |
| Tested tree before this record | `4e113d0dbe91815b7431ccd9c53549358569274d` |
| Kernel module SHA-256 | `31ba82627bedf1b3b6a0b4efa4bd3bdeec12adada01d83eca6a393947973d696` |
| Test source SHA-256 | `f75bbc13e41d41604918e077c40e04220bddb2a9ee8677de237b4074125bbdf1` |
| Cargo.lock SHA-256 | `ca6caa9a48a46a5e47fae38cf809ee08d2c017bf723ebc6205f76ee909ea3313` |
| Tested patch SHA-256 | `1b045356723c568be8e7e593aa12d3d4c0a92c6a93f10740eefd5fbd47d73cfd` |
| Frozen oracle SHA-256 | `5e1378f40608a90e6edb225b0b3b0c532def7c61be1a60c18d13f53c976a300b` |
| Raw author receipt SHA-256 | `8d8d2c595363e5977f989bf196fce7f94d26f89f98e0d9d237e8d5900216d47b` |

The run and pins in this section are the author stock evidence.

## Independent stock and comparison control

An independent run of the same named kernel unit on the tested source tree
above also passed exactly one test, with exit 0. In a separate control,
only row 4's second expected Redo wall height was changed from 3,550 mm
to 3,551 mm; the production code and inputs were unchanged. The actual
retained future still contained 3,550 mm in that slot. The control failed at
`row 4: retained future, next first` with exit 101, as intended.

This shows the comparison detects an incorrect expected retained payload
in this finite tape. The expectation-only change is not in the candidate:
the author-tested source, EOF registration, frozen oracle and lockfile
are unchanged. The result does not establish behavior for other discarded
snapshots, model correspondence, or editor dispatch and effects.

| Independent evidence | SHA-256 |
| --- | --- |
| Exact stock raw receipt | `8da9289a530bb4aa7a76422ef44919be535a2c2345872df7c8d3f90c3efbdfac` |
| Expectation-only control raw receipt | `6f6ca2dddfd51c07edd4f981fd4eacbfeed88ac14b32d931587d590e73d32232` |
| Comparator delta | `7b966ad31c5a116752206e4349ad41e6eb7d613b14da7fc01da9cb630d3de48b` |
| Independent receipt group | `25279877458fdc6421754b3cabaf63f69f038918ecb5d528132b1e09587a1eb4` |
