# PR 398 / issue 397 · R1b independent primary review

Second Lead manages the owner-approved Russell editor lane. I reviewed the complete trial as an independent Codex reviewer. No author changes, GitHub writes, delegation or transfer. Scope Master §7, P3, UI Geometry and TEST-PLAN #397. The change affects the stopped desktop viewport. No schema, model, kernel, persistence, dependencies or signed-law changes. No Bend replay applies. Physical monitor and touchpad acceptance belongs to #28.

- Head `5c75337d9cff06f08325318cc127419f0e112231`
- Master `db37bdefaf9c9111b9b4b6ef6ac5853de5524765`
- Live GitHub merge trial `d68faca7d9469afabfe829b119c563f1f143f5ab`, parents master then head
- Tree `30b8193fe68bf6aca8b88e63d460003790b01a98`, clean detached checkout
- Private review directory `<review-cache>/review-i397-5c75337d-full`. See progress.txt for exact commands, working directories, timestamps, exits, SHA-256, space and quota. The raw logs and patches are private.

## Source

I reviewed the six-file diff and the R1b correction separately. The test now queries "Isometric view" for accessibility and checks the painted caption "Iso" in the narrow layout. The product button supplies both. The second correction changes the UI text. No open source finding from that mismatch.

For east x, up y, south z the eye vector is (1,1,1)/√3. Crossing the up vector with that normal gives the right vector (1,0,-1)/√2. Right crossed with the eye gives down (1,-2,1)/√6. Their squared norms are 1 and each pair has dot product zero. East and south move down-right and down-left, up moves straight up, and each projects to length √(2/3). The depth component increases toward the eye. This agrees with orthographic.rs:36–50. The extrema for each part occur at x−z and x+z−2y endpoints of opposite signs. The eight corners at lines 190–209 include those mixed extrema. The same 0.88 scale fits both axes, with six percent margin or more. The cardinal signed permutations still use two opposite corners.

The fitted boxes constrain framing only. Scene traversal uses the compiled boundary pieces, graded surfaces, actual step risers, facets and walls. The front of an isolated south door at z=2.1 spans x=18..20, with jambs outside 18.4..19.6 and a lintel from y=2.2 up. A ray from the floor at (18.65,0,1.45) toward the eye crosses z=1.9 and 2.1 at x=19.10 and 19.30 and y=.45 and .65, inside the opening. A ray at (19.8,1.1,2.1) hits the jamb, and (19,2.6,2.1) hits the lintel. The test also samples the south step at z=2 and authored wall at z=6.1. The graded plane y=.375(x−1) has its checker transition at x=2. Clipped polygon interpolation carries depth and checker coordinate, and strict greater depth wins. Zero-coverage faces use original edges. The coincident floors differ by (2,2,2), so their projected coordinates agree, with depth separation 2√3. The authored depth test checks every pixel for both ID orders. Source inspection cannot certify a rendered result.

The panel wraps the new button in the existing row and ownership path. Activation requires the same allowed state and owned click as the other controls. Direction, map and revision key the controls. Repeating active Iso falls through without Fit. Direction changes fit and cancel drag. Same-map edits invalidate the texture and cancel navigation while preserving the manual camera. Switching maps fits. Empty and custom maps clear the view, and returning from Preview starts at Front. The cycle explicitly sends Iso to Front. The changed paths touch transient UI state only. The shared raster allocation remains bounded at 768×768. I found no new ownership, architecture, data integrity or resource defect by inspection.

## Hosted evidence independently checked

I fetched actual job metadata and logs via gh, verified the checkout step, Rust 1.100.1 x86_64 Linux, successful steps and profile outputs. The push checked out the head and pull_request checked out the trial. All nine inventory names in new-tests.txt and extended-tests.txt passed exactly once per profile. Each Desktop job completed fmt, default and remote all-target Clippy with warnings denied, default dev build, cargo test --locked and cargo test --locked --features remote. Both unoptimized test runs reported 661 default and 667 remote with zero failures or ignored. I used the equivalent dev all-target type coverage from these Clippy runs, which add lint checks to type checking. I did not repeat standalone cargo check or the full debug suite. Verify completed tools/verify.sh and three Chromium cases per job (floor drag and undo, wall placement, playtest and return).

