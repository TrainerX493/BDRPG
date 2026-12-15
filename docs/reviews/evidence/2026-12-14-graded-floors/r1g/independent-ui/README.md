# #111 R1g independent editor check: UI-G1

High, changes required. This is a bounded finding, not release approval.

Clean commit 9e7f3722451ccbfc3f72e5eb8f9d34ac12c020cb, tree 4b882d4e738e1ba2cf66a022c0668148fc07af5c, base a553bb85db7043ac52cc24bfbee22d78d5fda7a0. Preserved default release SHA-256 dfe231f9aa04f64f8a598e0139a8211ad132aef741032c471f38cdb7068441ed. No product files changed.

## Native comparison

Use only a fresh, isolated headless test display and disposable copies of square/project.json. No physical inputs or shared session. Observed on Linux, headless Sway (1920x1080, GLES2), US keymap, Vulkan app. Each fresh editor had no borders and origin (0,0). Launch the pinned default editor with:

    bdrpg-editor square --size 1280x720 --scale 1 --view 0.5,0.5,40 --elevation 0 --color-elevations off

1. The read-only synthetic square contains nine ordinary Tile Spaces, x,z = -1..1, all at -11.7. With Contiguous Fill selected by clicking (21,388), click Elevation at (366,34), Ctrl+A and type -11.7. Do not press Enter. Hover (630,371) for about a second. Click that same pixel once, then Ctrl+Z once. No save.
2. In a fresh process with unchanged bytes, repeat exactly, except press Enter after typing and before moving over the map.

The first hover shows -11.7 focused, Band 0, nine floors in the Inspector, and only a white single-cell outline on an empty grid. There is no explicit Add or Erase promise. The second shows Band -12 and the whole occupied 3x3 with an exterior wall. Both clicks change revision 0 to 1 and count 9 to 0. Both Undo steps return to revision 0, count 9. Initial, after and undo pairs are respectively byte-identical. Compare pending-hover.png with settled-hover.png. This is invisible occupancy before bulk removal, not a moved coordinate, wrong final height or permanent data loss.

events.txt is the original synthetic trace, not an executable driver. m is a pointer position, b a button/state (0 primary), k a US evdev key/state (1 press, 0 release); last field is delay in seconds. Each SHOT adds a 0.30 s settling interval and records SHA-256 of the full editor window. To check the receipt, run `python3 -I verify.py PNG_ROOT` from the receipt directory. A launch waited 2.7 s, and successive processes were separated by 0.4 s. SOURCE only identifies the unchanged unused blank fixture staged by the runner. The PNGs are separate: native.sha256 is relative to their directory. No native Tab, live clipboard, real project or system session.

## Deterministic comparison

P is this receipt, A the review-evidence archive with r1e/input, r1e/independent-ui, r1f/keyboard and r1f/independent-ui, W a nonexistent scratch directory outside a clean checkout. Use the repository's pinned offline toolchain, warm dependencies and history including 73958d1ac9c7d2cc64c04b100cf22e28165a8de9. From the checkout root:

    export CARGO_NET_OFFLINE=true CARGO_BUILD_JOBS=2 CARGO_PROFILE_DEV_DEBUG=0
    cap() { systemd-run --user --scope --quiet -p MemoryMax=6G -p MemorySwapMax=0 -- "$@"; }
    cap python3 -I "$P/stage.py" "$A" "$W"
    export CARGO_TARGET_DIR="$PWD/desktop/target"
    cap cargo test --manifest-path "$W/desktop/Cargo.toml" --locked --offline -- grade_g_pending_fill grade_g_hover --test-threads 1 --nocapture

stage.py copies the current application sources via the earlier R1f staging chain and injects test-only code into the disposable package. extra.rs is the exact source as compiled. **Only the two named tests ran** (202 filtered); other functions are not evidence. Neither test passing establishes accurate preview. Inspect observations.txt for labels and colors as well as counts. A first scratch-only compile omitted the phase in an unused wheel initializer (E0063); the sole correction was adding phase:egui::TouchPhase::Move, there. Original source and output hashes are in original-digests.txt. No product code workaround.

- 1280x720 physical at 1x and 1.5x, Manual (0.5,0.5), zoom 40. Five cases per scale, center unchanged pre/post. Mesh RGBA [24,26,31,255] is the background, [74,70,62,255] is an active floor. No color overlay. In pending, Band 0 shows no occupied center although the one press removes all nine. In pending-empty, identical center mesh and label, the missing middle is filled (8 to 9, #9). With settled Enter or already-active -11.7, Band -12 and visible center before removal. Invalid -11.77 retains #5 and all nine. Valid edits check Undo and Redo.
- Same band, four cases total: at brush 0.5 with valid draft 1.4 and #1 at 1.4, hover says “Tile Space #1 at 1.4 · Empty at 0.5”. Contiguous Fill removes #1 (Undo checked); ordinary Floor preserves #1 unchanged. This label is factually about the old brush, not the imminent edit.

## Scope and remedy

The exact-height seed rule is unchanged. The old master used an integer DragValue with live update by default (source comparison only). R1g stores pending text until resolution. See desktop/src/workspace/elevation.rs:535-563 and desktop/src/workspace.rs:747-765, desktop/src/canvas.rs:100-126,181-213,446-455,597-617,849-914, crates/editor-model/src/fill.rs:39-78.

Use the same field's valid pending height for a read-only preview of the exact target, band and occupancy or clearly distinguish removal from addition at the pending height. Do not commit on typing or change the first gesture. Keep the camera and layout stable while text is pending: Initial uses Plan.bounds each pass; a direct substitution can recenter before the press. Preserve Manual pan/zoom, explicit framing, Escape, invalid and interrupted draft handling, map switches and grouped input. Regress the paired cases with and without color, same-band stacks, shifted Initial bounds and split/manual panes. No hover can precede a genuinely grouped input in which the value and press arrive together.

Only this blocking seam received independent execution here. Wider keyboard, narrow layout, Save, route, native travel and stock reinspection were not completed in this bounded check. No new formal or platform guarantee.
