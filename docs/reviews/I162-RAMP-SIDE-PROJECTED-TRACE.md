# #162 ramp side-landing: one projected trace

This unsigned evidence component concerns one fixed authored model
request, the ordinary neighbor move from Tile Space #27 to #61 in
[input.bend](../../verification/ramp-side-162/input.bend).
The [exact proof](../../verification/ramp-side-162/fixed-projected-trace-t5r2.bend#L13-L18)
relates the projection of that actual Bend model run to the following
ordered result:

1. A span with its left end closed and right end open.
2. A transfer.
3. A span with its left end open and right end closed.
4. Arrival at the complete 64-bit Tile Space ID #61, then end of list.

The projection retains result case, event order, both span flags and
arrival ID. It does not compare point coordinates, transfer anchors,
arrival pose, numeric support or clearance, solids or body-height
collision. The statement does not cover any other route, general ramp
behavior, or correspondence to Rust, Preview or the desktop editor.
It does not close #162. The [separate Rust sweep regression](I162-PROFILED-SIDE-SWEEP.md)
in [#274](https://github.com/TrainerX493/BDRPG/pull/274) exercises the same
directed route on fixed Rust fixtures; it is not a numeric correspondence
proof for this Bend witness.

## Recorded checks

- **Stock source:** the author and a fresh independent repeat accepted
  the exact same source closure with Bend 2.0.41 and the pinned
  BendTT kernel through the verdict command.
- **Disposable wrong-flag control:** with the declaration and other
  sources unchanged, the first span's right flag in the outer
  proof-body endpoint was changed from open to closed
  ([the stock occurrence](../../verification/ramp-side-162/fixed-projected-trace-t5r2.bend#L25)).
  The Bend frontend rejected the actual equality witness because it
  supplies an open right endpoint. BendTT was not invoked, and this
  disposable variant is not a shipped proof source.

## Reproduction and boundary

Keep the exact relative source layout: 15 files in
verification/ramp-side-162 and the two existing
verification/coplanar-162/statements imports. The
[source gate](../../tools/check-ramp-side-162-sources.py) pins those
17 files and the exact theorem span. Verify uses it for source bytes
only, not for a proof replay. For a local stock proof replay, use the
[pinned offline Bend 2.0.41 toolchain](../../verification/toolchains/bend-2.0.41/README.md)
and run its verdict command on fixed-projected-trace-t5r2.bend from
verification/ramp-side-162.

## Standalone positive book

One emission from the exact private repository placement took
366.464 ms and produced a 951,320-byte book with 180 definitions.
Its SHA-256 is
2cfbc40fa345373bb1bae07463b3814bf0bef5256719bdb2f3a2008af28ba3a5.
The pinned BendTT kernel accepted that exact book directly in
145.528 ms. The placement evidence seal is
1eac35ba0e6e36e7bc8b65873bfeae7cb370341df65f546b2ced9c3fb15ffe95.

This records one emitted book and one direct stock check, not
byte-identical repeat emissions.

## Direct invalid-proof control

A separate copy of that emitted book changed only the first span's
right flag in the final proof-body endpoint. The theorem declaration,
all headers and the other 179 definition bodies were unchanged, as was the
original stock book. The disposable book's SHA-256 is
0c82e98f20cd30f98dbd8f5705be61271d29442aa5ef8684a2695c9dc780d55b.

The pinned Lean/BendTT kernel rejected that book directly in
145.925 ms (exit 1). At the final equality of the named T5R2 root,
the altered endpoint requires a closed right flag but the unchanged
witness supplies an open right flag. This is the direct kernel
control, distinct from the frontend-only rejection above. The direct
diagnostic SHA-256 is
25cc4132ff96ac445398d00bc987819fa9c1964026d5aa06877926ccd85af388,
and the verified control evidence seal is
875cfc2a2881b97fd815b1ae288d9477602a0fb3e70762674e7429deecf7a119.

## Actual-run refusal, separate supporting check

The [R1 check and replay instructions](evidence/i162-ramp-side-projected-trace/REFUSAL-R1-REPLAY.md)
use the same authored scene and source ID. Only bit 63 of the requested
destination changes. One independent pinned-checker verdict confirmed
that the actual model returns full `Refused` (exit 0, 329.040 ms).
This is a distinct behavioral observation, not another malformed-proof
control or a general refusal guarantee.

## Provisional statement and definitions

The [readable RS-S1 candidate](evidence/i162-ramp-side-projected-trace/RS-S1-SPEC.md)
and [semantic inventory](evidence/i162-ramp-side-projected-trace/RS-S1-SEMANTIC-CANDIDATE.tsv)
cover only the successful projected result above. The inventory pins the
statement header, 34 reached project definitions, the resolved project
references and the exact external Bend Base source. Proof bodies used
only as witnesses, the emitted book, the checker and its results, and
the separate R1 evidence are not part of the proposed meaning.

The existing source gate checks the exact 17-source inventory and
statement bytes only. It does not check the semantic candidate or replay
either proof. This candidate is unsigned, not a law lock or owner
signature, and does not close #162.
