# A flat corner on the current four-way grid (#162)

Three authored flat tiles form an L in this fixture on the present four-way
grid. They use 2 m cells at −0.75 m and no generated exterior walls. The test
expects the four directed Walk links across the two shared edges and clear
traversal verdicts for those four links.

For this fixture a direct request between the diagonally touching endpoint
tiles returns `MissingLink`, without moving the Preview or calling its
movement callback. The same Preview then completes the two cardinal walks
through the corner. Each route has independently calculated first and last
foot positions, and each arrival has the expected tile ID and unobstructed
standing center.

This is a regression for these authored cells in today's four-way layout,
not a permanent prohibition on diagonal or angled links. It deliberately
says nothing about layouts with authored angles or future grid modes.

## Review and verification

- Common local base `cb0ad31113676a1b61f48cdd72bab0b038223bb5`.
- The author's original fixture passed the exact locked/offline test
  (**1 passed, 3 filtered**). Following owner clarification, the test name
  and comment changed to specify the present four-way fixture. No fixture
  data or assertion changed.
- The independent Max reviewer ran the renamed exact test on
  `664880d772f3539898bc2125bac7478c98e8efb3` (**1 passed, 3 filtered**);
  R1: **PASS**.
- Selector: `cargo test --locked --offline -p bdrpg --test flat_walk_support four_way_flat_corner_requires_two_walks -- --exact`.

This bounded topology-to-movement run does not verify input routing, continuous
movement, graded floors, native rendering or correspondence with a Bend law.
No production code or formal declaration changed.

## Integration baseline

The integration baseline for this fixture advanced to master
`f3455230b69d57edd3d137213ffa87d5ee14697b` after #189's independent
mixed-history regression merged. The local receipts above identify their
actual test base. The baseline update changes neither the tested navigation
fixture nor the scope of today's four-way grid.
