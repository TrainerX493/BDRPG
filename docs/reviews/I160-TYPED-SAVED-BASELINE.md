# #160 typed Wall Height saved-baseline readback

## Scope

This is one finite comparison of the content-based status clause in the
[signed U2 written scope][u2] with the public Rust `editor_model::Session`
command and state readbacks. The [U2 sign-off][u2-sign] and the
[signed B3 command model][b3-sign] are unchanged. This comparison starts at an
already-typed, valid change to an explicitly chosen, current map. It does not
check the running editor, an Apply handoff or the number/order of editor
publications. B3's abstract `Unsaved = True` is distinct from the editor's
content-based status.

The [existing repeated-height check][repeat] already covers a fresh revision
when a later edit returns to an earlier height, but does not read the saved
status. The [peer-Redo check][peer-history] covers a different map's history
when the target takes a new branch. Here the same full dungeon restoration is
checked with a clean peer and with a dirty peer, without saving either edit.
The [ordinary history bridge][ordinary] is separate evidence.

## Fixed fixture and projection, before running Rust

At the tested [master base `573164d8`][base], seed A with floor #7 at
(0, 0, 0), its north wall #23 and Start #7; seed B with floor #16 at
(4, 0, 0), its north wall #31 and Start #16. Wall heights are respectively
3,000 and 3,200 mm, door heights 2,200 mm. Both seed records have their own fixed allocation counters, no
transitions, and no generated exterior walls. One fresh synthetic two-map
project is created on Linux and opened on A to establish the baseline. No
edits are saved or reopened. Subsequent operations are the ordinary typed
ones in the table.

For each map the expected raised dungeon comes from those inputs by replacing
only `wall_height_mm` in its canonical fixture records, then decoding the
records as a `Dungeon`. Neither the typed setter nor any observed edit supplies
the expected state. The test compares both full `Dungeon` values, map IDs and
names, both public Undo/Redo flags, and project `Unsaved` at each row. The map
list starts clean and is never edited. U2's status clause then predicts
`Unsaved = (A != A_saved) || (B != B_saved)` in this two-map fixture.

Letters with a number are map-qualified revision symbols named by the row of
their edit; A0/B0 represent initial revisions. The first encounter binds a
symbol to the active public Rust revision. A changed edit may not reuse any
seen label for that map, even when it returns to the same dungeon. Undo/Redo
visits must recover the exact earlier label. A plus sign indicates a Redo
future; only non-initial frames have Undo available in this tape.

| Row | Typed operation | Expected result | Active | A frame and wall height (mm) | B frame and wall height (mm) | Project |
| --- | --- | --- | --- | --- | --- | --- |
| 0 | Initial open | — | A | A0 / 3,000 | B0 / 3,200 | Saved |
| 1 | A height 3,400 | Changed | A | A1 / 3,400 | B0 / 3,200 | Unsaved |
| 2 | A height 3,000 | Changed | A | A2 / 3,000 | B0 / 3,200 | Saved |
| 3 | A Undo | Moved | A | A1+ / 3,400 | B0 / 3,200 | Unsaved |
| 4 | A Redo | Moved | A | A2 / 3,000 | B0 / 3,200 | Saved |
| 5 | Open B | Opened | B | A2 / 3,000 | B0 / 3,200 | Saved |
| 6 | B height 3,650 | Changed | B | A2 / 3,000 | B6 / 3,650 | Unsaved |
| 7 | Open A | Opened | A | A2 / 3,000 | B6 / 3,650 | Unsaved |
| 8 | A height 3,400 | Changed | A | A8 / 3,400 | B6 / 3,650 | Unsaved |
| 9 | A height 3,000 | Changed | A | A9 / 3,000 | B6 / 3,650 | Unsaved |
| 10 | Open B | Opened | B | A9 / 3,000 | B6 / 3,650 | Unsaved |
| 11 | B Undo | Moved | B | A9 / 3,000 | B0+ / 3,200 | Saved |
| 12 | B Redo | Moved | B | A9 / 3,000 | B6 / 3,650 | Unsaved |

Rows 2 and 9 each restore A by a new Changed edit, not an Undo, and neither
may reuse A0. B is wholly unchanged by either A restoration. B's later Undo
removes the remaining dirtiness and would expose A being incorrectly left
dirty. Undo/Redo are supporting public history readbacks, outside the signed
U2 episode. The trace does not observe complete history stacks, a production
identity ledger, cap eviction, native input, authorization, or saved-file
behavior.

## Linux stock result

The following locked, offline selector ran on Linux with pinned Rust
1.100.1 and warnings denied:

```sh
cargo test --locked --offline -p editor-model --test wall_height_saved_baseline \
  changed_wall_height_can_restore_saved_without_clearing_a_dirty_peer -- --exact --test-threads=1
```

The named test ran once and passed; zero failed, ignored, measured, or
filtered out (exit 0). All 12 typed operations and 13 public readbacks
matched the frozen expectations above. Both restorations of A returned
Changed with fresh map-qualified revisions. The project read Saved with B
clean and Unsaved with B dirty. B's Undo then yielded Saved while A stayed
restored; B's Redo restored Unsaved. A successful zero-test run is not
evidence.

| Exact stock run input or receipt | Identity |
| --- | --- |
| Tested [master base][base] | `573164d81910dc20f621354eea36674fb1c690ac` |
| Tested staged tree (before this evidence-only update) | `3268a185181252b3a3e074f1edacfd9abb7fa18e` |
| [Test source][test-source] SHA-256 | `5af907ce18d019a886af7eec06470715398dea8863a107ea39c3c73bbdfa448b` |
| [Cargo.lock][run-lock] SHA-256 | `ca6caa9a48a46a5e47fae38cf809ee08d2c017bf723ebc6205f76ee909ea3313` |
| Author stock receipt SHA-256 | `01d3ba4be5af568cd22ac7195a650a3a65f281c1a168d895724e822beab3e937` |

The staged inputs matched before and after the run. This is a bounded
typed state check, not an observation of an editor handoff, publication
count/order, or complete production correspondence.

[u2]: https://github.com/TrainerX493/BDRPG/blob/363ad28c049bbc6a6ad53b724747a428a538c77d/verification/wall-height-ui-u2/approved_u2/APPLY-BRIDGE-U2.md#L21-L23
[u2-sign]: https://github.com/TrainerX493/BDRPG/pull/203#issuecomment-7832620580
[b3-sign]: https://github.com/TrainerX493/BDRPG/pull/195#issuecomment-7827554028
[repeat]: https://github.com/TrainerX493/BDRPG/blob/363ad28c049bbc6a6ad53b724747a428a538c77d/crates/editor-model/src/height_cursor_readback_probe.rs#L323-L375
[peer-history]: https://github.com/TrainerX493/BDRPG/blob/363ad28c049bbc6a6ad53b724747a428a538c77d/crates/editor-model/src/lib.rs#L1025-L1144
[ordinary]: I161-ordinary-history-proof.md
[base]: https://github.com/TrainerX493/BDRPG/commit/573164d81910dc20f621354eea36674fb1c690ac
[test-source]: ../../crates/editor-model/tests/wall_height_saved_baseline.rs
[run-lock]: https://github.com/TrainerX493/BDRPG/blob/573164d81910dc20f621354eea36674fb1c690ac/Cargo.lock
