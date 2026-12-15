# Outliner Find by ID: R2d implementation replay

Implementation checks only. The fixtures are synthetic and the probes are headless. This record is not a native capture or an independent review verdict.

| Role | Commit | Tree |
|---|---|---|
| RED: search integrated before the fix | `f3e7440704633457519941d8b7ed120580c52d90` | `5d9a3ae2649a06004a5c49723e7475c34f2e94e8` |
| GREEN: corrected source | `04afbf5800e8213d22d9a7275468501c2b81dc61` | `802ff1a764b4974302ba61cc4c982469faebcf3f` |
| Stock comparison base: no Find field | `73e5bbe0662d4e1e230820d14bc85f2b4829ea5b` | `429d4f3b4c75095334ea305d7c14238c8e2be8ab` |

The correction is `98153754d899eb5904a85f7d90f96bfcb14436a0`. The next merge only brings in master documentation; GREEN then narrows two existing copy-dialog test selectors to the focused folder field since Find is also visible. No copy behavior or assertions changed.

## Reproduce RED and GREEN

From a checkout containing the evidence and both source objects; no fetch is required. Use Linux with the pinned Rust 1.100.1 toolchain, cached Cargo dependencies, Python 3.12+ and the [desktop build prerequisites](../../../../../development/WORKFLOW.md#developer-setup). The helper copies pinned source into fresh directories and leaves the checkout alone. It inserts the four Rust inputs byte-for-byte after checking their original SHA-256, with no changes to Cargo manifests. The recorded runs used equivalent isolated packages with a different package name and absolute dependency paths.

```bash
set -euo pipefail
repo=$(git rev-parse --show-toplevel)
evidence="$repo/docs/reviews/evidence/2026-12-15-outliner-id-search/r2d/implementation"
(cd "$evidence"; sha256sum -c SHA256SUMS)
scratch=$(mktemp -d)
export CARGO_NET_OFFLINE=true CARGO_BUILD_JOBS=2 CARGO_PROFILE_DEV_DEBUG=0 TMPDIR=/tmp
unset CARGO_TARGET_DIR RUSTFLAGS BDRPG_REMOTE BRP_EXTRAS_PORT
p=workspace::inventory::tests::
prepare() { python3 -I "$evidence/prepare.py" "$1" "$repo" "$scratch/$2"; }
restore() { python3 -I "$evidence/prepare.py" --restore "$1"; }
test_copy() (
  local name=$1; shift
  cd "$scratch/$name/source"
  CARGO_TARGET_DIR="$scratch/target" cargo test --manifest-path desktop/Cargo.toml \
    --locked --offline -- --test-threads=1 --nocapture "$@"
)
prepare red red
status=0
test_copy red "$p" >"$scratch/red.log" 2>&1 || status=$?
test "$status" = 101
grep -E 'stock split(-held)?:|change=(map|leave|clear) |test result:' "$scratch/red.log"
prepare red-timing red-timing
test_copy red-timing --exact "${p}extra91_pass_measurement" >"$scratch/red-timing.log" 2>&1
prepare green green
test_copy green "${p}probe91::" "${p}extra91_" >"$scratch/green.log" 2>&1
grep -E 'stock split(-held)?:|change=(map|leave|clear) |test result:' "$scratch/green.log"
```

**Route:** `r2c_split` builds a 50-tile Archive, selects Tile Space #2, then sends a primary down to Find. In the next batch it finishes the first click, starts the second and types `1`. The second release is either in that batch or its own batch. The next digit is `2`. At both 1× and 1.5×, RED reports `21` (complete second click) or `2` (held release); GREEN shows `1` after release and `12` after the next digit with only Tile Space #12 in the list. Tile Space #2 remains selected; Floor, Inspect, revision and saved bytes are unchanged. `r2c_previous_search` logs RED restoring `12` with Ctrl+Z after changing maps or reopening the Outliner; GREEN stays empty in both cases, but Ctrl+Z after clearing the same field restores `12`.

RED: 29/30 (one deliberate `r2c_split` failure). GREEN: 16/16 (10 unchanged reviewer tests and six extras). The extras cover the held-click and idle matrix (16 cases), the forced one-layout-pass fallback (10 cases), normal editing and word selection, pasted `#0012`, no match for `999`, and the exact 0.6/Smooth uphill inspector. With the normal pass budget the release finishes before the frame is presented; the one-pass control requests a repaint and preserves order ahead of the next input to the field.

The original test-only snapshot produced 7/10 on RED: split order, typing before the next click, and undo isolation failed. It predates the final visible-glyph assertion. GREEN has 23/23 inventory tests in the stock suite.

```bash
prepare red-stock red-tests
restore tests-only.patch | (cd "$scratch/red-tests/source"; git apply -)
status=0
test_copy red-tests "${p}find_" >"$scratch/red-tests.log" 2>&1 || status=$?
test "$status" = 101
grep -F "7 passed; 3 failed" "$scratch/red-tests.log"
```

## Legibility and timing

At 1280×720 and 1366×768, both themes and both scales, the hint, entered `#0012`, and entered `999` fit the field and clip with the 1-point measurement tolerance, focused and unfocused (48 cases). Ratios below are calculated from egui shape and background colors, not inferred from a native capture. The RED reviewer hint test already had the same ratios. R2d fixes the moment of the first glyph: the first insertion and its results are now visible together.

| Theme | Hint | Entered text |
|---|---:|---:|
| Dark | 5.888:1 | 9.549:1 |
| Light | 8.063:1 | 11.031:1 |

`extra91_pass_measurement`: 16,384 synthetic floors, debug `egui_kittest`, 11 samples per case after one excluded warmup. Medians in µs, RED → GREEN. First frame = `h.step()`; through idle = the same step plus `h.run()`. The replay logs one `metric` line per sample. These are CPU wall times, not native, GPU or input-to-display latency. With a click and both digits in one batch, RED's quicker first frame still shows an empty query; GREEN uses two layout passes and shows `12`. Already-focused typing stays at one layout pass on both sides. This compares the two Find implementations, not the stock base without Find.

| Input | Scale | First frame, µs | Through idle, µs |
|---|---:|---:|---:|
| Already focused | 1× | 4667 → 4550 | 9830 → 9622 |
| Already focused | 1.5× | 4615 → 4673 | 9819 → 9747 |
| Click and digits in one batch | 1× | 2959 → 6986 | 12736 → 12099 |
| Click and digits in one batch | 1.5× | 2945 → 7054 | 12721 → 12159 |

## Mutations

Each patch changes only Find, one at a time, in a fresh GREEN source copy. All eight were rejected by the named test at assertion time, not by compilation. The diffs preserve the exact recorded mutations.

```bash
prepare green-stock mutations
while read -r mutation test_name; do
  patch="mutations/$mutation.patch"
  restore "$patch" | (cd "$scratch/mutations/source"; git apply -)
  status=0
  test_copy mutations --exact "$p$test_name" >"$scratch/$mutation.log" 2>&1 || status=$?
  restore "$patch" | (cd "$scratch/mutations/source"; git apply -R -)
  test "$status" = 101
  grep -F "panicked at src/workspace/inventory.rs:" "$scratch/$mutation.log"
  grep -F "0 passed; 1 failed" "$scratch/$mutation.log"
done <<'MUTATIONS'
ownership find_keeps_both_digits_when_a_double_click_spans_input_batches
foreign find_does_not_steal_shortcuts_from_other_targets_or_before_its_press
release find_keeps_both_digits_when_a_double_click_spans_input_batches
caret find_keeps_both_digits_when_a_double_click_spans_input_batches
discard find_finishes_typing_before_the_next_click
fallback find_finishes_typing_before_the_next_click
hint find_finishes_typing_before_the_next_click
undo find_undo_restores_a_cleared_query_but_not_one_from_another_outliner
MUTATIONS
```

## Stock checks and hashes

On a separate clean checkout of GREEN, use the environment above, default features, and run serially (recorded in a 6 GiB memory scope, no swap). The picker probe needs a short `TMPDIR=/tmp`, `dbus-run-session` and PyGObject.

```bash
tools/verify.sh
cargo fmt --manifest-path desktop/Cargo.toml --all -- --check
cargo clippy --manifest-path desktop/Cargo.toml --all-targets --locked --offline -- -D warnings
cargo clippy --manifest-path desktop/Cargo.toml --all-targets --release --locked --offline -- -D warnings
cargo test --manifest-path desktop/Cargo.toml --locked --offline -- --test-threads=2
cargo build --manifest-path desktop/Cargo.toml --locked --offline --release
RUST_TEST_THREADS=2 tools/verify-desktop.sh
```

Passed: 240 workspace and 209 desktop tests **in each** profile, 24 workshop + 15 workshop UI, fmt, strict host/wasm/workspace and desktop Clippy, 12 raw-input cases and 11 isolated picker cases. Missing bus returned `Err` with `No such file or directory (os error 2)`. The stock portal failure and cancellation mutations both triggered the expected assertion and exit 1.

Both release builds used the `cargo build` line above on their exact clean pins, with their own embedded commit and `BDRPG_DIRTY=false`. These are recorded binary identities, not promises of byte-identical binaries across environments.

| Stock release | SHA-256 of `desktop/target/release/bdrpg-editor` |
|---|---|
| Base `73e5bbe` | `4bbfd41564ec7b3232a58670bf3e0b0934a10bfe4b9fc1dd7b7b29864d6e51b5` |
| GREEN `04afbf5` | `3b288dea66d45e63f756c3616b88e28818bd06ae220fa14f9565fa3cfdde23fc` |

`SHA256SUMS` pins the stored text. For normal patch hygiene only, the stored `r2c-split.rs` omits trailing spaces on lines 188 and 217; several diffs omit the single-space blank context prefix (including one final blank line). `prepare.py` restores these at the recorded positions and verifies SHA-256 before using any input. The restored reviewer source is `ee190bad3d8269eea58c0aba5467fdc5d7691e272bf1a94bfd9655b8fcf191fa` and is inserted without modifying any assertions.
