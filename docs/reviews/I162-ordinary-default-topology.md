# #162 ordinary default elevation topology

Independent scoped proof review: **PASS** for the exact tested source and
controls. This is executed author and independent evidence, not a result
of later integration or hosted CI.

Tested source: 8870d2c7933d7187ced5eba05ba4f9655ab3b229,
staged tree f0f66ed0ddc2a56290dd77c5d48fbff0c183fe14, exact
patch SHA-256 6c29c61acd62d63da29278b22945cd4fd4bc984dddb01c5de2164e0377a2922b.
R1's frontend reported an unannotated Plan constructor; R1b added only
its explicit local `C.Plan` type, without changing the construction,
source dependencies, or expected graph results.

## Checked author and independent results

| Check | Executed result |
| --- | --- |
| Bend 2.0.41 frontend, exact three-source inventory | Both exit 0 (not proof verdicts) |
| Pinned Bend verdict | Both exit 0, `ALL PROOFS CHECK` |
| Separate stock emission and direct BendTT | Identical emitted books, seven unique roots, 143 definitions, 164,917 bytes; both exit 0 and `ALL PROOFS CHECK` |
| Source policy 69n | Both exit 1 at the 0.30 chain: missing both 37↔92 directions at the inclusive 70-tick boundary |
| Source policy 71n | Both exit 1 at the 71-tick refusal: unexpectedly creates both 211↔237 directions |
| Separate invalid direct proofs | Author exit 1 at ord__chain07; independent exit 1 at ord__chain03. The proof of the direct empty graph cannot witness either selected four-link equality. Selected Type and all other definition bytes unchanged in each. |

The guarded proof/controls ran 06:34:45–06:35:13 UTC on 2026-12-22
with verified 6 GiB/no-swap scope, peak 1,308,798,976 bytes and no
OOM or kills. The independent run completed 06:37:58–06:38:24 UTC
with the same cap, peak 740,036,608 bytes and zero OOM or kills. Its
scope and guards were released. Its independently constructed seven
full root Types matched the stock emission byte for byte, alongside
the identical complete emitted book. Its receipt seal covers 42
verified files. Complete hashes of the source manifest, exact tool pins,
stock/root digests, distinct control copies and diagnostic attestations
are in [REPLAY-RECEIPTS.json](../../verification/ordinary-default-162/REPLAY-RECEIPTS.json).
No archived signed proof or production source changed.

## Scope

This is a bounded, unsigned mathematical regression of the current
70-tick graph threshold. The actual signed connection model derives
the result from authored floor and face records. The literal expectations
check routes in both directions, absence of extra edges, a valid empty
graph rather than an invalid plan, excluded faces and explicit lower
allowance. The earlier [#55 signed equivalence](../FORMAL-VERIFICATION.md#approved-connection-laws)
does not select the new default for the current production compiler.
The signed [ordinary four-way proof](I162-ordinary-four-way-proof.md)
does not model walls or differing elevations. Existing
[#288 evidence](I126-ordinary-elevation-neighbors.md) has real Steps/Ramps
ordinary moves but is empirical; these new graph equalities do not prove
that the native compiler uses the same rules on arbitrary maps or that
the selected route is physically traversable. No general law signature,
editor verification, legacy retirement or #162 closure is claimed.

The exact scoped proof and its controls passed independently. No hosted
checker or integration result is inferred from this; current-base
integration remains a separate gate.
