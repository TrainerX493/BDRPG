# #393 / PR #394 independent primary review

Second Lead manages the draft. I reviewed the actual detached merge trial, outside the implementation and prior source reviews. No branch, PR or publication actions. Scope is the P3 stopped Preview dock, the shared scene traversal and orthographic renderer, the twelve tests and current docs. Physical touchpad, monitor and owner desktop acceptance remain separate from this machine review.

- Base master `065d31dfa7b3eae55f0fbb83a0dd055b14f4d2e3`
- Head `49bea9ff3b14d044bf205791231cc466513537ce`
- Trial `c03094893d09de3c11d201a1580bfcc394285140` with those parents in order, tree `d7194086634c2687321f4cd4aa617ad41d70f07e`
- Live refs and clean detached status verified. One open PR for that branch. Diff whitespace check passed. No competing Cargo or native editor. The older scope with a native command in its description had only dbus-daemon and python3 left, with no editor, compositor or native-check process. I left it alone.

## Hosted checks

I compared the workflow definitions, saved checkout lines and test records to the actual job conclusions. Rust 1.100.1 on Linux x86_64. Push jobs checked out the head, PR jobs the trial. Both Desktop jobs completed fmt, default and remote all-target Clippy with warnings denied, locked dev build and debug tests. Each had 648 default and 654 remote passing, including each of the twelve names once per feature set. Each Verify job completed tools/verify.sh and three Chromium cases.

