# SC-1 · Smooth inside-wall raster edge

Implementation replay, not independent sign-off. The single local correction is `94b4614e8b982172823cf9a235ef616fba1ec297`, tree `c386fff386ae6adab4e5f6430029cd280948fdd6`, directly over `5679293a65d02e9c6f0bb827dcc42a39bdfb783e`. Only `desktop/src/preview/scene.rs` changed; SHA-256 `46419d0ac9f4ad6a823b7a73d6dbb7eeafd4f4099ed09088bdc783cd26da897f`.

## Observations

- The focused regression against the parent plus only `test.patch` failed on exactly three floor-colored pixels at the inside wall edge. See `red.txt`. The mirror at (307,343), the neighboring rows and the next floor samples passed. The analytical coordinates and pre-fix predictions are in `diagnosis.md`.
- The corrected source passed all 15 release scene tests, including exterior, underside, flight, opening, stack and crest controls. See `green.txt`. Focused rustfmt and desktop test Clippy with warnings denied exited 0. The tested diff matched the committed diff byte for byte. The checkout was clean before and after the oracle run; the commit diff passed Git's whitespace check.
- The immutable R1c oracle source `scene.rs.txt` (SHA-256 `10856e803672497ebd007dc6521e232e5a6658d9459679d22faf6800c50df1dc`) ran on this exact commit using `replay-sc1.sh`, not the archived shell receipt. All 12 files under the original R1c manifest (SHA-256 `31a621cb7d0a9177ed699fe9e9994d9cb867c00980b831ad210668b3e2ef9890`) verified both before and after. No archived file was edited.
- Across 552 synthetic views, the shared-edge count fell from 32 to 0. All other classifications matched the archived run: 39,256,212 wall and 3,266,579 floor samples, 30,850 samples in the former notch regions, 290 one-channel-unit rounding differences near the signed limits, 0 other discrepancies. The oracle additionally passed 720 low-angle checks, six authored opening/door/wall controls and twelve underpass walks. See `oracle.txt`. Four unused desktop dependency warnings belong to the standalone probe manifest, not the application build.

## Why only the shared row changes

A visible contact is a zero-thickness vertical face, so the ray enters and exits it at a single positive depth D. In that case the per-column projected span starts at ceil((height−1)/2 + focal × (−high / D)), clipped to the image. No pixel center above that projected edge is in the loop. The wall's lower span end is exclusive when viewed from above. Rechecking the contact's top by reconstructing the hit height can reject a sample at the very row allocated to that face. The correction uses the existing span for that edge and keeps the independent test against the sloping floor. It does not move the edge or enlarge the span. The depth test, exterior and below-surface culling, geometry, collisions, authored walls and ordinary rasterizer are unchanged. The checks are finite samples, not a general floating-point or formal guarantee.

## Reproduction

Use separate clean, detached parent and correction checkouts. Keep this folder outside them as `$P` with a writable sibling named `run`. Use the project toolchain first in PATH, offline, two build jobs, CARGO_PROFILE_DEV_DEBUG=0. Run each build or test separately under `systemd-run --user --scope --quiet -p MemoryMax=6G -p MemorySwapMax=0 --`. Do not run native windows.

In the disposable parent checkout, apply only the test diff and expect exit 101:

    git apply "$P/test.patch"
    cargo test --release --manifest-path desktop/Cargo.toml --locked --offline preview::scene::tests::both_inside_walls_cover_the_join_with_the_smooth_finish -- --exact --nocapture

In the correction checkout:

    cargo test --release --manifest-path desktop/Cargo.toml --locked --offline preview::scene::tests:: -- --nocapture
    rustfmt --edition 2021 --check desktop/src/preview/scene.rs
    cargo clippy --manifest-path desktop/Cargo.toml --locked --offline --tests -- -D warnings
    bash "$P/replay-sc1.sh"

The replay checks the parent, detached SHA, tree, one-file scope, clean state, oracle digest, copied renderer modules and counters. This receipt covers only the stated renderer tests and analytical replay. No native capture, pointer input, full-suite, hosted or independent reinspection result is claimed.
