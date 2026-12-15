# Outliner Find: R2e implementation evidence

Headless editor tests on disposable synthetic maps. This is implementation evidence, not a native capture or an independent review.

| Role | Commit | Tree |
|---|---|---|
| RED: previously reviewed Find | `04afbf5800e8213d22d9a7275468501c2b81dc61` | `802ff1a764b4974302ba61cc4c982469faebcf3f` |
| GREEN: R2e | `63e97078aa9e416ff2c55d67b838dc15b0f68547` | `6c1b11bd09704832d984e34ae30336d56ba5ff06` |
| Stock comparison base (no Find) | `73e5bbe0662d4e1e230820d14bc85f2b4829ea5b` | `429d4f3b4c75095334ea305d7c14238c8e2be8ab` |

## What changed

- **Replace existing text:** egui's TextEdit applies keys before applying pointer selection. A redraw while the second press was held could insert into the old query before release, while the same keys without that redraw would replace the selected word. Find keeps its owned keys with the unresolved gesture and feeds them to TextEdit after egui chooses the word or caret. An abandoned or no-longer-clickable hold can release its keys to the original field if it still has focus. There is no added click timer. Empty-field input still appears while held, and normal repeated typing uses one layout.
- **Short Project pane:** the fixed header and wrapped status could leave no list viewport at the existing minimum. Find stays pinned; text that would leave less than a full row joins the virtual list's scroll area. Ordinary pane sizes retain the same order. Map List keeps its own existing sizing, and Outliner search does not move the divider or brushes.

R2e changes only `desktop/src/workspace/inventory.rs`. The two logical commits add 48 and 54 net production lines respectively. The Find-specific state avoids sending keys to editor shortcuts or replacing TextEdit's native caret, undo or focus handling. The compact viewport uses the actual end of the virtual rows as its scroll extent.

## Replay the two regressions

