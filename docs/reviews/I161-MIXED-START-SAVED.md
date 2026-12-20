# Saved status across mixed Start history (#161)

One typed Rust Session started from two authored maps with a saved baseline.
Across 12 fixed calls and 13 readbacks, it moved Start on map A and changed
Start direction on map B, then opened maps and used Undo and Redo on each.
The expected Start records and directions were written from the authored
seeds before opening the Session. Each row checked the active map, both
maps' authored data and Undo/Redo availability, and the project-wide
`Session::unsaved()` bit. The expected bit was whether either map differed
from its own authored baseline, not whether its revision or history changed.

| Selected readback | Project status |
| --- | --- |
| A's Start moved; B still matched its baseline | Unsaved |
| A's move undone; B's direction still differed | Unsaved |
| Both exact seed dungeons restored, with Redo available | Saved |
| Either map redone separately from the restored baseline | Unsaved |
| Each of those Redos undone again | Saved |

The [signed Wall Height law][r2] compares typed height history but does not
observe Saved. The [height-only Rust baseline][height] already checks the
dirty peer rule. [Mixed-history evidence][mixed] did not check Saved, and
the [Start diagnostic check][diagnostics] explicitly excluded it. This case
checks the same project-wide bit when the two maps have different kinds of
ordinary edits.

## Verification and limits

The author and a fresh independent reviewer each ran the one focused test
on stock production base [`ef44afc140166098d421b890aa9df0ffaf0aabdd`][base]
with private test-only tree `d57df02986729ae6df0809989d0a3ee0cf7581bd`.
Each run passed **1/1**, with all 13 readbacks in that test.

| Run | Log SHA-256 |
| --- | --- |
| Author | `59f93d6936c8f6944253648e491d0d66ace472d5fe7cb415b1f07f87149be990` |
| Independent | `9d3e1d3f26b5bc4c61925425015bbfe03a8582cacde60fd6e2ffbef755528700` |

The documentation update did not rerun the test. The tape did not save,
reopen the project or allocate IDs after setup. It checks a finite typed
observation, not the editor's displayed status, private history or dirty-map
membership, file persistence, arbitrary histories, or a Bend proof.

[r2]: ../../verification/typed-height-history-r2/README.md
[height]: I161-UNDO-LABEL-RETENTION.md
[mixed]: I161-MIXED-HISTORY-REFERENCE.md
[diagnostics]: I161-START-DIAGNOSTIC-HISTORY.md
[base]: https://github.com/TrainerX493/BDRPG/commit/ef44afc140166098d421b890aa9df0ffaf0aabdd
