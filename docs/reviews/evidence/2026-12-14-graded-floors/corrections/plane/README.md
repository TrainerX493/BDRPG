# Graded floor R2 kernel: continuous plane

Synthetic and local only. R2 baseline: 4e086fcdaf5db8daab5d50e5c378ea239950c43e.
R2 kernel: d597d387a9a68be8dcf57e33a3f47bd49a32d461;
tree 21a3d0f7815dc860a66f777f4d89c175fe3e1322. The earlier R1 wedge
fixture and its probes are separate, unchanged, and not R2 acceptance.

## Geometry and oracle

The default 0, 0.6, 1.2 stations are 0, 150, 300 mm at centers 2,000 mm
apart. Equal pitch surfaces form one plane across both links. Only its
real ends retain flat halves. Each input stops on its real source or
target Tile Space. A square 500 mm body tangent to a plane rests on its
uphill edge, so its base at those centers is 18.75, 168.75, 300 mm.
The eye remains 1,650 mm above that base. Head clearance follows the
same exact body sweep for going forward or reversing; turning uses a
fixed-axis body and does not change the standing point. Rendering
receives this actual plane, not a skin hiding a different surface.

Keep the old authored records, IDs, checkbox and graph. The flat
slab is removed **only** on the halves physically replaced. A plate
touches the body only for strict positive plan overlap and when the
foot is below the highest plane point and head above the lowest there.
An underpass below the thin plate is still air. A side seam can be a
real step; preserve the old link but enforce the limit on actual support
height difference. Local exact-Y denominators are at most 200,000
(2 × cell mm), with old stair Y / 1024 or less. With integral X/Z in the
existing even subdivisions, signed deltas below 2^65 and rise below 2^20,
even a full-range incline margin is below 2^103. Gates are separate from
physical collision. No epsilon, snapped coordinates or global legacy
solver switch.

The new continuous slope changes the witness geometries:
- **K1**: A roof extending to 1,500 mm over a 2,000 mm cell still
  overlaps the 500 mm body until its leading edge is at 2,000 mm.
  When 6 ticks are 150.6 mm, its support is exactly 75.3 mm. Body
  heights 2007/2008/2009 under the 2,083.3 mm roof are clear/clear/blocked.
  Other controls require positive penetration of just 4,925/65,554,761
  mm and distinguish first entries 2,003/139,775,490 mm apart. At exact
  ties retain the established solid rank; test reflections, reversal,
  negative levels and both signed coordinate limits.
- **K2**: Keep old flight landing/sweeps independent of profile. Test
  both removed old flat patches and new inclined patches. A 125 mm
  first tread can clear the new plane before its second lift yet hit the
  authored 150 mm flat patch that would be removed. Such a Smooth
  choice stays dormant, leaving the old refusal intact. The inverse
  overhead case uses new numeric thresholds: +7 blocks the Smooth body,
  and +8 and +9 clear, all with the old flight and real ramp retained.
  This is because body support before the second stair lift is at most
  62.5 mm, no longer the old steep wedge.
- The 1:1 cap applies to the true center-to-center run, still subject
  to the usual step allowance; a 150 mm rise on a 150 mm cell with
  a 60 mm body is legal, and the 149 mm control remains stepped.

These checks are software evidence, not a new signed law, clearance
claim for unrelated maps, review result, or native/renderer test.

## Replay

Use pinned Rust 1.100.1, cached dependencies, one job group in a 6 GiB
scope without swap, and an isolated checkout with no owner data. For
example:

    cargo test --locked --offline --lib --test graded_planes --test graded_contacts --test graded_floors --test traversal --test bridge_route
    cargo clippy --locked --offline --lib --test graded_planes --test graded_contacts --test graded_floors -- -D warnings
    python3 -B bounds.py

The implementation run passed all 89 focused tests (29 library, 7
plane, 8 contact, 11 grade, 30 traversal, 4 bridge) plus focused Clippy.
The three initial R2 probes failed as intended on baseline (true planar
travel, correct rear/side support, exact roof fit), not at compile time.

The optional **synthetic replay controls** supplied beside this README
are independent of the existing public unit-test count:
- Build the clean pinned library with ordinary offline Cargo, then link
  extra_cases.rs using the pinned rustc with the test harness and the
  BDRPG .rlib from that build. Select its exact compiler-artifact output
  with Cargo's --message-format=json, not a filename from a different
  build. Add each target/debug/build/*/*/out via -L dependency= if using
  this repository's custom target layout. This tests the 250 vs 251 mm actual side step in both
  directions, a longer continuous run with one real break in pitch, and
  a clearance-checked one-way portal with no reverse.
- Run python3 -B mutations.py DISPOSABLE_CHECKOUT against a clean
  disposable tree named review-grade-plane-mutants on the exact R2 SHA,
  in the same serial capped scope. It requires each named behavior test
  to fail, rejects compile errors as evidence, restores exact inputs,
  then repeats both focused suites. Do not mutate the released candidate.

The clean external controls passed all three cases. The mutation run in
the disposable tree caught eight expected named behavior failures and
restored all seven plane plus eight contact tests. Read focused-summary.txt,
extra-cases.txt, bounds.txt, and mutations-portable.txt. source.sha256
pins the seven reviewed source/test files relative to the checkout;
SHA256SUMS pins the shareable packet. Old R1 probes should not be
presented as unchanged oracle matches for the new geometry.
