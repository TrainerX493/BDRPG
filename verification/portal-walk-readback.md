# One Portal → Walk correspondence witness (#162)

This opt-in test reuses the three-floor Rust fixture in
[`tests/portal_then_walk.rs`](../tests/portal_then_walk.rs) (#237) and the
signed model's existing `witnesses.authored()` snapshot (#246). It reads the
fixture from the authored Rust Dungeon before compilation. Its projection
carries the three typed tile IDs, signed grid axes biased by 2³¹, integer
level labels, authored directed Portal and explicitly clear shared edge.
Level labels represent equality, not metric height. The original Rust test
still independently checks the units and standing positions.

The separate Bend adapter refuses a mismatched input projection before
running the subject. It emits ordered rows from the subject and independent
reference; both must match. A single compiled Rust Preview checks the
selected link in the actual `try_follow` callback and reads `current()` after
each follow. Each row compares the outcome, typed key, selected endpoints,
travel kind and committed tile. The test-only control keeps the successful
Walk and selected link but leaves the actor at the Portal landing; the same
comparison must reject it.

From the repository root, with the project's pinned Rust and Bend 2.0.40
available, set `BDRPG_BEND` to the Bend executable and `BEND_HOME` to its
installation directory. Match the executable and `bend2/base.bend` hashes to
the [PW1 toolchain inventory](portal-walk-162/TOOLCHAIN.sha256), then run:

```sh
CARGO_BUILD_JOBS=4 cargo test --locked --offline -p bdrpg --test portal_then_walk \
    -- --include-ignored --nocapture
```

Normal Rust runs still exercise the original test and skip the external
Bend invocation. This is one positive kernel/model correspondence witness,
not a proof replay, editor or Sway check, or coverage of other fixtures,
absent IDs, blocked passage, or runtime permission policy. The signed PW1
package and CI are unchanged.