Use the pinned Linux toolchain, cached dependencies, Python 3.12+, and the [developer setup](../../../../../development/WORKFLOW.md#developer-setup). Run serially from the repository root containing both pins. The recorded runs used a 6 GiB scope with no swap and two build jobs. `prepare.py` uses local Git objects and writes to a fresh directory outside the checkout. It includes the unchanged new reviewer probe `replay.rs` (SHA-256 `7f41dee3e8eaa96ba4b056970bc016789d10d63e251df5d694cb57fba40c3990`).

```bash
set -euo pipefail
repo=$(git rev-parse --show-toplevel)
evidence="$repo/docs/reviews/evidence/2026-12-15-outliner-id-search/r2e/implementation"
(cd "$evidence"; sha256sum -c SHA256SUMS)
scratch=$(mktemp -d)
export CARGO_NET_OFFLINE=true CARGO_BUILD_JOBS=2 CARGO_PROFILE_DEV_DEBUG=0 TMPDIR=/tmp
unset RUSTFLAGS BDRPG_REMOTE BRP_EXTRAS_PORT
red=04afbf5800e8213d22d9a7275468501c2b81dc61
green=63e97078aa9e416ff2c55d67b838dc15b0f68547
p=workspace::inventory::tests::
prepare() { local mode=$1 name=$2; shift 2; python3 -I "$evidence/prepare.py" "$mode" "$repo" "$scratch/$name" "$@"; }
replay() (
  local name=$1 ref=$2; shift 2
  cd "$scratch/$name"
  FIND_REF="$ref" CARGO_TARGET_DIR="$scratch/target" cargo test --manifest-path desktop/Cargo.toml \
    --locked --offline -- --test-threads=1 --nocapture "$@"
)
prepare red red
status=0
replay red "$red" "${p}find_existing_word_is_replaced_once" "${p}find_compact_reaches_heading" \
  >"$scratch/red-tests.log" 2>&1 || status=$?
test "$status" = 101
grep -F "0 passed; 2 failed" "$scratch/red-tests.log"
replay red "$red" "${p}audit::" >"$scratch/red-review.log" 2>&1
prepare green green
replay green "$green" "${p}audit::" "${p}extra_r2e_" "${p}find_existing_word_is_replaced_once" \
  "${p}find_single_click_drag_and_cancel" "${p}find_compact_reaches_heading" >"$scratch/green.log" 2>&1
grep -E "replace |compact |test result:" "$scratch/"{red-review,green}.log
prepare timing-red timing-red
replay timing-red "$red" --exact "${p}extra91_pass_measurement" >"$scratch/timing-red.log" 2>&1
replay green "$green" --exact "${p}extra91_pass_measurement" >"$scratch/timing-green.log" 2>&1
```

**Replacement route:** select Tile Space #2, search `2`, wait a second, then double-click 5 points into Find. Type `1` while the second press is held; insert an idle update before release, then type `2`. Without idle RED reports `1 → 12`; with idle RED reports `12 → 122`, an actual wrong result if #122 exists. GREEN reports `1:[1] → 12:[12]` in all 12 reviewer traces. The separate focused test covers 26 schedules, caret start/middle/end, longer words, normal and forced single-pass layouts. In the forced single-pass fallback the release frame can still show the old query; the next pass applies the keys in order. Hold, drag, prior keys, navigation, focus loss, map switches and same-field Clear/undo were checked separately. Repeated tests also require Floor, Inspect, selection and revision to remain unchanged unless the user explicitly clicks a row or changes a map.

**Compact route:** drag Project down from 200 to 90 or 115 logical points at 1366×768. Search `12`, point near the bottom of Project and scroll 200 points. RED lost the visible rows before and after that scroll; filtering also expanded the divider. GREEN keeps 90 or 115 and the unchanged one-scroll reviewer route reaches `#12` at both 1× and 1.5×. The focused test reaches the heading one row above the result, then clicks the full result inside Project. Narrow-width controls exercise a 155-point left pane, a long caption, a wrapped true miss, Clear revealing the selection, and Map List matching its direct layout. A 16,384-tile compact list still exposes the last selected row after Clear, with 25 accessible button widgets in the whole workspace at either scale.

The exact-head campaign passed 24/24, including the 10 original R2c and six prior extra probes. The 48 Find shape/clip checks passed across both themes, both scales, 1280×720 and 1366×768, focused and unfocused. Color ratios: dark hint 5.888:1 and typed 9.549:1; light hint 8.063:1 and typed 11.031:1. The checks include pasted `#0012` and genuine miss `999`, selection, grades, and unchanged saved bytes. These ratios are for egui colors, not for native pixels.

## Negative controls

Each mutation was applied alone. All seven failed the named focused test with exit 101 and an assertion, not a compile failure.

```bash
while read -r mutation test_name; do
  prepare mutant "$mutation" --mutation "$mutation"
  status=0
  replay "$mutation" "$green" --exact "$p$test_name" >"$scratch/$mutation.log" 2>&1 || status=$?
  test "$status" = 101
  grep -F "panicked at src/workspace/inventory.rs:" "$scratch/$mutation.log"
  grep -F "0 passed; 1 failed" "$scratch/$mutation.log"
done <<'MUTATIONS'
idle find_existing_word_is_replaced_once_across_redraws
later-key find_existing_word_is_replaced_once_across_redraws
release find_existing_word_is_replaced_once_across_redraws
long-hold find_single_click_drag_and_cancel_keep_native_editing
pinned-caption find_compact_reaches_heading_and_result_without_expanding_project
pinned-note find_compact_reaches_heading_and_result_without_expanding_project
extra-extent find_compact_reaches_heading_and_result_without_expanding_project
MUTATIONS
```

## CPU timing

`extra91_pass_measurement` uses 16,384 synthetic floors, the debug egui harness and 11 samples after one warmup per case. The table pools the two repeats per pin (RED, GREEN, GREEN, RED; 22 samples per case and pin). Medians in µs. First frame is `h.step()`; through idle includes the following `h.run()`. Both builds show `12` on the first completed frame: one layout if already focused, two if the click and digits arrive together. This exercises an empty-field route; it is not a benchmark of the corrected nonempty gesture or native/GPU latency.

| Input | Scale | First frame RED → GREEN | Through idle RED → GREEN |
|---|---:|---:|---:|
| Already focused | 1× | 4454 → 4619.5 | 9504.5 → 9712.5 |
| Already focused | 1.5× | 4515.5 → 4649 | 9597.5 → 9788 |
| Click and digits in one batch | 1× | 6910.5 → 7071.5 | 11936.5 → 12172.5 |
| Click and digits in one batch | 1.5× | 6923 → 7140 | 11994.5 → 12294 |

The first full-campaign batch was more variable at 1.5×: the click-and-digits median was 7036 → 8550 µs for the first frame and 12199 → 14418 µs through idle. In the isolated repeats these medians were 6923 → 7140 and 11994.5 → 12294. These are wall times around the headless CPU work, not a speedup claim.

## Stock gates and release hashes

From the exact clean GREEN checkout, use default features and the replay's offline environment, but unset `CARGO_TARGET_DIR`. The picker needs a short `TMPDIR=/tmp`, `dbus-run-session` and PyGObject.

```bash
unset CARGO_TARGET_DIR
tools/verify.sh
cargo fmt --manifest-path desktop/Cargo.toml --all -- --check
cargo clippy --manifest-path desktop/Cargo.toml --all-targets --locked --offline -- -D warnings
cargo clippy --manifest-path desktop/Cargo.toml --all-targets --release --locked --offline -- -D warnings
cargo test --manifest-path desktop/Cargo.toml --locked --offline -- --test-threads=2
cargo build --manifest-path desktop/Cargo.toml --locked --offline --release
RUST_TEST_THREADS=2 tools/verify-desktop.sh
```

Passed: 240 workspace and 212 desktop tests per profile, workshop 24 + 15, fmt, strict workspace host/wasm and both desktop Clippys, 12 batched-input checks and 11 isolated picker cases. Missing bus returned `Err` with `No such file or directory (os error 2)`; both picker mutations were rejected at assertion with exit 1.

Both paired stock releases used the build command above, on their own clean commits with `BDRPG_DIRTY=false`. These are recorded executable identities, not promises of reproducible binary bytes on other machines.

| `desktop/target/release/bdrpg-editor` | SHA-256 |
|---|---|
| Stock base `73e5bbe` | `4bbfd41564ec7b3232a58670bf3e0b0934a10bfe4b9fc1dd7b7b29864d6e51b5` |
| GREEN `63e9707` | `3b7e6fcde0f3403cf96d50fdefa81e43c9a4a9002c51adbbe407b90e36a31ec4` |
