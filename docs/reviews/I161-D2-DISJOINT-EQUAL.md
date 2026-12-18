# Finite D2 Disjoint equal-height public comparison (#161)

## Scope and independent derivation

This checks one public Rust `editor_model::Session` projection of the
[signed D2 reference][reference], not the complete signed relation. The
[D2 sign-off][sign] is unchanged.

The [concrete Disjoint seed][seed] has A's #7 and #9 at (0, 0) and (2, 0),
and B's #16 and #18 at (4, 0) and (6, 0), all at level zero. A is initially
open, starting at #7 East with north wall #23. B starts at #16 West with
north wall #31. Both begin at 3,000 mm wall height and 2,200 mm door
height. Their other authored fields are fixed synthetic payloads. The
test creates and opens one fresh Linux temporary project to establish
this seed. It saves none of the subsequent edits.

The 13-call tape below was chosen within [D2's admitted grammar][admission].
The expected rows were derived from the signed [chronological
reference][reference] before observing any Rust results. Each Open names
a known map. A non-Open
row belongs to the last Open or to the initial A, its numeric Start
arguments belong to that map, and 3,000, 3,375 and 3,860 are all allowed
heights. The tape fits the 24-call bound. The reference builds each
map's own chronological frames: a Changed edit appends a fresh row
symbol on the target at its cursor; an equal edit preserves both
lines, including their futures; Undo and Redo move the affected
cursor without minting a symbol.

A0 is 3,000/#7 East; A6 and A7 are 3,000/#9 North and South,
respectively. B0, B2 and B3 are 3,000, 3,375 and 3,860 at #16 West.
These ordinals name map-local abstract revisions, not Rust numbers.
Nonzero current symbols have Undo available in this tape; a `+`
indicates a pending Redo.

| Row | Typed call | Result | Open | A current | B current |
| --- | --- | --- | --- | --- | --- |
| 0 | Initial observation | n/a | A | A0 | B0 |
| 1 | Open B | Opened | B | A0 | B0 |
| 2 | Height 3,375 on B | Changed | B | A0 | B2 |
| 3 | Height 3,860 on B | Changed | B | A0 | B3 |
| 4 | Undo B | Moved | B | A0 | B2+ |
| 5 | Open A | Opened | A | A0 | B2+ |
| 6 | Start #9 on A | Changed | A | A6 | B2+ |
| 7 | Face #9 South on A | Changed | A | A7 | B2+ |
| 8 | Undo A | Moved | A | A6+ | B2+ |
| 9 | Height 3,000 on A | Unchanged | A | A6+ | B2+ |
| 10 | Redo A | Moved | A | A7 | B2+ |
| 11 | Open B | Opened | B | A7 | B2+ |
| 12 | Redo B | Moved | B | A7 | B3 |
| 13 | Open A | Opened | A | A7 | B3 |

The central equality is to A's current height, not to an assumed
project-wide height. At row 9, B remains at 3,375 with a 3,860 future.
An observed B write to 3,000, even with an Unchanged return, would fail
the paired public readback; missing either future would also fail its
actual later Redo. These are properties of the expected comparison,
not executed alternate inputs.

## Public observations and limits

Check the exact typed result, actual open map, both maps' current
records and Start facing, and both public Undo/Redo flags on every
row. When active, the seed or a fresh symbolic revision gets bound
to its observed map-local label once; a fresh edit cannot reuse a label,
and later revisits, including the equal edit, must recover that label.
Inactive labels, internal retained frame contents and dispatch
receipts are not compared.

[Rust's typed Height call][height] takes a map ID, whereas the D2
subject takes the operation in its own open context. The test uses
the checked, actually open synthetic map ID for each valid Height
call. That explicit typed input mapping is an assumption of this
comparison, not verification of how the editor supplies it.

[#193](I161-MIXED-HISTORY-REFERENCE.md) already compares many mixed
tapes against an independent Rust reference, including equal Height.
Its analogous equal case arms the peer by changing from its seed
and undoing to the seed, so both heights are equal at the intervention.
This tape instead compares public rows to the signed D2 reference
on its exact Disjoint seed, with distinct current heights when the
two futures are pending. [#206](I161-D2-PUBLIC-HISTORY.md) tests a
Changed fork on the Shared18 seed without Height calls.
[#207](I160-TYPED-SAVED-BASELINE.md) compares Changed-to-Saved and
peer dirtiness; this tape does not assert Saved status. The test does
not establish full model-to-Rust correspondence, editor routing,
production history internals or persistence.

## Linux author stock result

```sh
cargo test --locked --offline -p editor-model --test d2_disjoint_equal \
  d2_disjoint_equal_height_preserves_both_public_futures -- --exact --test-threads=1
```

The author ran this selector once on Linux with Rust 1.100.1 and
warnings denied. Exactly one named test passed: 1 passed, 0 failed,
0 ignored and 0 filtered out.

All 13 typed calls and 14 public readbacks matched the expected rows.
The valid equal-height edit on A returned `Ok(false)` (`Unchanged`);
A retained its current revision label and both maps retained their
pending Redo. B stayed at 3,375 mm through that edit. The later Redo
calls restored A's South-facing Start and B's 3,860 mm height at
their original map-qualified revision labels. This result is from
the author stock run only, not an independent runtime or control result.

| Tested input or record | Pin |
| --- | --- |
| Base commit | `d395f0b3f6b21a2daa397a487814e35654b6f953` |
| Staged tree at execution (before this results note was updated) | `b30f76635149cd98992947e09506b7213889ff6f` |
| Test SHA-256 | `fc5e232f8f64d8c82275a37a0b535c2a43b128729921bd372c22947c2191c431` |
| Cargo.lock SHA-256 | `ca6caa9a48a46a5e47fae38cf809ee08d2c017bf723ebc6205f76ee909ea3313` |
| Author stock receipt SHA-256 | `54c0a1d7e0978cce5fc9edfedb721291b442386925c556258c8bf5e58a8ae911` |

The test and lockfile matched these pins before and after the run.
The stock and control execution pins predate the formatter-only
update. The formatted test file's SHA-256 is
`7663770be27e31722e5ac70039d0540c72fb14b8555bc18247cc823980661bc3`.
The result is limited to public Session behavior on this synthetic
tape. It provides no native editor, input routing, authorization,
private history or persistence coverage.

[sign]: https://github.com/TrainerX493/BDRPG/pull/196#issuecomment-7829264208
[seed]: https://github.com/TrainerX493/BDRPG/blob/d395f0b3f6b21a2daa397a487814e35654b6f953/verification/mixed-history-161/approval/M4-STATEMENT.md#L7-L14
[admission]: https://github.com/TrainerX493/BDRPG/blob/d395f0b3f6b21a2daa397a487814e35654b6f953/verification/mixed-history-161/source/admission.bend#L15-L53
[reference]: https://github.com/TrainerX493/BDRPG/blob/d395f0b3f6b21a2daa397a487814e35654b6f953/verification/mixed-history-161/source/reference.bend
[height]: https://github.com/TrainerX493/BDRPG/blob/d395f0b3f6b21a2daa397a487814e35654b6f953/crates/editor-model/src/lib.rs#L528-L541