- [desktop-push](https://github.com/TrainerX493/BDRPG/actions/runs/52558646810/job/162619710079)
- [desktop-pr](https://github.com/TrainerX493/BDRPG/actions/runs/52558662085/job/162619756493)
- [verify-push](https://github.com/TrainerX493/BDRPG/actions/runs/52558646482/job/162619709351)
- [verify-pr](https://github.com/TrainerX493/BDRPG/actions/runs/52558662166/job/162619757142)

R1 corrections address the sparse projected edges, both render orders, rotated Side, upload content and strict resize. R1b/c corrected the texture-delta API and raster parity. At a24276db the interrupted Desktop default steps logged six renderer successes, six workspace Geometry failures and other workspace failures without a completed summary. The stopped header nested egui Context access. At 7f072cad the frame number is read before input. Both suites completed 647/648 there and the one draw-shape finder failed. The latest test-only change locates the clipped textured RectShape with the actual texture ID and checks both drag endpoints. No lock recreation. Only the final hosted runs count.

## Local checks

Pinned rustc 1.100.1 (20ddd0171), desktop lock SHA256 `53c3399424b46e2dd389e542f3a71de5d7973530d0dcd2411a839644aa90299e`. Offline and locked, four Cargo jobs, serial isolated systemd user scopes with MemoryMax=6G and MemorySwapMax=0. Default short temporary paths. Commands, timing, exit statuses, disk readings and SHA receipts in progress.txt and named logs. Local fmt and default and remote all-target cargo check passed. No duplicate debug suite.

For the baseline I verified the #155 trial `2bc12b35bda9fa6c8ab86c7361e5dc35c0f89ed2`, the clean build-script receipt, embedded commit, actual 202299168-byte binary SHA256 `6e9082cca79a06ce6df978c2e110e3118d057b671986befaaa41d328ca479f97`, previous 443 compile records and dynamic-library digests. The 269 changed paths through master are all under docs, with no desktop build or runtime dependency on them. This baseline embeds the older trial. No reuse of its targets.


Stock release built in 654.7 s, 443 compile records, 202394816 bytes. SHA256 `e628e3d20d9140bca33810051a3291ad634f4f5e57b30fd267d752b5a349c7d8`. The binary contains the trial commit, and the build output records BDRPG_DIRTY=false. Initial receipt parsing used the wrong Cargo layout, corrected to read run/stdout. No rebuild. Guarded tools/verify-desktop.sh exited 0 in 82.5 s, 648 passed including 12/12 named, 12 native-independent batched input cases and folder portal modes with both intended portal failures. See verify.log and binary.log.

Independent fixture source fixture.rs, manifest `79f5e1c6f045b7aca95b0aba678abf558a26020d6d6134540f90c400d14a7819`. The first export lacked the empty directory, so I created it and reran the same generator, verified round-trip equality and used these exact bytes throughout. Hall has a three-cell eastbound smooth run, step with open foreground, two doorways with authored walls behind, stacked levels, generated exterior and a northbound walk. Loft reuses IDs with a different layout. Empty and Deck cover no geometry and a custom surface. No random seed.

Independent 728×590 survey uses authored metre extents and direct screen samples without the renderer's fit, point or sample helpers. First run failed my Side wall depth expectation (survey.rs:55), because I used the back face. Wall 105 spans X −6.1 to −5.9 m. The west face is at +6.1 depth. The corrected test-only patch passed all 24 observations, including the four independently evaluated ramp pixel centres. Original and corrected logs and patches retained. Both elevations show the authored wall through the door opening, and the lintel is visible in Top. Step depth 4 m, stacked floor height 4 m. The corrected probe did not change any product or authored tests.

## Intended failures

Fresh detached specimens each initialized with a guarded locked offline Cargo check for bdrpg. Private same-trial registry-only release unit reflinks verified against desktop lock and separate inodes. Local bdrpg, editor-model and bdrpg-editor rebuilt. Source patches, executable hashes, commands and assertion text in named logs and progress.txt. Clean column refers to the stock release.

| # | Test | Clean | Control and first failure |
|---|---|---|---|
| 1 | `orthographic_axes_fit_asymmetric_signed_geometry_with_one_metric_scale` | ok | projection-01 `src/preview/scene/orthographic.rs:411:13` mirrored Front min [−10, −1.5] vs [−4, −1.5] |
| 2 | `orthographic_real_runs_facets_steps_walls_and_door_openings` | ok | grade-02 `src/preview/scene/orthographic.rs:391:9` 0 != 0.19106223366477382 |
| 3 | `orthographic_open_ramp_side_rises_to_its_plane_not_its_enclosing_box` | ok | grade-03 `src/preview/scene/orthographic.rs:615:13` riser above the real crest at x=2.25 vs background |
| 4 | `orthographic_near_faces_win_independent_of_scene_part_order` | ok | depth-04 `src/preview/scene/orthographic.rs:637:17` generated wall won over nearer authored wall |
| 5 | `orthographic_sparse_subpixel_faces_remain_in_their_projected_pixels` | ok | grade-05 `src/preview/scene/orthographic.rs:681:13` assertion `left == right` failed: both sparse floors must remain visible at [768, 432] |
| 6 | `orthographic_empty_invalid_and_extreme_bounds_remain_bounded` | ok | projection-06 `src/preview/scene/orthographic.rs:699:17` assertion failed: render_orthographic(&far, view, size).is_none() |
| 7 | `geometry_cycles_in_the_stopped_dock_without_authoring_or_playing` | ok | depth-07 `src/preview/panel/tests/geometry.rs:12:5` assertion failed: !e.play.active() / cycle-07 `src/preview/panel/tests/geometry.rs:10:5` Top vs Side |
| 8 | `geometry_refreshes_exact_active_map_and_revision_and_resets_with_project` | ok | pixels-08 `src/preview/panel/tests/geometry.rs:334:5` unchanged 426×261 upload despite new map key and handle |
| 9 | `unsupported_geometry_is_explicit_and_return_to_preview_remains_available` | ok | projection-09 `src/preview/panel/tests/geometry.rs:399:5` assertion failed: h.query_by_label("Geometry needs a map without custom surfaces.").is_some() |
| 10 | `geometry_controls_fit_the_narrow_short_dock_and_resize_the_texture` | ok | resize-10 `src/preview/panel/tests/geometry.rs:440:9` assertion failed: image(&h).0.raster[1] < large.raster[1] |
| 11 | `geometry_rejects_interrupted_and_misdirected_pointer_owners` | ok | projection-11 `src/preview/panel/tests/geometry.rs:10:5` no Geometry mode vs expected Front |
| 12 | `geometry_waits_for_paste_stroke_marquee_menu_and_text_owners` | ok | depth-12 `src/preview/panel/tests/geometry.rs:583:9` assertion failed: h.get_by_label("Geometry").accesskit_node().is_disabled() |

All 12 tests rejected the intended behavior changes, with 13 separate failing assertions in six specimens. Every selected control compiled and ran with a single exact filter, exit 101 from the named assertion. No survivors. The repeated focused traces for the three mode assertions agreed with the first results. Grouped changes apply to separate witnesses.

- Projection mirrored Front, changed only the allocation ceiling from 768 to 769, allowed a single custom surface and removed the raw cross-button position guard. The input assertion caught loss of Front after the cross-button batch. The extreme-size check stayed bounded.
- Grade flattened the ramp surface, squared off the zero-width ramp front at its maximum height and disabled fallback for nondegenerate unsampled triangles. The missing ramp depth, excess riser and loss of both sparse floors failed independently.
- Depth allowed later finite samples to overwrite nearer faces, permitted Play during Geometry and dropped the paste guard. The active walk and enabled entry were explicit failures.
- Pixels used the first map's compiled scene at upload time while retaining the real active-map key. Resize reused the prior raster dimensions. Cycle advanced twice. Each had its own build.

Commands were `rustup run 1.100.1 cargo check --locked --offline -p bdrpg --lib --target-dir <private desktop target>`, then from that desktop directory `rustup run 1.100.1 cargo test --release --locked --offline --no-run`, then the exact executable with `--exact <test> --nocapture`. All used the memory guard. Each of the six test builds compiled exactly the three local crates. The isolated survey used the same initialization and `cargo test --release --locked --offline -- --exact preview::scene::orthographic::survey::surveyed_hall --nocapture`. Registry seed manifest SHA256 `eeb31a325c2355baa50541a4eac1e962c4381194f82c92c713d16297533d8443`, 4426 files. No local products seeded. Stock release test executable `94f499a18fca8411089d5b60dd51ec94f7b1de68edb3d8716bc654760b8e605f`.

## Disposable specimens, SHA256

| Specimen | Patch | Executable |
|---|---|---|
| projection | 0c9ff530230ee1158886aa8ad6dc6e218fd446469af6b04574804ce07eecea94 | d8d9958ee235310edf890f1c88f386f320e222308dc5d4b2ecfbbb84ea4a7f00 |
| grade | b85e42c5ac0106a697d6102ed15287e8f8d41a7b62dd2dad0a8798147d4e359e | 16d64a173eff9b6c61f8d38c75651fdd4317d1a3ed0ab3db76a4f30a09cb9129 |
| depth | 3dca3023b4d1b632e952966913a345f5f2b2df3b7ae3291aa5c8c410abe4e9d4 | e5f1562ef4b1f290a11c2fac084dd6d89344c669a0e8622cb4fa59b3e3117eab |
| pixels | 45a66dcea41486effaa8178c8f2b36bd98be15ee3d4a87ebce96f77b01ca939c | 3953ecfd94b3ef1f4a595927e819a2d4c613f9ff91a202ded31485ff70278dd0 |
| resize | 4e258976d0e86666109c41ae61df864ad89b616cab57bdbf513abd5aa6cce4ad | ff1e5255806441d426a67c7b724083e582362d0c2f4d435543f0e6d0b2e00e30 |
| cycle | 98a036259b90f896f96243186eddee8a986cdd703bb7f8586bb7a4d51022af46 | 67d8eb97a58946f98c95e5c403799f70b3b89e525c8aa58084290ddc291d7bd1 |
| survey2 | abfe7c21e41aaf97f0ef4f8ffcb4ef138b7fba1364b0df35fc4b4ab5fe74628b | 1f0bd0d7b01a7e9a8d88e22bc8cf30e15addf673a1c58f34adc3246fc7cbe10d |

## Private native input

Stock tools/native-check.py with custom steps on private headless Sway, virtual keyboard and mouse, disposable copies of the same project. Dark theme, grid and generated walls on, elevation 0, pose 0.5,0,28, north-facing Start #21, fresh configuration, no random seed. Sway GLES2, Vulkan on Intel Iris Xe TGL GT2, Mesa 26.3.1-arch1.3. The actual baseline ran stopped Preview. The comparison uses the clean older binary described above. Full images are in pairs/report.html. Input logs and raw PNG hashes are indexed in manifest.json. The counts below use any unequal RGB channel, including subthreshold changes.


## Matched pairs

| Run | Window | Scale | Stopped changed pixels | Play / step / Pause changed pixels |
|---|---|---|---|---|
| a | 1280x720 | 1.0 | 990 | 0 / 0 / 0 |
| b | 1280x720 | 1.5 | 2182 | 0 / 0 / 0 |
| c | 1366x768 | 1.0 | 990 | 0 / 0 / 0 |
| d | 1366x768 | 1.5 | 2271 | 0 / 0 / 0 |

All full-window changes on startup and after Stop were confined to the new button. Space, Up, Space, then a real Stop click produced the same settled first-person images and actor markers. The player moved from #21 to #22 facing north, revision 0, on both releases. The candidate also repeated Play, step, Pause and Stop after returning from Geometry on the edited map. The older app had ordinary Preview only.

I inspected the native images at each size. Front shows the upper stack on the left, a teal step face, a rising wall silhouette and a gold door with a gray wall through its opening. Side puts the western doorway on the right. Top puts the north corridor above the ramp and shows the lintel rather than an opening. At 1280×720 scale 1.5 I also sampled the actual PNG from the projected metre coordinates. Front had gold jambs at (1189,294) and (1229,294), gray through the gap at (1209,294), gold lintel at (1209,258), teal step at (910,312), empty space at (1021,232) and generated wall at (1097,232). Side and Top had the expected door, wall and floor colors. The numeric depth comparisons came from the independent Rust survey.

All four scales and sizes showed three distinct views and a pixel-exact return to Front. The right divider narrowed the dock, and the horizontal divider shortened it. The controls still cycled and returned to Preview, and Geometry reopened at Front. At the narrowest width the stopped header buttons abut but both labels and hit targets worked. Tab traversal focused Front and Side, then Space and Enter activated the direction buttons without Play. The focused button was reached with 23 Tab presses in the initial four-map layout. A drag inside the rendered image and unfocused Space/Up left it unchanged. Tab and Enter opened Loft, Empty, Deck and Hall. Loft replaced the Hall picture despite shared IDs, and the two unavailable maps showed distinct messages without stale pixels. Single Map List selection changed the Inspector while leaving Hall active.

### Model and input receipts

- A began with two ordinary floor edits, one Undo, a two-floor/one-side selection and a rotated copy. The saved revision 1 SHA256 was `986544f037b2e050f51b4b9bb0424078566aef241739005ef7d04c43b95b52c0` before and after views, and again after traversing revisions 0, 1, 2 and back to 1. The selected region, active Select brush and elevation were still visible. Paste preview showed 90 degrees. Actual placement produced #84 and #85 at (6,1) and (6,2) with the original north wall rotated to east. The clean in-memory tests separately checked exact clipboard, orientation, selected object, history models and absent walk.
- A held Wall stroke disabled the dock and committed a real west wall on release. A held marquee also disabled the controls. Tab and Space opened the File menu during that attempt. I closed it and verified a fresh paste, with disabled direction and return controls, no mode change on click and a successful placement. A pending numeric value of 2 was discarded on leaving the field, preserving 0.0. Find by ID retained 21. An open menu prevented a direction change. A new click worked. Pressing Front and releasing over Preview, Escape during a press, a private Sway focus loss and a held press while switching Hall → Loft → Hall all left Front selected. The switch used Tab and Enter, so this case combines keyboard cancellation and map switching. The clean workspace test isolated map changes. Recovery accepted a fresh click.
- D changed south door #102 on floor #50 into a wall. The Front picture changed by 2470 pixels, Undo matched the original image and original save exactly, and Redo matched the wall image and save exactly. The wall save was `f33b9941196e7e568cb9201e2bf1f66afbd1d65e6ee0fbafb8f0330e2ee2e7fb`. B and D retained the original fixture bytes after cycling, resizing and switching maps.
- In C I missed the divider by three pixels during expansion. The drag began in the map at x=1196 and added eight floors at z=−4. The trace and snapshot named view-only.json in that run are evidence of a paint, excluded from read-only claims. Undo restored the original floors and retained allocated IDs. Redo restored the exact painted model and another Undo matched the first Undo. The calibrated x=1199 divider worked. A separate C view-only run on a fresh copy verified all three short views, expansion and identical initial and saved bytes. The final raster differed from the initial by one physical pixel in each dimension after resizing.

Native result and action logs cover ten runs, including the additional C resize check and the stock smoke. All 225 capture hashes were recomputed. I retained the raw diagnostics and original captures. For publication use the verified pairs, the clean screenshots before any save message, the sanitized report and the capture index. Save notifications can carry local paths, so keep raw session logs and screenshots with those messages private.

## Final stock smoke

The last execution check used `tools/native-check.py desktop/target/release/bdrpg-editor <fixture> <new smoke directory>` with no custom steps. Exit 0, status passed, reason null, step 4-zoom. At 1280×720 scale 1 it saved one additional floor (23 → 24), panned it by (45,30) and enlarged it around the pointer. The stock helper set its own empty-column pose. The exact captures are below.

## Smoke captures

| PNG | SHA256 |
|---|---|
| 0-start | 956ccd5d5c5710ff7b8c68fcf8d5242166ac9a433aef04f7fee0955c3d1642f4 |
| 1-empty | 956ccd5d5c5710ff7b8c68fcf8d5242166ac9a433aef04f7fee0955c3d1642f4 |
| 1-paint | 318b513738401a97262f55eef5d916757c7238d86dce0f656b59f0c4620cbc14 |
| 3-pan | 4556491ad8817d7dea087a6e1b82a8c68533bc219115492d17dc945b309d7b11 |
| 4-zoom | 68939e3e6f48ff16f887197819d72c96f45934b6bef12f1d678e62e03601db3d |

## Findings and limits

Critical 0, High 0, Medium 0, Low 0. No remaining product findings in this issue. The review covers the specified desktop slice. Hardware gestures and physical display checks remain owner-only. No claim about all of P3, Bend or unrelated persistence changes. No external writes, branch modifications or cleanup. The reviewer retained the builds and disposable controls at the owner's direction. Live refs were rechecked after the final smoke and the trial remained clean.

**PASS**
