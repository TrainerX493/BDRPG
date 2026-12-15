# Wall-guide physical sampling: R1b replay

WG-1 correction: `e012ab0703530190d90fae89764b317cae8a0956` (tree `8834f944eb74616defc281602ee62c6ab0668ace`). The failing wall-guide release was `d064a1825090c1b3eb5cd86c23d63fb81681e126`. The comparison baseline for the renderer timing is the unchanged pre-feature build `91d12a0217898f2710446dbd1b4d843e280fb570`. `worker-gates.txt` records stock commands, status, and artifact hashes. Native captures and their readouts are separate.

The stock texture raster, paint rectangle, material scope, and texture filter are unchanged. The guides account for the coarser of actual painted physical pixels and the texture. For an oblique vertical face, across-pixel change in its ray's normal component changes its apparent world height. If `k` is the fractional change at a horizontal half-pixel and `d` is forward depth, a conservative bound on the full sample's world-height span is `(d*qy/f + 2*k*abs(y-eye_y))/(1-k)`. Here `qy` is texture texels per effective vertical sample and `f` is focal length in texture texels. A vanishing direction inside the sample (`k ≥ 1`) suppresses both guide tiers. The minor and whole-unit pitches fade independently. This is a render filter; it does not change world-zero phase, collision, saves or travel.

## Paired CPU scene timing

Use pinned Rust 1.100.1, Python 3.9+, cached locked dependencies and ordinary Linux desktop build prerequisites. Use two Cargo jobs in one offline 6 GiB/no-swap user scope (on systemd: `systemd-run --user --scope -p MemoryMax=6G -p MemorySwapMax=0 -- bash`). Run from a repository containing both commit pins and point `packet` to the files next to this README. Use a fresh scratch directory without modifying the source or previous evidence.

```bash
set -euo pipefail
repo=$(git rev-parse --show-toplevel)
packet=/absolute/path/to/evidence
run=$(mktemp -d)
printf 'Replay directory: %s\n' "$run"

unset CARGO_TARGET_DIR RUSTFLAGS CARGO_ENCODED_RUSTFLAGS CARGO_BUILD_TARGET
unset RUSTC RUSTC_WRAPPER RUSTC_WORKSPACE_WRAPPER
export CARGO_BUILD_JOBS=2 CARGO_NET_OFFLINE=true CARGO_INCREMENTAL=0
export CARGO_PROFILE_DEV_DEBUG=0 LC_ALL=C TZ=UTC

git -C "$repo" worktree add --detach "$run/before" 91d12a0217898f2710446dbd1b4d843e280fb570
git -C "$repo" worktree add --detach "$run/after" e012ab0703530190d90fae89764b317cae8a0956
test "$(git -C "$run/before" rev-parse 'HEAD^{tree}')" = c9a87e0380bdc17ca0a7b3766581b9066b4ddcb4
test "$(git -C "$run/after" rev-parse 'HEAD^{tree}')" = 8834f944eb74616defc281602ee62c6ab0668ace
cp "$packet/bench.rs" "$run/bench.rs"
for side in before after; do
    test -z "$(git -C "$run/$side" status --porcelain)"
    (cd "$run/$side" && cargo build --manifest-path desktop/Cargo.toml \
        --release --locked --offline --message-format=json) >"$run/$side.json"
    python3 "$packet/build-bench.py" "$run" "$run/$side" "$run/$side.json" "$side"
    test -z "$(git -C "$run/$side" status --porcelain)"
done

for pass in 1 2 3; do
    order=(before after)
    if [ "$pass" = 2 ]; then order=(after before); fi
    for side in "${order[@]}"; do
        for mode in close distant dock oblique; do
            printf '%s %s ' "$pass" "$side"
            "$run/bench-$side/run" "$mode"
        done
    done
done >"$run/paired-render-timings.txt"
```

The helper compiles unchanged renderer files against each checkout's own release dependencies. Read the raw arrays in `paired-render-timings.txt`; pool the three `raw_us` arrays per build and case (63 samples) for the median and range. Both sides render 768×432 textures, with the same six warmups, 21 timed renders, map, camera and small eye shifts. Cases: head-on 33-section wall at 2.525 m and 16 m, the wall at 3.900 m planned for a 393×221 display, and a generated 750 mm smooth corridor off axis. The old renderer doesn't receive a display budget; the corrected renderer renders the 3.900 m case for the 393×221 budget. No GPU resampling, window, map compilation, or live input is measured. Do not expect byte-reproducible releases or identical timings across machines.

## Focused behavior

From clean `after` run `cargo test --manifest-path desktop/Cargo.toml --locked --offline 'preview::'` (69 passes). The five focused checks test actual texture colors at 393 vs 768 physical pixels, both guide tiers, the capped texture update at unchanged pose, both mirror directions on each cardinal normal, and resolved and unresolved parts of a single wall in one frame. The unchanged close 5+5 and wall/contact, non-wall and travel checks remain green.

To reproduce negative controls, make one row's substitutions in the indicated production file (relative to `desktop/src/`), then run `cargo test --manifest-path desktop/Cargo.toml --locked --offline -- --exact FULL_TEST_NAME`. Pass both names after `--exact` for rows naming two tests. All test names have a `preview::` prefix; the two oblique tests are in `preview::scene::tests::`. Restore the original bytes after each row. Expect exit 101 from the specified failing assertions, not a compiler error or unmatched filter.

| Behavior removed | Exact substitution | Test suffixes |
|---|---|---|
| Use of final pixels | In `preview/scene.rs`, `samples[axis].clamp(1, size[axis])` → `samples[axis].min(size[axis]).max(size[axis])`. | `the_dock_fades_unresolved_minors_at_the_painted_size`; `the_dock_also_fades_unresolved_whole_guides_at_the_painted_size` |
| Capped physical cache refresh | In `preview.rs`, `self.sampling != sampling` → `self.sampling.raster != sampling.raster`. | `the_capped_dock_refreshes_for_physical_pixels_not_just_texture_size_or_pose` |
| Horizontal/perspective footprint | In `preview/scene.rs`, `normal_right * texels_per_pixel[0] / (2. * focal)` → `normal_right * texels_per_pixel[0] * 0. / (2. * focal)`. | `oblique_wall_guides_use_both_screen_axes_on_both_mirrors`; `oblique_wall_guides_resolve_on_the_near_region_without_false_far_lines` |
| Independent major tier | In `preview/scene.rs`, `major: 0.48 * fade(pixels_per_tenth * TENTHS_PER_LEVEL)` → `major: 0.48 * fade(pixels_per_tenth)`. | Both dock fade tests from row 1 |
| Source sample limit when enlarged | Delete the `from_fn` declaration containing `samples[axis].min(raster[axis])` in `preview.rs` and replace `samples[axis].clamp(1, size[axis])` with `samples[axis].max(1)` in `preview/scene.rs`. | `the_dock_fades_unresolved_minors_at_the_painted_size` |

Finish with the clean 69-pass command and empty `git status --porcelain`. The recorded tests-only baseline had 64 Preview passes and five intended assertion failures.
