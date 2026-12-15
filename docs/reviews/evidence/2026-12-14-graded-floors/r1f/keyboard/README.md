# #111 UI-F1: keep pre-Tab keys out of Exterior walls

- Parent R1e: `25d7969a9f6edc0cfc75e5de2aaf2cff41c80c6d`, tree `d815a8d34cc42edcd510ea37ba3a256c17e18e36`.
- Keyboard correction: `59efb95473bef7a70bc66a147644c384e2b3f0ac`, tree `0a49063ed146c7f546b43f72c12bedda9c008d8f`, desktop `eac1a230100ebf09fac54202c9e7cb8f05ee7a24`.
- Only production change: `desktop/src/workspace/elevation.rs`. The other file, `desktop/src/workspace.rs`, adds three tests. SHA-256 of `git diff --binary --src-prefix=a/ --dst-prefix=b/ HEAD^ HEAD` at this pin: `fe41d4d9601a91c832a2d51942c112bc17fa4c74ecdf80e0e8c90e0628fb7f72`.

Egui chooses its navigation direction before drawing the field, then treats any pending Space or Enter as a click on the newly focused control. The focused spinner now separates the first navigation Tab and everything after it even with Enter or more Tabs in the update. A Space press before navigation is not a second action in addition to its text. The first submit ends editing; intervening key presses and text do not reach the next field. The original suffix is restored after the spinner. No second editor, new state, replacement cursor, global hook or rerouted navigation.

## Checks

- `focused.txt`: three regression tests failed before the production change (exit 101). Space then Tab changed the setting; Up then Enter then Tab and Up then Tab twice kept 31 ticks instead of 32. The first failing assertions were at 1×. The frozen R1e controls separately show the same bugs at both scales. On the corrected code, the original 26 focused cases plus all three new tests passed. These include drag, first map press, selection resizing, undo, neighboring text input, delayed reverse focus and the stock 64-frame tape test. Default desktop formatting and strict all-targets Clippy passed.
- `frozen.txt`: 10 replay tests. All 96 ordered cases and 160 typed cases passed. R1D remains at 238/246, with the same eight pointer-first mixed batches outside the keyboard claim. MORE is 162/162. OPEN and HOVER are unchanged observations. The 4,820 cursor, display and revision checks are not independent paints.
- `comparison.txt`: the same 17 keyboard packets, 272 observations each for direct egui and synthetic Bevy input, identical after removing the row label. The 68 workspace observations per method match expected height, settings and revision. All R1d field and integer comparisons are unchanged. The latter use the candidate Session and an older field, not an older native binary. Among 282 original ROW observations, 24 exploratory values changed and no asserted cases changed. See the R1e independent UI receipt for the original rows and sentinels.
- `supplement.txt`: 288 keyboard sequences (36 cases × 2 scales × grouped/split × direct/Bevy) from 3.1. There were 192 first Floor gestures, 40 first Contiguous Fill gestures on an enclosed center, and 56 invalid or cancelled sequences with no later press. All 232 valid sequences check the first ID, elevation, revision, Undo and Redo. Exactly the 48 sequences with activation following Tab toggle the focused setting. The 144 direct observations agree with their 144 Bevy counterparts. Ten separate same-update invalid/cancel controls leave the map intact. Eight text-to-text controls keep the suffix for the destination while stopping pre-navigation edits at the first submit.

The production Bevy frame-start and key conversion systems run in-process with synthetic WindowEvent messages, not a physical keyboard or a native session. A direct widget batch is a known event order, not evidence of physical arrival order between pointer and keyboard streams. The focused draft is settled before navigation. Egui still chooses one direction per update and defers reverse focus; a separate Enter can blur before the next Tab. No application-level replay to a previously drawn control. No native Tab, live IME, clipboard, other platform, optional feature, full suite, new proof, integrated view or storage claim. Independent reinspection required.

## Replay

Use separate clean, isolated checkouts at the parent for RED and the correction for GREEN. Run commands at their roots under the installed pinned Rust toolchain. Set P to this receipt, F to the archived R1e input folder and R to its independent-ui receipt. All three and the disposable output directory must be outside the checkouts. The prior R1d git object `73958d1ac9c7d2cc64c04b100cf22e28165a8de9` is needed for the comparison. The staging script copies the editor, rebinds only the local crate paths and package name, appends the controls and supplies the preview fixture. No edits to tracked application code for these probes.

```sh
export CARGO_BUILD_JOBS=2 CARGO_NET_OFFLINE=true CARGO_PROFILE_DEV_DEBUG=0
cap() { systemd-run --user --scope --quiet -p MemoryMax=6G -p MemorySwapMax=0 -- "$@"; }
printf '%s  %s\n' 7fbf2af5a8b81dec727a663a5f2aefc7805daf3b564894f421a172e46a158d5e "$F/SHA256SUMS" | sha256sum -c -
printf '%s  %s\n' ded438795cdb60b7bc05e774134b84746201e8335b63d51f1b3cba8b5761a836 "$R/SHA256SUMS" | sha256sum -c -

# Parent checkout only. Expect three real failures.
git apply --unidiff-zero "$P/tests-only.patch"
cap cargo test --manifest-path desktop/Cargo.toml --locked --offline -- \
  paint_elevation_tab_activates paint_elevation_tab_uses paint_elevation_tab_repeats \
  --test-threads 1 --nocapture

# Correction checkout only.
cap cargo test --manifest-path desktop/Cargo.toml --locked --offline -- \
  paint_elevation zoom_in_the_same_frame plane_camera_leaves_ordinary \
  --test-threads 1 --nocapture
cap cargo fmt --manifest-path desktop/Cargo.toml -- --check
cap cargo clippy --manifest-path desktop/Cargo.toml --all-targets --locked --offline -- -D warnings
OUT=$(mktemp -d)
cap python3 -I "$P/stage.py" "$F" "$R" "$OUT/checks"
probe() {
  CARGO_TARGET_DIR="$PWD/desktop/target" cap cargo test \
    --manifest-path "$OUT/checks/desktop/Cargo.toml" --locked --offline -- \
    "$@" --test-threads 1 --nocapture
}
probe review_r1c_ check_r1d_ indep_ workspace::tests::boundaries workspace::tests::adapter > "$OUT/frozen.log" 2>&1
python3 -I "$P/compare.py" "$R" "$OUT/frozen.log"
probe workspace::tests::r1f_
git diff --check
```

A = select all, Sp = Space, T = Tab, ST = Shift+Tab, U = Up. The first local frozen replay ran before the three supplemental probe functions were appended. Replaying them in one disposable package changes the filtered count, not the selected tests. Logs omit machine paths and trailing whitespace. Raw log hashes identify the local originals; timings, compilation paths and thread IDs need not match a different run.
