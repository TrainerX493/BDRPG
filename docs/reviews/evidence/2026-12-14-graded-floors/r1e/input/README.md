# BDRPG #111, UI-4 and UI-5

Base `73958d1ac9c7d2cc64c04b100cf22e28165a8de9`, tree `a9f3835f00066bd7c50b2553aaae4805c2b273a4`.
UI-4 `a404ce6bb74c1779d974c44c0da640f242d8b37b`, tree `c38c37d3cc24f17bc9e7ee01459962afcf5b6efc`.
UI-5 `25d7969a9f6edc0cfc75e5de2aaf2cff41c80c6d`, tree `d815a8d34cc42edcd510ea37ba3a256c17e18e36`.
Candidate desktop tree `c85fe51240985fc272cea4ac67f863910120a7e9`. SHA-256 of the tracked binary diff from base: `19ba04ed7cbd0125784145e44cc871176664d119471873121ca40c01c75bb1a7`.

## What changed

- UI-4 preserves each directed selection endpoint when formatting a nudge. Field edges stay at the edges; interior positions stay with the same place relative to the decimal. Automatic selection, reversed selections, a caret at either edge, and partial edits survive width changes. No new edit state or undo logic.
- UI-5 resolves the known focused prefix before Tab or Shift+Tab using the same cursor, text buffer, and undo state. Native egui still owns focus, and later events stay available to later controls. The single verified canvas press after Tab may use the new accepted height; an invalid draft does not author at the old height.
- Production changes only in `desktop/src/workspace/elevation.rs`. The other changes are tests and test instructions. No native runs, save or archive changes, schema changes, proof edits, or optional features. No claim about ambiguous mixed pointer and keyboard startup, repeated navigation or IME batches. Reverse Tab follows egui's native deferred focus; there is no application-level replay of a suffix into the preceding widget.

## Results

- UI-4 RED: all five new widget tests fail on the base. Fresh 0.0, Down, then 1 changes the paint height to 110 ticks instead of 10. A bare 3, select all, Up, then 6 gives 61 instead of 60. The end-caret, interior-caret and Fill tests also reproduce the defect.
- UI-4 GREEN: 21 focused tests. The cheap caret sweep uses the real nudge/format path for 241 starting ticks, both directions, and five directed ranges per case (2,410 checks), including the clamped endpoints. Strict default Clippy passed.
- UI-5 RED: all three new tests fail on the UI-4 pin. Up then Tab leaves 31 instead of 32; a valid replacement becomes 31 instead of 60; invalid replacement incorrectly uses the preceding valid draft instead of refusing. The first two corrections to the sibling harness were test-only: register the next text control's focus before its text layout, as egui itself does for DragValue, and query the focused TextInput instead of matching its TextRun child as well. The two initial post-patch failures and final pass are retained by digest.
- Final GREEN: 26 focused tests and strict default Clippy. The 64-sample legacy step/door/stair tape remains `8b5496b09c90c2335dd3ded26dd4116b9e1c2a89871a719f747fd7adc157ce85`. The same-frame map press, Escape, invalid input, undo/redo, and first Floor and Fill controls passed.
- Frozen R1c `ordered.rs`: 96/96; all observation rows byte-identical to the frozen independent run. Frozen R1c `input-controls.rs`: 160/160. Frozen R1d R1D: 238/246, up from 182. Former passing rows are byte-identical, 56 failures corrected, and the eight pointer-before-edit mixes are unchanged and outside this correction. The frozen MORE matrix: 162/162, up from 104, with the 104 prior matches byte-identical. OPEN: 24/24 observations unchanged. HOVER: 22/24 unchanged; the two frames with a settled initial focus now replace the signed value with 1.0, not 11.0.

The five case files contain the exact final sanitized rows. R1d dumps are observations, not just test exit statuses; inspect `agree` and the authored data. `focused.txt` records targeted outcomes. `raw-log-hashes.txt` binds the original retained tool transcripts, including both attempted sibling checks. The archival `widget.rs` omits one terminal blank line. Restore one LF in a separate replay directory as shown below; the other frozen test files are byte-exact.

## Replay (synthetic only)

Start in an isolated clean detached checkout of the exact pin, with the receipt itself in a separate directory `$P`. Use the installed offline Rust toolchain, default features, and no native session. If replaying RED, use separate scratch checkouts and apply only the named test patch.

```sh
export CARGO_NET_OFFLINE=true CARGO_BUILD_JOBS=2 CARGO_PROFILE_DEV_DEBUG=0
cap() { systemd-run --user --scope --quiet -p MemoryMax=6G -p MemorySwapMax=0 -- "$@"; }

# UI-4 RED in a detached scratch checkout at the base:
git apply --unidiff-zero "$P/ui4-tests-only.patch"
cap cargo test --manifest-path desktop/Cargo.toml --locked --offline -- \
  paint_elevation_nudge_preserves_initial paint_elevation_nudge_resizes_whole \
  paint_elevation_nudge_keeps_end paint_elevation_nudge_preserves_start \
  paint_elevation_nudge_keeps_directed --test-threads 1 --nocapture

# UI-5 RED in a different detached scratch checkout at UI-4:
git apply --unidiff-zero "$P/ui5-tests-only.patch"
cap cargo test --manifest-path desktop/Cargo.toml --locked --offline -- \
  paint_elevation_tab_ --test-threads 1 --nocapture

# Final GREEN in the clean UI-5 checkout:
cap cargo test --manifest-path desktop/Cargo.toml --locked --offline -- \
  paint_elevation zoom_in_the_same_frame plane_camera_leaves_ordinary --test-threads 1 --nocapture
cap cargo clippy --manifest-path desktop/Cargo.toml --locked --offline --all-targets -- -D warnings

# Reconstruct the exact original frozen bytes outside the checkout:
RAW=$(mktemp -d)
cp -- "$P"/{widget.py,more.py,append-controls.py,ordered.rs,widget.rs,more.rs,input-controls.rs} "$RAW/"
printf '\n' >> "$RAW/widget.rs"
printf '%s  %s\n' 2bb581d462e581c8283d708ece25315b412367ee0c067a219e03fe8ebdb4cec8 "$RAW/widget.rs" | sha256sum -c -

# Frozen matrices in an ignored disposable package, never the tracked source:
cap python3 -B "$RAW/widget.py"
python3 -B "$RAW/append-controls.py"
cap python3 -B "$RAW/more.py"
CARGO_TARGET_DIR="$PWD/desktop/target" cap cargo test \
  --manifest-path .evidence/probe-order-r1d/Cargo.toml --locked --offline -- \
  review_r1c_pressed_together --test-threads 1 --nocapture
git diff --check
```

Exact RED transcripts precede production changes. The UI-5 replay overlay uses the final sibling test assertion spelling; the original transcript uses the initial sibling fixture while exercising the same failed pre-Tab assertions.

Both feature fixes await independent validation on the integrated revision.
