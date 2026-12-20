# Flat-floor out-and-back runtime check (#162)

The new regression keeps one production Preview alive while it walks from an
authored flat tile to its neighbour and back. Three independent, two-tile
fixtures cover east/west, south/north, and a translation across the Z origin.
They use 2,401 mm cells at −753 mm, no generated exterior walls and no special
links. The literal expected foot positions come from each authored cell's
midpoint, not from the compiled route.

For each of the six directed moves the test checks the ordered route endpoints,
the link observed by the public movement callback, the exact committed tile ID,
and a valid standing position at the destination. A fresh standing query checks
admissibility only; the traversing Preview is never reset for the return. This
adds an out-and-back and standing check to #186's wrong-origin regression.

## Review and verification

- Exact local test base: `9fea002cee9bf4ec36af0cddfa5e9def925ffdc8`; tested
  test-only tree: `bee41bba7624eefb06a452a6d08ac8a6e497646f`.
- Author and independent Max reviewer each ran the exact locked/offline
  test in a separate build: **1 passed, 2 filtered**. Independent R1: **PASS**,
  no findings. Only this test and the review note are in the PR.
- Selector: `cargo test --locked --offline -p bdrpg --test flat_walk_support ordinary_flat_walk_round_trip_reaches_each_standing_center -- --exact`.

This is finite production Rust evidence for these authored flat fixtures. It
does not check interior route geometry, continuous sweep inputs, native UI,
non-flat surfaces, general permission behavior or correspondence with a Bend law.
No production code or formal declaration changed.