- [desktop pull_request](https://github.com/TrainerX493/BDRPG/actions/runs/52608346932/job/162791808880) · `ci-desktop-pull_request.log` SHA-256 `6b39688e3cdf2b4574d7ba070e002ef162f80481325534e0255a0e04737f0d88`
- [verify pull_request](https://github.com/TrainerX493/BDRPG/actions/runs/52608346833/job/162791808675) · `ci-verify-pull_request.log` SHA-256 `8e940b27560ae34982bafa1d25cd30018107ddcdb7a9d4e241de016b561b7357`
- [desktop push](https://github.com/TrainerX493/BDRPG/actions/runs/52608338052/job/162791779531) · `ci-desktop-push.log` SHA-256 `d58fe379ac8665b00aa52a5fab4a932c80c4e02f6993dbc1f7009a39b253d516`
- [verify push](https://github.com/TrainerX493/BDRPG/actions/runs/52608338061/job/162791779499) · `ci-verify-push.log` SHA-256 `8633204e45dc802100c554d5a0881ee996a032dffcc744492fa9c1a907056a5c`

## Baseline validation

Read-only comparison of the retained #395 artifact from trial 0add997f07f086eebf72d0ffd2946f438157e9d7. Its embedded commit and SHA-256 f79c07accb65761fa99ed13e15319fc9714c113a6c7115e344e12d915083dce6 match the archived receipt. Between that trial and master the only non-review diff is the test-only divider correction in desktop/src/preview/panel/tests/geometry.rs (baseline-product.patch). The normal product and lock, toolchain and native harness match, apart from revision metadata. No new old build. The synthetic Hall/Loft/Empty/Deck project matches the archived input SHA-256 79f5e1c6f045b7aca95b0aba678abf558a26020d6d6134540f90c400d14a7819. I checked all four prior results, raw traces, PNG hashes, capture times and physical crop rectangles against the prior receipts, and inspected the headers and the Front image. The prior runs used private Sway gles2, Intel Iris Xe TGL GT2, Mesa 26.3.1-arch1.3, view 0.5,0,28. The four physical canvas sizes were 344×286, 516×247, 344×310 and 516×271. These checks establish the baseline side only.

## Local execution

Pinned Rust 1.100.1, offline, locked, four jobs, one Cargo command at a time. Every build used the 6 GiB, zero-swap systemd user scope. Desktop lock SHA-256 53c3399424b46e2dd389e542f3a71de5d7973530d0dcd2411a839644aa90299e. The cold candidate started with an absent desktop/target. I checked the Btrfs minimum, statfs space, forecast, host processes, clean trial, live refs and quota before each stage.

- `rustup run 1.100.1 cargo fmt -- --check` in desktop, exit 0, 1.0 s. `git diff --check HEAD^1` clean.
- `tools/build-desktop.sh` interrupted at 235.6 s, session exit 143, journal peak 3 GiB. No reason recorded. The single WORKFLOW retry reused only this run's own newly created normal target. Exit 0 in 428.6 s, optimized release, 202426920 bytes, SHA-256 6e95b00d86dd8a6fd23a7dee591e1e9b618313ed27d7ef5796949c86af4f28db. Embedded trial and BDRPG_DIRTY=false verified. Logs release.log, release-retry.log, binary.log.
- `systemd-run --user --scope -p MemoryMax=6G -p MemorySwapMax=0 -- rustup run 1.100.1 tools/verify-desktop.sh` exit 0, 84.5 s. 661 release tests passed, 0 failed, ignored or filtered, nine named successes. Test binary SHA-256 713b3cbaa84055d0bc6aa25e7e03aed38ece8700d1d4c5a87c984bedf6af789d. Twelve input cases (multiple, focus, mixed, interleaved, frames and frames-touch in both buffering modes) and isolated portal cases including two expected mutation failures. verify.log.
- Each scratch specimen started from a separate detached trial checkout with a fresh target initialized via guarded `cargo check --locked --offline -p bdrpg --lib --target-dir <specimen>/desktop/target`. I checked both workspace locks/manifests, config and toolchain against the trial. Only registry units were privately reflinked from this trial's release build. The 4426 files (2251370449 bytes) had matching SHA-256, size and mtime, distinct inodes, link counts of one and no symlinks. release-units.sha256 digest ac2c2f3cddf6c604ec34f601437d9fb6b30ac37f52b1f805566d8ad12c6ec5a3. Each guarded `cargo test --release --locked --offline --no-run` compiled bdrpg, editor-model and bdrpg-editor locally. Each named execution used the new binary under the same scope with `timeout 45 <binary> --exact <full name> --nocapture`. No product or test artifacts were seeded.

## Independent probe

The new east door at cell (−2,3) has a floor at y=0. Its jambs and lintel occupy x=−2.1..−1.9. The signed extrema of x−z are −12 and −7.9. Those of x+z−2y are −2.1 and 6.1. My first scratch oracle incorrectly added −1.9 + 8 as 7.1 (probe-10.log, exit 101). I retained the failed patch and built a corrected oracle in a fresh specimen. For each pixel of the 121×101 manual viewport, the ray starts at x=−1.9 and moves by (−t,−t,−t). The first nonempty interval through each jamb or lintel competes with the floor at t=h. I compute depth from the winning t and compare RGB, depth and void across the whole clipped image.

The corrected probe (probe2.patch and probe2-10.log, exit 0) matched all 12,221 pixels. In order, near jambs, lintel, returns, floor and void counted 1,072, 1,150, 695, 1,088, 2,500 and 5,716. Max absolute depth error 2.665e−15. The second part independently found the axis extrema of all 66 Hall scene parts using signed endpoint formulas. The bounds were [−11.3844191771, 11.3844191771] and [−10.6552803811, 5.7563008955]. Fit matched at all four raster sizes. See probe2-10.log for actual scale and nonvoid pixel bounds. This checks a finite ray grid and this fixture.

## Intended failures

All names below passed in the clean release run. Test names appear in full in the inventory and command receipts. The grouped projected-02 failure was on void because the manual center was also changed. It earns no depth credit.

| Test | Control and assertion | Exit |
|---|---|---|
| `isometric_axes_and_fit_include_mixed_signed_corners` | projected-01 · Min/max only, mixed extreme −2.828 instead of −4.243 | 101 |
| `isometric_coincident_projection_clips_and_keeps_near_depth_in_both_orders` | depth-02 · Reverse near ordering alone, far depth 0.806943 instead of 4.271045 | 101 |
| `isometric_manual_clipping_keeps_real_ramp_step_door_gap_and_wall` | ramp-03 · Flatten Iso ramp profile, 3.765863 instead of 2.237670 | 101 |
| `orthographic_pan_zoom_anchor_and_fit_use_metric_coordinates_in_all_views` | projected-04 · Ignore manual center in Iso only, x −76.8 instead of 153.6 | 101 |
| `geometry_controls_fit_the_narrow_short_dock_and_resize_the_texture` | panel-05 · Oversized Iso, dock exceeds 171 points | 101 |
| `geometry_rejects_interrupted_and_misdirected_pointer_owners` | panel-06 · Bypass raw ownership on Iso, Isometric instead of Side | 101 |
| `geometry_waits_for_paste_stroke_marquee_menu_and_text_owners` | panel-07 · Enable denied Iso, disabled accessibility assertion fails | 101 |
| `geometry_navigation_updates_actual_texture_about_cursor_and_keyboard_fit` | panel-08 · Repeat Iso refits, camera None instead of manual | 101 |
| `geometry_navigation_resets_on_owner_changes_but_refreshes_manual_camera` | panel-09 · Same-map edit refits Iso, camera None instead of manual | 101 |

The renderer group isolates the fit and manual point math. The panel group has only one change to the targeted behavior in each credited assertion. The disabled case checks accessibility, and the interrupted case checks the selected direction. These are specific mutation witnesses, with no survivor among the credited controls.

| Specimen | Patch SHA-256 | Executable SHA-256 |
|---|---|---|
| probe | `6adb39e2cf18c6f135a662ec2e7bc29c542653966e41ea14cff376470ac3ba2c` | `b32901353472ab957f0346eb249df0dd77720e4dcf51fe25a5a8557af934b92f` |
| probe2 | `649adcbec2a29686dd0e1aa11e00e5ef16d766096047951bf8944665e2500897` | `c110d6218d3c37d0b8d1d2591e22719a3930a9266d85ee6f914646cf2c6e70af` |
| projected | `bd958429ec180918fee2aad79e7a8e18743e019a242656a9c5089f2ab4db04be` | `ba2e651a02c9cb8747b2e84db736b867309c89c0c58d28a3217fa3f88802f2d0` |
| depth | `854dc381366945e2849f3b604e74cb37f0913b5df2b01cf0807bdd508bce7978` | `12f93114b349863682eb19fe8ddfb74b34cabf3724ecba42dd3213996e5fdcdc` |
| ramp | `ae8d7cf75f7f63871c3696c8abc2d7b3a13a7134eff1b973568de444c3332677` | `20aac6460911eb289ad25245a3997e7703720412257cda23dbf8d9f545e687f4` |
| panel | `eedf6e0cdba79aedff446b121a49cbff31df204fc6a3462f4558012ed0a389ac` | `f067c35a8b7d5d27d8a665e1a43214dcc0dfbafd9b6fd075c354961d2f55fb66` |

## Native evidence

I ran the current `python3 tools/native-check.py <trial editor> <private project> <out> --steps <review driver> --size <width>x<height> --scale <scale> -- --view 0.5,0,28` on fresh project copies and private homes. The driver used real virtual pointer and keyboard input through private headless Sway. Each run confirmed the same GPU, driver, renderer, fixture, launch settings and candidate artifact. The fixture is static, with no random seed or simulation steps in Geometry. Dark default workspace, stopped Preview, ordinary settings. The earlier baseline is available at `~/.cache/bdrpg/review-i395-e52c3371-full/after-{a,b,c,d}`. The candidate has no predecessor Iso view.

| Case | Size / scale | Physical canvas x,y to exclusive x,y | First wheel | Pan measured | Second wheel | Cardinal differing pixels |
|---|---|---|---|---|---|---|
| a | 1280×720 1× | [928, 73, 1272, 359] | [1146, 302] | [-25, 16, -25, 16] | [1113, 296] | 0 / 0 / 0 |
| b | 1280×720 1.5× | [752, 110, 1268, 359] | [1056, 321] | [-25, -16, -25, -16] | [1022, 282] | 0 / 0 / 0 |
| c | 1366×768 1× | [1014, 73, 1358, 383] | [1232, 314] | [-25, -16, -25, -16] | [1199, 276] | 0 / 0 / 0 |
| d | 1366×768 1.5× | [837, 110, 1353, 383] | [1145, 342] | [-25, -17, -25, -16] | [1111, 299] | 0 / 0 / 0 |

Front, Side and Top matched all twelve raw baseline canvas crops byte for byte. I also included the extra partially covered top and bottom edge rows at 1.5× in the final comparison. The header changed as expected. The fitted Hall silhouette matched the independently measured raster bounds at 1× and differed by up to two physical pixels at 1.5×, where the original crop excludes two edge rows. I kept both comparisons and the initial one-pixel assertion failure. I did not establish the precise internal raster size from a screenshot.

The two physical landmarks were the center of the eastern gold door's visible bounds and its upper-left region after panning. Its world box is x=8..10, z=3.9..4.1, y=0..3. The predicted projected rectangle from the independently solved Hall fit was within 2.2 px of the visible gold extent on all four runs. It can include material occluded by the adjacent wall. The first −32 wheel enlarged the bounds while their center moved at most one pixel per axis. The second −32 wheel enlarged the bounds again, with the top-left moving at most one pixel. The middle drag translated each edge by the requested (−25,+16) in A or (−25,−16) in B–D within one pixel. The partial view shows real cutoffs at the viewport. The ray probe and release assertions supply depth and material evidence. The physical measurements establish screen behavior for these landmarks only.

I calibrated actual button rectangles from the rendered rows and recorded the focus outline before keyboard activation. Fit took 24 Tabs and Iso 25 in each case. Space Fit and Enter Iso at 1×, Enter Fit and Space Iso at 1.5×. The restored fitted, keyboard-entered and primary-drag canvases all matched mouse-entered Iso exactly. Repeated Iso while manual matched the prior zoomed image exactly. Manual Iso → Front → Side → Top → Front returned to the fitted cardinal images. Narrow and short docks wrapped the row, with legible Preview, Isometric, Fit and Iso controls and a visible canvas. Both cycle and re-entry worked there. Each navigation save matched the input bytes. The per-run driver, result, trace, PNG, project, shape and crop hashes are in the named manifests, measurements.json and progress.txt.

A showed a two-floor selection and clipboard preview after cancelling and reinitiating paste. A denied wheel retained the canvas. A same-map paint changed 1,956 canvas pixels, Undo returned exactly to the manual image, and Redo matched the edited image. The actual double-clicks changed Hall to Loft, Empty and Deck, then restored fitted Hall. Empty displayed “No geometry to show.” Deck displayed “Geometry needs a map without custom surfaces.” Play, Pause, Stop and reopening restored Front and then fitted Iso. Releasing a held middle gesture outside preserved the held picture. The next wheel changed 4,274 pixels, then Fit restored the original. The in-memory release tests separately check exact revision, history, brush, copy, orientation, selection, inspection, saved bytes, blocked ownership, focus loss and batched routing. Those state assertions come from the tests.

### Native attempts and retained evidence

- after-a, 32.5 s, exit 1. The navigation, keyboard, cardinal, primary, paste and paint/undo/redo witnesses completed. The click/Enter sequence did not change maps. I credited the actual double-clicks in lifecycle-a instead.
- after-b, 6.0 s, exit 1. The early physical bounds assertion used a one-pixel tolerance on the nominal crop. The full physical edge comparison and independent door bounds above resolve the discrepancy. recover-b, 7.5 s, exit 1. The downward pan clipped the door at y357, so the full rectangle could not translate. I used an upward drag in complete-b, 32.5 s, exit 0.
- after-c and after-d, 28.0 and 34.0 s, exit 0. Both completed all steps.
- lifecycle-a, 10.0 s, exit 1. Map changes, recovery and Preview entry worked. My second Space press paused the player. I used the actual Stop button in reopen-a, 12.0 s, exit 0, for the remaining A checks. The A evidence spans these three runs. No failed attempt is represented as a successful harness result.
- Stock `python3 tools/native-check.py <trial editor> <private project> <out>/stock` last, exit 0 in 7.0 s, status passed, step 4-zoom, reason null. Saved Hall floor count 14 → 15. The painted tile followed the (45,30) drag and measured 24, 24 and 30 pixels by the harness convention. See stock/actions.jsonl, stock/result.json, stock/project/project.json and stock.sha256.

| Run | Raw manifest SHA-256 | Actions SHA-256 | Result SHA-256 |
|---|---|---|---|
| after-a | `09f25d3b376f062ddb6c3a553f232835e903efdb8fe4adc52e2210d027f878dc` | `8edf5a98e557f2c33081b558bba30d5124d88592d2d8377b49def11a0c2d3f14` | `3d051c148180c99c6356d208ee5e3062d5d37eab7ea44b44edd98c853cb12608` |
| after-b | `6848d7a7753c32395707fe3b5bd7be02ef665d6aaeced83ff9b21e2ce9b43022` | `0bd3214efcd16e6bb9fb81b21f01ac006ca76c0e0d6ec15c8cc5ad8d63a6c60d` | `ca4d1f08823225c19f78ad30fae23ca15b7c35011209f494cb474c870892375b` |
| recover-b | `e4673ce6519f11a9034f05cd452fb36c9e827b77e8ddd5b56a98a641f4837f72` | `5f3f70fdb372d9943b32dc2f7f9a42bec9ea2e2eba346b31c9188c46ebdc1d07` | `caf93a05fb655a0f17bd18338b3bfae9ee7f6b39ccd73cb83eb3c257e4fb16d0` |
| complete-b | `b4d2dfcae2b6712d23a61ef152a6eb3f930ca4945bb9fb9885af1f13a3d00d49` | `21d08a484a7de949750b55c684ffc57b86a52b5ee3a8523c47b648707bcdb79e` | `eaf7a60dc4c876dabeee9dfa1ae31ea2817c198a40f9804eb60fc98d4e1f2891` |
| after-c | `6c320c381d161c413b6b077d3797bfada62d45520997e66c8b73a5b948461c97` | `127818be08d839006f1e3a1b0304a4faa312680da32b02e0fb6d41be1010f558` | `5fc59aac47cc1c579a4f3e58a769487ad1c63dc25a0345b2de84ac1220e5cf02` |
| after-d | `dabd1514935b2572ff2119914afcad81d525481418bdf7dae6ee5deff0bc1883` | `5859bf90bdfe3e0262577149294941ad5a0864f375fe29e279cdd6c9aebb7855` | `4d1ededf6ed6459b0f3c8106762dd58514e9d97aef8bfd97b0c5419585a97c01` |
| lifecycle-a | `9604803a43df26e9497a5099dad34a5893a98aac265b3cf576d3434eb4658674` | `16306fe4e2759a1fde4123502c29df9249d1f0f650a44eef118946a9a35a8b6d` | `3d3a53cdb597060e6152c87d604fd7cda4b53b4bcee60127ff8ea967cae496cb` |
| reopen-a | `26706fec213d2aef6f73d75daa5cc5fc4d4721eb1ac9c7c2edc41153a00f68ff` | `c0098a349f2c144959861ca6c836bd63f4261b535d9fd90343a0fee2bcf8dc00` | `51f93610b38bc5da8fc77d6c3f4f44e778c22d4dfb6f4f4b913dd1756b50b8a2` |
| stock | `8887392fc62a7fe412066e16e57c8b797d24dbe6adc234dc09d3e11cc2f277e4` | `200edb4e3002420023d91b2e3ded63d86cc4e6b5e47d53e7ad273949e3ef5ae2` | `bb6fbd08e1b8b919df213686c019370361045065b4a6bbaf1185e29144e945c1` |

## Findings and disposition

No confirmed product or test defect remains. The isolated control failures are intentional. The probe arithmetic and native targeting failures above were reviewer errors. No unresolved Critical, High, Medium, Low or Suggestion finding. The finite evidence covers the stated fixture, configurations and input paths. Physical monitor and touchpad checks remain separate under #28. No publication, handoff or integration action taken. I retained private evidence and scratch specimens for the managing owner as requested. The final live refs and clean detached checkout still matched the exact trial and tree.

**PASS**
