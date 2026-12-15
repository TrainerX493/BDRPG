# Preview wall elevation guides: replay

`worker-gates.txt` records the original stock checks and local artifact hashes. The focused scene checks below cover ten true intervals on the same wall face (five per half level) at 250 and 300 mm per level (25 and 30 mm per interval), both floor finishes, signed alignment around wall joins, distance fade, and unmodified door/riser shading. The original tests-only baseline failed the four intended guide checks; the isolated-material check passed.

## Paired scene timings

Use the repository's pinned Rust (1.100.1), Python 3, the locked dependencies already cached, and the usual Linux desktop build prerequisites. Run serially with two Cargo jobs, offline, in a 6 GiB/no-swap user scope (on systemd, `systemd-run --user --scope -p MemoryMax=6G -p MemorySwapMax=0 -- bash`). From a local repo containing both commits, set `packet` to the directory holding this README, `bench.rs`, and `build-bench.py`. All outputs go into a fresh scratch directory; keep the evidence files untouched.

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

base=91d12a0217898f2710446dbd1b4d843e280fb570
candidate=d064a1825090c1b3eb5cd86c23d63fb81681e126
git -C "$repo" worktree add --detach "$run/before" "$base"
git -C "$repo" worktree add --detach "$run/after" "$candidate"
test "$(git -C "$run/before" rev-parse HEAD^{tree})" = c9a87e0380bdc17ca0a7b3766581b9066b4ddcb4
test "$(git -C "$run/after" rev-parse HEAD^{tree})" = 9cce3105e67e0cc5b9e71b9c8c76976f453b2980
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
        for mode in close distant; do
            printf '%s %s ' "$pass" "$side"
            "$run/bench-$side/run" "$mode"
        done
    done
done >"$run/paired-render-timings.txt"
```

The helper compiles copies of the **unmodified** scene and its wall geometry module against each clean build's own dependencies. Each probe renders 33 synthetic wall sections at 768×432; it does six warmup renders and then records 21 timed renders with the same small eye-height variations before and after. To compare with the supplied raw timings, pool the three `raw_us` arrays per build and distance (63 samples each) and take the median and range:

```bash
python3 - "$run/paired-render-timings.txt" <<'PY'
import ast, re, statistics, sys
from collections import defaultdict
from pathlib import Path
groups = defaultdict(list)
for line in Path(sys.argv[1]).read_text().splitlines():
    _, side, mode, _ = line.split(maxsplit=3)
    groups[mode, side].extend(ast.literal_eval(re.search(r"raw_us=(\[[^\]]+\])", line)[1]))
for (mode, side), samples in sorted(groups.items()):
    assert len(samples) == 63
    print(mode, side, statistics.median(samples), min(samples), max(samples))
PY
```

Original pooled medians: close (2.525 m) 9,121→9,444 µs; distant (16 m) 2,226→2,096 µs. Compare measurements rather than expecting identical timings or executable hashes. This times CPU scene rendering, not map compilation, a live window, or end-to-end input latency.

## Focused behavior and negative controls

From the clean `after` worktree in the same scope, run:

```bash
cd "$run/after"
cargo test --manifest-path desktop/Cargo.toml --locked --offline 'preview::scene::tests::'
```

Expect 20 passes on this commit. For each row below, change exactly one occurrence in the production code in `desktop/src/preview/scene.rs`. Back up the original file outside the checkout; restore it after each row. The contact row's `\n` means a newline followed by the existing indentation.

| # | Replace | With | Test suffix |
|---|---|---|---|
| 1 | `const TENTHS_PER_LEVEL: f64 = 10.0;` | `const TENTHS_PER_LEVEL: f64 = 1.0;` | `close_wall_guides_count_five_intervals_per_half_level` |
| 2 | `let tenths_per_meter = TENTHS_PER_LEVEL / elevation;` | `let tenths_per_meter = 40.0 + elevation * 0.0;` | `close_wall_guides_count_five_intervals_per_half_level` |
| 3 | `guides.shade(face, world_y)` | `guides.shade(face, world_y - block.min[1])` | `adjacent_authored_and_generated_walls_share_signed_guide_phase` |
| 4 | `contact.bounds,\n                    Material::Wall(EXTERIOR),` | `contact.bounds,\n                    Material::Other(EXTERIOR),` | `generated_wall_contact_and_wall_above_use_the_same_guides` |
| 5 | `major: 0.48 * fade(pixels_per_tenth * TENTHS_PER_LEVEL)` | `major: 0.48 * fade(pixels_per_tenth)` | `wall_guide_fade_loses_minors_before_majors_without_adding_lines` |
| 6 | `minor: 0.25 * fade(pixels_per_tenth)` | `minor: 0.25` | `wall_guide_fade_loses_minors_before_majors_without_adding_lines` |
| 7 | `Material::Other(color) => (color, false),` | `Material::Other(color) => (color, true),` | `wall_guides_do_not_shade_door_jambs_or_either_kind_of_riser` |

For each mutation, set `suffix` to that row's test, then run:

```bash
rc=0
cargo test --manifest-path desktop/Cargo.toml --locked --offline \
    "preview::scene::tests::$suffix" -- --exact || rc=$?
printf 'Exit: %s\n' "$rc"
```

An intended negative exits 101 after **the named test fails** (0 passed, 1 failed). A compiler error or unmatched filter does not count. Restore the original after each mutation; finish with clean `git status --porcelain` and the same 20-pass scene command.
