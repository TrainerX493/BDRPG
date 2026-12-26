# Evidence for #360: a ramp never closes a step

Rust 1.100.1, Linux x86-64. Exploratory runs and pictures. The tests that guard the rule are in [graded_steps.rs](../../../../tests/graded_steps.rs).

## The owner's example

[readback.rs](readback.rs) makes four small maps and walks them with Preview's own rules in the kernel: [before](walk-before.txt) at `9588278`, [after](walk-after.txt) at `2ac3e75`. In a crate with `bdrpg = { path = "CHECKOUT" }`, run `create DIR`, then `read DIR`.

## Old against new on random maps

Both programs compile each map with the old kernel (`1390934`) and the new one, and work out contact in their own way. The old one must have another package name, such as `bdrpg-old`. Both kernels export the same C names, so link with `RUSTFLAGS="-C link-arg=-Wl,--allow-multiple-definition"`. Release build with debug assertions and overflow checks on.

| Program | Command | Result |
| --- | --- | --- |
| [author-probe.rs](author-probe.rs), dependencies `bdrpg` and `bdrpg-old` | `6000` | [18,000 maps](author-probe.txt): 47,186 ways opened, none newly blocked. Seeds are in the source |
| [reviewer-probe.rs](reviewer-probe.rs) from R1, dependencies named `new` and `old` | `0 20000 100`, `1 20000 101`, `2 20000 102` (kind of map, maps, seed) | [60,000 maps](reviewer-probe.txt), 1,479,752 ways: none newly blocked, and no verdict differs from its own answer |

These outputs are from a rerun on 2026-12-25 on `78674f62`, with only wording changed since. R1 reported 135,000 maps in all. The rest of its runs, and its ten faults, weren't kept, so those numbers are as it reported them.

## The wall tops

[Before](https://github.com/TrainerX493/BDRPG/blob/385e212ff9e929c4efe7a707f6ca4230f8b4a6d3/branch-ramps-keep-steps-open/before.png) and [after](https://github.com/TrainerX493/BDRPG/blob/385e212ff9e929c4efe7a707f6ca4230f8b4a6d3/branch-ramps-keep-steps-open/after.png) are drawn offscreen by Preview's own renderer, in a debug test build. They aren't a capture of the running editor. [wall-tops.rs.txt](wall-tops.rs.txt) has the map, camera and size. "After" is the code of `dde7af96` with that test added. "Before" is the same tree with `src/metrics.rs` and `src/navigation/profile.rs` from `1390934`. ImageMagick turned both into PNG.
