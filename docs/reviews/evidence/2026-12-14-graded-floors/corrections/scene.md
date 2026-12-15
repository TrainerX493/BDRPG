# Profile and image controls

The first release at `8927b57b` had two separate climbs on a 0 → 0.6 → 1.2 run with default dimensions. Each rise occupied 750 mm of a 2,000 mm span. The 1,250 mm flats introduced real changes of normal, not merely color seams. The generated wall crests also changed height by 150 mm at each grid face.

At `a8e6d2934ef06e13bc65f61f23af92f7be85ceb2`, use the locked default desktop build, capped as described in the integration notes:

    cargo test --manifest-path desktop/Cargo.toml --locked --offline preview::scene::tests -- --nocapture
    cargo clippy --manifest-path desktop/Cargo.toml --locked --offline --all-targets -- -D warnings

Before the change on `4e086fcd`, six stock controls passed while two new tests failed: a ray in the floor’s interior hit the wrong height, and a point inside the intended Stepped crest was still empty. After the change all 12 focused controls and strict Clippy passed. These controls use the actual scene geometry, not a profile drawn for comparison.

- For equal Smooth rises, test a single plane from z = 1 to −3 m. At z = 1, −1 and −3 m its heights are 0, 0.15 and 0.30 m. Retain true air underneath and no middle landing. For Stepped keep the horizontal floors and fronts.
- Along both generated side walls, the visual crest at those stations is 3.00, 3.15 and 3.30 m in both finishes. Probe both faces of each wall, above and below the line, not just the centers. The visual trim differs by up to 75 mm from a rectangular block top on this example. The underlying physical wall is unchanged. Check the original wall widths, bases, end joins and views approaching from both directions.
- Local stacks, openings and intersecting flights must retain their original walls. A flight in a different part of the map does not change this lane. No skirt was added below a wall. The normal-eye rays did not expose a daylight gap between the ramp and the wall base on this fixture.

These tests say nothing about arbitrary combinations of model dimensions or lighting. The real, matched captures and trace are separate checks.
