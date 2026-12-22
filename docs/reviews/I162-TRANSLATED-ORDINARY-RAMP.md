# #162 translated ordinary ramp round-trip

**Independent Max review: PASS.** The focused test independently passed
and a separate disposable implementation mutation failed at the
intended coordinate assertion. This is a bounded Rust observation,
not a new Bend law or proof of general correspondence.

## What the test checks

[The fixture](../../tests/translated_ordinary_ramp.rs) authors floor
11 at (-3, 2), -250 mm, and floor 37 at (-4, 2), +500 mm.
It starts below zero and rises westward, with 2,000 mm cells, a
500 mm wide body and no walls, roof or authored transition.
From this geometry the half-footprint extends 250 mm uphill: the
start is (-5, -0.15625, 5) metres, the profile reaches the top at
(-6.75, 0.5, 5), and arrival is at (-7, 0.5, 5). The negative
coordinates and fractional start support are compared exactly.

Both public route point lists, standing at each endpoint, and actual
commits 11 → 37 → 11 on one Preview are asserted. Existing
[#111 coverage](https://github.com/TrainerX493/BDRPG/pull/111) includes
translated/reversed contact and origin-based support. This adds one
explicit combination of translated, mirrored and exact ordinary ramp
support and round-trip commits, not another side-landing or roof test.
There are no saved-map, editor, general geometry or universal Rust claims.

## Independent evidence

- Tested base `f559bf6139a4161a3290274eb8ab98694f8ec2ba`, staged
  test-only tree `286368531eb65d13432b6af2a1568e77d5738f82`, recorded
  full-index patch SHA-256 `ae43d1c90701b01ab447b764fe52477e16f8a095a3cd92786562053faa3ec269`
  and test SHA-256
  `dab54d7fac7ca909b399760eb9489c02bf43ce05d3febc68c614f35748ce9bcd`.
- Workspace formatting passed. The author and fresh independent reviewer
  used pinned offline Rust 1.100.1, four jobs, 6 GiB and no swap.
  Both ran the exact selector below independently: one test passed
  each (6.299 s and 6.334 s wall time, respectively).
- The independent control used a separate target, the same test bytes
  and a private implementation mutation losing the negative sign of an
  intermediate returned profile point. It compiled, then failed with
  status 101 at the exact outbound route comparison (observed
  +6.75 m rather than -6.75 m). It did not fail from a missing link.
  The author's earlier observation-only control also failed at the
  intended assertion; it is not counted as an implementation fault.
- Independent stock receipt SHA-256
  `85d09a45747fbaf545a1e45ebbb988d36452ab7f5dd80fc82e0e01ce08dbb9c8`;
  control receipt
  `92ec93c7fcad149c306cb4fca50c2f60e0c662cfe6912ea1d9aa09318aae7d00`.
  No guard or memory limit was exceeded. No editor or full suite ran
  locally. No mutation is part of this patch.

```sh
cargo test --locked --offline --test translated_ordinary_ramp translated_west_ramp_preserves_exact_support_in_both_directions -- --exact
```

Issue #162 remains open.
