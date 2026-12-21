# #162: First wall contact on the authored W600 Walk

Independent review: **PASS** for the bounded Rust observation on base
`320c03c67e314919065ab098a3244086feb35307`, tested source tree
`ecc52d4287ba9aacdec8f00183a28547a346d08d`. R1 finding W600-L1 was two
assertion lines that needed wrapping. R1b changed only those wraps; the
pinned formatter and independent reinspection passed.

## What the Rust test observes

The new [unit test](../../src/navigation/flat_support_trace.rs) shares the
[authored fixture](../../tests/common/w600.rs) with the retained
[#259 regression](I162-WALL-OVERLAP.md). Two flat 2,000 mm tiles share a
clear edge. East's south Wall is 600 mm thick and 3,000 mm high. The body
is 1,500 mm wide and 1,800 mm high.

The test-only observer records the winner already selected by the real
ordinary compile-time sweep. It checks exactly one outbound segment,
from (1,000, 0, 1,000) to (3,000, 0, 1,000) mm, and the Wall on East's
south edge. The Wall starts at x = 2,000 mm. With a 750 mm body radius,
entry occurs when the foot reaches x = 1,250 mm: **250 mm along the
attempted leg**, or exactly 1/8. This is a contact distance, not movement.
The Preview's actual Walk request returns that Wall as the obstruction.
It retains West on the same compiled map; the derived standing centre
remains (1, 0, 1) m. The player moves zero millimetres.

For this fixture only, Rust tile IDs 1 and 2 map to model IDs 23 and 61,
and Rust Boundary ID 1 maps to model Wall tag 83. The sole outbound
segment is leg 0. Rust's selected slot 0 is the Wall after index
deduplication. It corresponds here to rank 0 in the model's singleton
Wall list, not to a general identity between slot and rank.

## Exact executions

The author and a fresh independent reviewer each selected exactly one
test per command with pinned Rust and Cargo 1.100.1, offline and locked.
The integration selector was
`an_authored_side_wall_blocks_strict_overlap_without_moving_the_player`
in `--test traversal`. The library selector was
`navigation::flat_support_trace::w600_compiled_outbound_contact_matches_the_locked_case`.
Each used `-- --exact`.

| Source and selection | Author | Independent |
| --- | --- | --- |
| Unmutated R1b, retained #259 integration | 1 passed | 1 passed |
| Unmutated R1b, new W600 unit | 1 passed | 1 passed |
| Disposable D3, retained #259 integration | 1 passed | 1 passed |
| Disposable D3, new W600 unit | 1 intended failure | 1 intended failure |

D3 tree `6704bf567833c355c3843ab46e8ab1b98f999c43` halves the computed
moving-X entry before winner selection. The test still observes the
correct Wall, refusal, and retained West before failing specifically
at `outbound entry fraction`: 0.0625 instead of 0.125. D3 is not part
of the candidate.

Receipt SHA-256 pins:

- Author: `74525f3cd28f20c5e0f6bb308dae253ff5fe92b40666796285092d233b323d28`
- Independent: `07b4fb9675d72a9a5671fb0e0438b1d21792a2e34e0949810397586e2d2089aa`

These are local Rust results, not hosted CI or a Bend replay. They
compare one authored case with the locked
[WG-W600 specification](../../verification/wall-grazing-162/laws/SPEC.md).
They do not observe a separately stored foot position or the model's
full Frame, establish general Rust–Bend equivalence, or exercise the
editor. No production API or behavior changes. #162 remains open.
