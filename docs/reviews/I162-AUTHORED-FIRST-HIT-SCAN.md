# #162: Authored full scan versus one indexed flat Walk

[Independent R1c report](https://github.com/TrainerX493/BDRPG/issues/162#issuecomment-7905960017) · [Broader scope](https://github.com/TrainerX493/BDRPG/issues/162)

The ordinary Rust fixture keeps four authored solids in all three cases:
the Wall on the destination's outer east edge, the two ordinary floor
slabs and the ordinary roof over the destination. The independent
integer-midpoint scan builds these from the authored fixture dimensions;
it does not consume the compiled bounds, indexed candidates or Rust's
production contact function. All interval endpoints in this fixture
occur at integer millimetres, so the first strictly overlapping
midpoint interval identifies the exact entry distance.

| Case | Independently expected unique hits | Public outcome |
| --- | --- | --- |
| Roof before Wall | Roof at 250 mm, Wall at 1,950 mm | Blocked by roof |
| Head-grazing roof | Wall alone at 1,950 mm | Blocked by Wall |
| Head and endpoint grazing | No hit, same four solids | Clear |

The recorded indexed sweep checks the typed identities, slot order for
these four distinct boxes, unique hit distances, winner and public
traversal. It is not the existing shared-arithmetic index differential
or an additional equal-entry tie fixture.

| Round | Staged tree | Result |
| --- | --- | --- |
| R1 | `02cc45b022c4e7858406e02af06883bf1d353bad` | Source review requested moving the unique-hit assertion after winner and public traversal. |
| R1b | `005c05db46d41d6807eedb875f70a78735b2e95d` | Assertion-order fix reviewed; formatter requested three wraps before any build. |
| R1c | `fa0d9a648075494f6efe199d4ad0c4015aad7d90` | Formatting and exact stock selector passed on both author and independent builds; separate distance control failed as intended in both. |

Both reviewers used the pinned Rust 1.100.1 toolchain, separate fresh
targets, locked offline debug builds and the exact library selector
`navigation::flat_support_trace::authored_flat_full_scan_matches_the_indexed_walk`.
Each stock run selected one test and filtered out 40. In the disposable
control, the non-winning Wall contact became 1,949 mm instead of 1,950.
The identical roof winner and public blocked assertions passed before
the unique-hit check failed. The control is not included here.

This finite, test-only observation covers neither general spatial
correctness nor production Rust/Bend correspondence. It does not close
#162. Desktop/editor input did not run as part of this fixture.
