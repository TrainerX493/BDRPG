# A crossing flight at exactly one body height

Compare clean `c66d7e71f19a80fd151ac28a070a5700e202758f` and `80fafbec08e880b4f72f9715ee6da8ad763b8e5b` on x86-64 Linux, Rust 1.100.1. Tests use public kernel APIs, synthetic flight geometry and debug builds, with two Cargo jobs and a 6 GiB memory limit, no swap. Run one process at a time. No editor or user project is needed.

## Replay

Set `kit` to this directory’s absolute path. From the root of a separate, disposable copy of **each** revision:

```sh
cp "$kit/crossing_stairs.rs" "$kit/crossing_verdicts.rs" tests/
cargo test -p bdrpg --test crossing_stairs --locked --offline -- --nocapture
cargo test --quiet -p bdrpg --test crossing_verdicts --locked --offline -- --nocapture
```

The first test fails on the original copy. Continue with the second command on both. At a gap of exactly 1800 mm the original assertion returned:

```text
assertion `left == right` failed: base 0, body 1800 mm
  left: Some(Blocked(StairTread(TransitionId(2))))
 right: Some(Stair)
```

The same fixture after the change returned:

```text
test crossing_stairs_clear_exactly_the_gap_between_their_first_treads ... ok
```

## Count incorrect verdicts

The second command emits the [before](before.csv) and [after](after.csv) rows, excluding the test runner’s own output. It checks permission calls and actor position against each physical verdict. It prints a separate `matches` column for the expected clearance, so it can report the entire original matrix instead of stopping at the first bad verdict. Count `false` rows by `body_mm`.

| Body height | Expected | Wrong before | Wrong after |
|---|---|---:|---:|
| 1799 mm | Pass, ask permission once and move | 0/80 | 0/80 |
| 1800 mm | Pass, ask permission once and move | 12/80 | 0/80 |
| 1801 mm | Block at tread 2 before permission, stay put | 0/80 | 0/80 |

Ten base elevations, two rises (700 and 1700 mm) and both directions on each flight give 80 cases at each height. The first treads rise by 700/3 or 1700/7 mm. Reversing a run changes its traversal direction, not which end is lowest. [Chart input](metrics.json) uses counts from one deterministic run per version, not a timing sample.

## Regression check

Use the unmodified candidate for `tools/verify.sh`. It passed 158 tests per profile and 39 Workshop checks. The integrated test runs both directions in the same world. In a fresh disposable copy per [mutation](mutations.json), replace the indicated source expression once (name, file, original, replacement, expected case), then run:

```sh
cargo test -p bdrpg --test traversal --locked --offline -- crossing_stairs_clear_exactly --nocapture
```

All three variants fail at 1800 mm. Subtracting body height after division fails at base 0, rise 7. Computing a translated lift in two floating-point operations fails at base 1, rise 7. Omitting the rounding that recovers the integer numerator fails at base 1, rise 17. These checks do not establish the ordering of all possible contacts or prove other collision arithmetic exact.
