# Replay the graded-floor checks

Clean base: a553bb85db7043ac52cc24bfbee22d78d5fda7a0, native binary SHA-256 50aaa142a2b9a2a54bb0d9a1b414398516cd94f5f1ac35e1ea4578745e1fc2c5.
Clean trial: 8927b57b695cff70c757e132d9d7af97ec0837b5, tree 6d8a5aa042e55fd5ed1c91bdaaa71c7055a3e00b, native binary SHA-256 d2b92b1061df696d514e574448036df9b2b1a9f6f13f075a804899e072e02ab3.

Build each with the pinned Rust toolchain, default features, and `cargo build --manifest-path desktop/Cargo.toml --release --locked --offline`. Use separate clean checkouts. Use only the included blank synthetic source, a copy of the Culvert Crossing sample, or a copy of Lantern Abbey. Use a separate absent copy name when replaying the one Save a New Copy step. Do not use an existing project, an existing destination, or Save As replacement.

The captures came from actual native editor windows under one isolated Sway headless output. The app used Vulkan, Intel Iris Xe TGL GT2 and Mesa 26.3.1-arch1.3. The input source was a private test seat. It did not interact with the active desktop, a physical device, optional editor transport, or a network service. Opening captures use the default dock and dark/light theme at both 1280×720 UI scale 1.0 and 1366×768 UI scale 1.5. Live grade views use dark theme, map 1, default movement speed, default 1650 mm standing eye, generated walls, color elevations and grid on, Links off. No reduced eye height or retouched step geometry is used.

## Live

1. Launch the pinned editor from a disposable directory: `bdrpg-editor legacy-lane --view 0.5,-0.5,56 --size 1366x768 --scale 1.5 --color-elevations on`. Repeat the same flow with `--size 1280x720 --scale 1`.
2. With Floor selected, type 0.0 in the elevation field and paint (0,0). Type 0.6, paint (0,-1), then type 1.2 and paint (0,-2). Return to 0.0 and paint two flat approach tiles at (0,1) and (0,2), in that order. The five IDs are #1, #2, #3, #4 and #5. The mode comparison uses #5 looking north; those two approach tiles are not extra steps in the grade.
3. Open **Outliner**, select #1, set Start here. Select #5 and choose **Play here**. Observe the two fronts, then **Stop**. Select #1 and #2 in turn and turn on **Smooth uphill**; their separate notes are “Ramp North to #2” and “Ramp North to #3.” Select #5 again and choose **Play here**. Compare the view at the same standing eye. Smooth applies to #1 and #2, not the approach tile #5.
4. **Stop**, then **Play** to start from the authored #1. Tap Up once. Wait at #2; turn Left while still there, then Right to face north. Tap Up once to reach #3, then tap Down to return to #2. Wait again. The actual App readback names these IDs and directions, and the gold marker turns in place. The 0.6 and 1.2 levels are 0.15 m and 0.30 m with this source's 250 mm elevation increment. The presentation clips label those measured floor heights separately from the UI's unannotated camera.
5. Stop and press Ctrl+S. Read “Save a new copy” and “Older versions cannot open this copy.” Verify the original is read-only; enter a relative absent folder `./copy-fifteen` in this lab directory if unoccupied. Click **Create copy** explicitly; do not use the old replacement chooser. The original stays byte-for-byte the same. Close the detached editor and open the newly created project; Inspector still shows #2 at 0.6 with **Smooth uphill** and “Ramp North to #3.” No later Save was tested.

The five ordinary Tile Spaces have no explicit stair or portal records. The new project stores named `level_tenths` values and only the two intended Smooth preferences. Existing directory paths, post-creation save behavior, and legacy replace/recovery were not exercised.

## Scripted checks

Use a fresh output directory with the actual native `--tour` option. The copy route uses the supplied seed 493 script; its actor visits #1 → #2, turns twice while still on #2, reaches #3 and reverses to #2 then #1. The eye stays at the normal 1.65 m above the support path, including on both graded surfaces. In the raw trace the same settled middle actor centre has y=0.15, and the top has y=0.30. The Tour is deterministic and separate from live Play; neither records frame-rate performance.

Culvert Crossing uses `fixtures/bridge-tour.json`, Lantern Abbey `fixtures/abbey-tour.json`. Capture each with `--size 1366x768 --scale 1 --color-elevations on --theme dark`. Culvert Crossing's 190 frames use seed 1213; Lantern Abbey's 82 use seed 493. Their trace SHA-256 values match across the exact builds. Older flights and the bridge crossing are unchanged. Legacy paint/pan/zoom used a separate synthetic buffer with no saves.

The seed-493 copy tour's raw trace is wrapped in `replay-fixture/copy-tour-trace.json`. Join its `line_strings` with LF, append one LF, and encode as UTF-8 to match `original_jsonl_sha256`. The Grade Profiles report compares two states of the same exact trial; Legacy Controls compares the exact base and trial. The separate native Play stills show the actual Start, arrival and turn on the middle tile, upper tile and reverse.
