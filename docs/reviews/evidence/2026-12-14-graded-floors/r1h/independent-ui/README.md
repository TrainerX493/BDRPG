# #111 R1h independent editor checks

Commit 93214a759533bf41c9a6a41634b189c5d354b4a8, tree 94fadb1f4444e45d3e0fad0a976aa14d4ef9d8ac, base a553bb85db7043ac52cc24bfbee22d78d5fda7a0. The single-row proposed DESIGN-DECISIONS.md reconciliation is separate (file f88369425c5f1d1246e689bb6f8eda86ac94da00699e40b3f0b6c430215e6ac0, diff caa12e01fed6728c303311e3bf7a461849927c50de553b3e3314973e53b3fa01).

## Deterministic checks

Use a clean checkout with pinned offline dependencies and historical commit 73958d1ac9c7d2cc64c04b100cf22e28165a8de9 available. P is this receipt, A the archived review-evidence directory with r1e/input, r1e/independent-ui, r1f/keyboard, r1f/independent-ui and r1g/independent-ui. W is a separate, unused synthetic scratch directory outside the checkout. Set the local pinned Cargo and Rustup directories, with Cargo's bin first in PATH. From the checkout root, run each block separately, in order, preserving the build logs. Native runs used the preserved release binary identified in stock.txt, not the subsequent rebuild.

    export CARGO_NET_OFFLINE=true CARGO_BUILD_JOBS=2 CARGO_PROFILE_DEV_DEBUG=0
    cap() { systemd-run --user --scope --quiet -p MemoryMax=6G -p MemorySwapMax=0 -- "$@"; }
    cap bash "$P/check.sh" "$A" "$W" first
    cap bash "$P/check.sh" "$A" "$W" keyboard
    cap bash "$P/check.sh" "$A" "$W" stock
    cap bash "$P/check.sh" "$A" "$W" target

The staged app is a separate test-only package. It reuses the frozen stimuli after verifying their hashes. independent.rs and target.rs are additional probes, not product patches. Commands and filters are in check.sh. stock.txt identifies both the release used for native probes and the independently rebuilt executable. Raw digests are provenance, not portable guarantees: timestamps, paths, fixture directories and test scheduling can differ. No native Tab, shared clipboard, real projects, optional features or additional mutation testing.

first.txt: PIXEL uses the earlier absolute pointer points. A given pixel can now lie north of the old expected center; compare the actual displayed world point before and after, not the old layout. PENDING and PREVIEW use the hovered mesh, labels and ID under the pointer. COMMIT records the final exact map and revision. For the near-edge Initial case, the position rounded to 1.0 in the debug print is 0.983, still inside x=0. The group control has no intervening frame by design. Undo/redo assertions check IDs and content, not recycling retired allocations.

keyboard.txt: U Up, A Ctrl+A, Sp Space, T Tab, ST Shift+Tab. The eight R1D pointer-first disagreements are retained, not passes. Runs 0/1 combine pointer-down and subsequent keys in the same batch, releasing immediately or later. Run 2 separates pointer-down and keys. The historical raw stimulus has no cross-device native event-order guarantee. The grouped repeated-navigation check is compared with egui's normal integer DragValue, not a patched global focus policy.

## Supplied candidate evidence

For the original synthetic run archive R, run these read-only checks. They depend on unfiltered capture metadata kept separately; they are not instructions to access any desktop.

    python3 -I "$P/primary.py" "$R/r8-pending-primary-exact"
    python3 -I "$P/save-check.py" "$R"

primary.txt uses nine independent occupancy samples per image and compares the visible hint area in settled vs pending frames. save-check.txt covers both run pins, shot hashes, saved manifest bytes reconstructed from logged snapshots, identity changes, outside-edit refusal and all 55 samples of the independently recomputed movement check. The initial local hash parser incorrectly treated a shot reference without a digest as a captured image; the corrected script selects only actual digest records. This was a reader error, not a product failure.

## Independent native replay

Synthetic inputs only. Linux, private headless 1920×1080 Sway test display, GLES2 compositor, Vulkan app, US keymap, no physical inputs or shared display. Use separate fresh processes and disposable copies of the included fixture projects. Replay records are observations, not executable input drivers. The app's borderless origin was (0,0). The recorded m event is an absolute pointer position, b a button and state (0 primary), k an evdev key and state; last field is the requested delay in seconds. Each SHOT includes a further 0.28 s settle. Use the START arguments and allow startup to settle before the first event. No screenshots are substitutes for timing-sensitive deterministic checks.

### Split ring, Save and deliberate reopen

ring-events.txt: use manifests/ring.json as ring/project.json. At 1280×720, 1×, Manual (0.5,0.5), zoom 12 and colors off, move the left divider from x208 to x273. The original #5 was absent; IDs up to #9 had been allocated. Contiguous Fill, −11.7 without Enter, rest over (661,382). Before: eight, “Empty at -11.7.” After: #10 at center, nine, “Fill erases.” Undo restores the hole and revision 0, not a recycled ID. The Unsaved flag is consistent with preserved allocations (src/dungeon.rs:449–452). Redo exactly matches the post-press PNG.

saves-events.txt: start with a read-only lane/project.json from manifests/source.json and no ux folder. At 1366×768, 1.5×, turn Smooth for new floors on. Paint +0.4, Ctrl+S, read the warning, use ./ux. After creation paint +1.0 then +1.6, Ctrl+S separately after each. Compare created, saved2, saved3 and menu JSON in manifests, not just the status. After Undo and Redo, three.png and redo.png coincide. The brush is ON. End the first process; deliberately open ux in another. In reopen.png and reopened-brush.png the brush is OFF. Select #2 in Map View Inspect; reopened-id-2.png shows the saved check and Ramp North to #3. Add #4 at −0.6. File > Save retained Smooth IDs [1,2,3] only. File > Save As still required a new folder; cancel. Paint a fifth tile, append one ASCII space and LF to the synthetic menu bytes on disk immediately after dirty.png, then Ctrl+S once. Refusal leaves the external bytes intact, revision 2 unsaved. The original v2 source and its identity did not change. undo.png also preserves the historical “Saved ./ux” notice alongside the current Unsaved indicator.

### Movement

For each of smooth and stepped, put the supplied manifest in a separate fresh PROJECT/project.json. Use the corresponding -input.json as SCRIPT and a fresh OUT. To reproduce the original source hashes in tours.txt, re-encode each parsed project with Python json.dumps(doc).encode() (default separators, no sorting) and strip the final LF from the script. The legacy input instead uses A/r1b/ui/tapes/standard-project.json and standard.json unchanged, at scale 1. All are isolated synthetic runs.

    bdrpg-editor PROJECT --size 1366x768 --scale 1.5 --color-elevations on --tour SCRIPT OUT

The two 100-frame runs include two turns on #2, two on #3 and actual landings 5→4→1→2→3→2→1→4. For every Smooth sample I checked eye y = 1.65 + clamp((1.25 − eye z) × 0.075, 0, 0.30) metres, not the presence of a “ramp” label. Stepped settles at offsets 0, 0.15 and 0.30 for #1–3. The 64 legacy lines matched A/r1b/ui/tapes/standard.jsonl byte for byte. These are movement controls, not substitutes for the separate side and intact wall views.

The separate native image set contains all 4 ring and 16 Save observations, plus 9 smooth, 9 stepped and 3 legacy original frames as excerpts. native.sha256 is relative to that image root. tour-full.sha256 is relative to the separate unabridged tours root: 264 PNGs, 264 metadata sidecars and three LF traces. private-digests.txt identifies unfiltered raw inputs and logs by basename only. No raw working directories are required for the compact check.

    cd "$P"
    sha256sum -c SHA256SUMS
    python3 -I verify.py
    python3 -I verify.py "$IMAGES" "$FULL_TOURS"

The optional trailing parameters may be omitted from right to left. Hash equality proves identity of the recorded files, not a promise of cross-host raster determinism.

## Additional checks and exceptions

layout.txt contains 304 targeting outcomes, 4 stability summaries (85 widths × 8 level cases × 2 tools × 2 scales, 2,720 states) and 8 out-of-range recovery rows. target.txt adds near-edge zoom after panning for Erase, Door, Wall, Opening and Clear, 16 repeated picks including Initial/Manual/Fit/overview and a last-ID control. The public would_change_at helper sees a nonempty partial proposal on a wide stroke with one free ID even though the atomic edit refuses; the UI consults it on Erase, not a wide Floor. The one-cell positive control succeeds. No hidden write.

In target.txt “|” separates egui updates. Tab Tab delivered together leaves focus on Exterior walls and Space or Enter toggles that setting, whether in that batch or in the next. Splitting the Tabs reaches the brush. This also occurs with an ordinary integer DragValue; compare the archived R1f independent-ui/frozen.txt ADAPTER [U T T] focus and R1D pointer-first rows. The new activation check establishes the actual revision and undo/redo here; prior evidence establishes the focus difference, not a prior native reproduction. Keyboard-only Space Tab and Enter Tab do not leak an activation in the real elevation field. A split Enter may surrender focus before the later Tab, so no blanket focus equivalence is claimed.

For the supplied synthetic evidence, F is the complete final report package. R and R5_ASSETS are the original capture-run and historical R1e assets roots, respectively. Read-only checks with Python 3 and Pillow:

    python3 -I "$P/packet.py" "$F"
    python3 -I "$P/packet.py" "$F" "$R"
    python3 -I "$P/band-check.py" "$R"
    python3 -I "$P/pending-check.py" "$R"
    python3 -I "$P/visual-check.py" "$R" "$R5_ASSETS"
    python3 -I "$P/input-check.py" "$R"

packet.txt confirms the final 692-file inventory, 85 pairs and original after images. The prior inventory 2bb822ac… changed only in its digest list and one caption (Map View Inspect after Undo, not an Outliner click). The first checker assumed every build pin lived in complete.json; some are in run.json. The next incomplete lookup missed six panels because direct opening/view PNGs and the linked 1× occupied run were omitted from the search. The final check includes both sources. The full 1× runs came from the inset capture, the other six cases from the exact capture, as recorded by case_takes.

The 43 numeric crop flags in input-check.txt were read visually; compare x342 y22 width 107 height 22 at 1× or x511 y35 width 156 height 30 at 1.5×. A focused “1” is a valid 1.0; the Inspector and actual authored tenths, not OCR alone, decide. The initial 1× brush run was partial: it assumed a map-local next revision. The verified sequence uses the session-wide revision allocator and individual map histories; revision 3 on the second map and revision 2 on return to the first are correct. The 1.5× stable-target #4 was confirmed from the actual Outliner. The 1× and 1.5× third stack picks on #12 show a related diagnostic from #11→#4; this is not a self-block or a pick of #11. The wall contacts, legacy flights and short landing comparison are checked separately from movement. The backing wall is behind the short grade and is not a coplanar measuring rule.
