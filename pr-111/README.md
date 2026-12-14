# BDRPG #111: R1c native evidence

**Exact builds.** Existing-map base: `a553bb85db7043ac52cc24bfbee22d78d5fda7a0`, default editor SHA-256 `50aaa142a2b9a2a54bb0d9a1b414398516cd94f5f1ac35e1ea4578745e1fc2c5`. First-click before: `8927b57b695cff70c757e132d9d7af97ec0837b5`, tree `6d8a5aa042e55fd5ed1c91bdaaa71c7055a3e00b`, default editor SHA-256 `d2b92b1061df696d514e574448036df9b2b1a9f6f13f075a804899e072e02ab3`. After: `5679293a65d02e9c6f0bb827dcc42a39bdfb783e`, tree `5fe0985a7bd86c188aa1aeeb49bfe994092ed749`, default editor SHA-256 `8b5c820b109b168ac2a3b9997e9ec4b604f518c182e123b341c88af058784311`.

Use the pinned Rust toolchain with `cargo build --manifest-path desktop/Cargo.toml --release --locked --offline`. All native captures use default build features in a real editor window on isolated Sway headless Wayland (GLES compositor, system input disabled), Intel Iris Xe TGL GT2 / Vulkan, Mesa 26.3.1-arch1.3. No physical desktop input, editor network transport, or external renderer was used. Only synthetic fixtures were used. Raw captures show the exact editor pixels with no annotations.

- [Grade profiles](grade-profiles/report.html) compares Smooth off/on **in the same corrected build**.
- [Legacy controls](legacy-controls/report.html) compares the corrected build to the existing-map base.
- [First click](first-click/report.html) compares R1 with the corrected build. The R1c Enter controls are in `first-click/controls/`, not mislabelled as R1.
- [Plane and wall crests](plane-fix/report.html) compares exact R1 with R1c at the same normal-eye approach in both finishes.
- [Hashes and checks](proof-hashes.json) pins the exact assets, cases and observed results.

## Typed Up and Down: no Enter

[Typed nudge](typed-nudge/report.html) compares the independent R1b (b8a474cdf9f19573587e54a246f96527f400d4f3) capture with R1c. The 18 original PNGs are byte copies under `r1b-ui-original/`; none show a personal project. The original independent manifest SHA-256 is `46217002965493bc1627307b77901c0bc40b97ed49de5f64815c3ccbe9132212`. Its default Linux release executable used by the independent reviewer had SHA-256 `62fb9bf262a5112861eb49fdcf3cc28897ebe6addb4bf2d193b4ab1809f466c5`. Use fresh copies of `replay-fixture/ui2-lane` (project SHA-256 `2c197c9feb85f0d890c7ba0e3df7964d4f5397e70dbc6b6572bca2c70b76f670`). Use the same elevation and canvas coordinates below. No Enter and no saves. Early test captures identified only two narrow-field OCR limitations: the I-beam could cover digits, and at 1× the reader sometimes missed the decimal in 12.0. Those initial takes were preserved. The complete comparison uses a fresh run with the pointer parked without changing keyboard focus, and reads the endpoint heights independently from authored Tile Spaces in Inspector. A separate luminance-crop OCR check and the raw screenshots confirm the two narrow fields that needed extra readback; it does not alter the shared PNGs.

- Type `5.6`, tap Up once, then paint (0,0). Type `-1.3`, tap Down once, then paint (0,−1). The visible values should be 5.7 and −1.4 **before** the clicks. Inspect #1 and #2 to verify their **authored** values. In a two-tile unsaved session Undo and Redo take revision/number of tiles from 2 to 1 to 2.
- In a fresh lane, type invalid `1.29` and tap Up. The draft remains visible with the exact warning. The next map press rejects it without painting; check both the press and release, zero tiles and revision 0. Type `12.0` then Up and `-12.0` then Down: each arrow leaves its revision unchanged. In this separate disposable session, an actual Floor click at each clamp then authors exactly 12 and −12; Inspector and the raw fields confirm the endpoints.
- In the disposable eight-floor ring, use Contiguous Fill and type `-0.5`, tap Down, and click its center with no Enter. The center should become #9 at −0.6. Confirm it in Inspector.

## First click

Use the fresh disposable synthetic `replay-fixture/legacy-lane` and `replay-fixture/ring` copies. Their input `project.json` SHA-256 values are `d91242710abd5c4b0ab2d09b094a93f21cdca2623c9bc8212ced52df26f7336f` and `7afacd1b393c51593e0c49bc25b44483e1a137c8829fea31abb9e59c1281563c`. No Save is needed. Open each in an independently launched editor with `--view 0.5,-0.5,56 --elevation 0 --color-elevations on` and either `--size 1280x720 --scale 1` or `--size 1366x768 --scale 1.5`. Use dark style and US key events. Coordinates below are window-local physical pixels. Clicks have distinct press and release events, and you can park the pointer away from the canvas after each shot.

| Target | 1280×720 at 1× | 1366×768 at 1.5× |
|---|---:|---:|
| Elevation field | (378,34) | (567,51) |
| (0,0) | (630,428) | (668,497) |
| (0,−1) | (630,372) | (668,413) |
| (0,−2) | (630,316) | (668,329) |
| Outliner | (96,61) | (144,92) |
| Fill | (22,388) | (33,582) |

1. On the empty lane, click Elevation, Ctrl+A, type `-0.6`, wait roughly a quarter second, then click (0,0) **without Enter**. The corrected build must paint Tile Space #1 at −0.6, not the old 0.0. Inspect its elevation; the displayed paint field alone cannot establish where a tile landed.
2. Type +0.6 as `0.6`, press Enter, click (0,−1). This is the original explicit Enter control and creates Tile Space #2 at 0.6. In a separate fresh lane, also type `-0.6`, press Enter, paint (0,0), and confirm the same height as in step 1.
3. Back in the first lane, type invalid `1.29` and click (0,−2) without Enter. Read the warning and inspect the revision on the initial button press and after release. Both stay at revision 2 with two tiles. There must be no third tile at an old height; the third square's visible footprint is unchanged.
4. Open the fresh ring, select **Fill**, leave **Contiguous**, type `-0.6` then click its empty center (0,0) without Enter. A ninth tile belongs at −0.6 on the first click. Repeat in a new instance with Enter before clicking; both corrected results are identical at the center and identify Tile Space #9.
5. Repeat at both sizes/scales. The 20 original R1 captures under `r1-ui-original/` are byte copies of the preserved R1 record. The separate old 1.5× direct Fill capture in the comparison is newly recorded from the exact R1 memento; only that old case was rerun. The R1 warning-and-paint regression is intentional in the before images, not a corrected result.

## Ordinary grade and first copy

Launch the corrected build in a fresh disposable 0.0 lane with the same view. Paint (0,0) at 0, (0,−1) at 0.6, (0,−2) at 1.2; add flat approach cells (0,1) and (0,2) at 0.0. These are ordinary Tile Spaces #1–#5 with no explicit stair/portal records. Set Start to #1 in the Outliner. Compare **Play here** from #5 facing north, first with both preferences off, then with **Smooth uphill** on for #1 and #2. Keep the default 1.65 m eye height and the same pose. The two approach cells only provide a view of both rises; they are not new stair objects.

Stop, then **Play** from #1. Tap Up once and wait on #2 at elevation 0.6 (0.15 m in this project). Turn Left without moving, face north again, take one Up to #3 at elevation 1.2 (0.30 m), then reverse one step with Down and wait at #2. The screenshots under `live/` show the real dock and gold marker. They do not measure live timing. Smooth is a plane through the authored floors at 0, 0.15, and 0.30 m. The flat-bottom body rests at the highest actual surface under its 500 mm footprint; its settled bases are 0.01875, 0.16875, and 0.30 m. The camera eye is 1.65 m above those values. These are physical positions, not edited levels. Stepped still uses horizontal treads and vertical risers.

The two presented wall crests on this isolated ordinary run follow the same straight grade in both finishes, preserving the original bottoms and flat end stubs. The existing rectangular wall collision remains in place, not tilted or passable. At the interior joins the visual crest differs from the original cap by at most 0.075 m for this fixture. Authored walls/openings, gates, stacks, and nearby explicit flights are not reshaped. To see one excluded graded case, use the disposable `replay-fixture/stacked-grade-control` with `replay-fixture/stacked-grade-tour.json` as a normal saved fixture, no edits or Save. At 1366×768 and scale 1.5, its starting #5 North and subsequent turn views are pixel-exact in the native Preview, and the complete trace is byte-exact. That fixture adds a whole floor under #4 and keeps the grade Stepped.

In a separate disposable run after creating the same staged grade, set the source read-only. Press Ctrl+S. Confirm the distinctive **Save a new copy** heading, **Older versions cannot open this copy** warning, and notice that the original stays unchanged. Enter a new relative name inside the existing disposable parent and click **Create copy**. Do not use a path that already exists. Open the newly created copy in a fresh editor. The source must retain its input bytes, the copy must contain the named tenths and intended Smooth preferences, and the Inspector must still read **Ramp North to #3** at #2. There is no later save in this replay and no legacy replacement, recovery, overwrite or migration step.


### Fixture profile and mesh checks

The three authored centers have world `(z,y)` coordinate pairs (1,0), (−1,0.15), and (−3,0.30) metres. The compiled/rendered Smooth top between them is `y = 0.075 × (1 − z)`, with upward normal proportional to (0,1,0.075). The normal-eye test `one_planar_floor_replaces_both_wedges_and_the_middle_landing` samples the actual renderer throughout the interior of this plane; the four-direction test verifies it is thin and does not fill genuine air beneath it. The first-person images are real native screenshots, not a drawing of this profile.

Across the same span both displayed generated crests obey `y = 3.075 − 0.075 × z`. The tested left/right inner faces are at `x = 0.1` and `x = 1.9` m rather than the wall centerlines. The 0.2 m thickness, physical original wall blocks, original bottom faces, and flat outer end halves do not change. The crest tolerance is a rendering difference only, not a wall a player may cross. Unit tests check the two actual inner offsets in both finishes and the old base from both viewing directions, with no cosmetic under-wall fill. The native #3 South view shows the actual low toe joining the flat approach, not an interior landing.

## Matched wall and floor contacts

[Wall contact](wall-contact/report.html) compares R1b and R1c from the same centered, oblique left/right, near-approach, downhill and separately perched views. Use the synthetic `replay-fixture/diagnostic-lane` and `replay-fixture/diagnostic-perch` open-only with `lane-tour.json` and `perch-tour.json` respectively, at 1366×768, scale 1.5. The lane's five ordinary floors and two Smooth flags are identical. The perched fixture adds an unconnected camera floor three cells to the right and only its own viewing opening; it keeps all five grade nodes, all heights, and all participating wall and ramp shapes. The 100 and 10 sample pose traces are exact within each matched build configuration. The outer perch views stay pixel-identical in Preview.

The old rounded joints were not cracks in the floor. The unchanged original wall base rises in 0.15 m steps while the continuous plane reaches the two shared grid faces at 0.075 and 0.225 m; the original physical overlap revealed a tiny floor-color kink from above. R1c uses a zero-thickness inside finish between each old lower wall edge and the exact plane, only in an isolated uniform Smooth lane with two intact generated flanks. The renderer culls it from outside both inner face limits and from below the real floor profile. No solid, gap under the plane, physical collision, exterior crest, or authored opening is changed. The side/profile tests cover both flanks, stacked and authored exceptions, and approach/descending and near-cutoff visibility. Stepped is visually unchanged relative to R1b. Restored alternating floor color samples the existing authored tile parity on the same plane, so the two colors do not create two surfaces or fake risers.

## Scripted checks

Use new trace directories. The graded copy's supplied seed-493 script `replay-fixture/copy-tour.json` visits #1, #2 (including two turns), #3, #2 and #1. Every eye sample is tested against actual support including both descending legs; the old R1 graded route is intentionally not metric-identical. The in-memory controls mislabeling the middle tile or its height must fail. The JSON trace wrapper keeps the original lines and their SHA-256. Join the line strings with LF, append one LF, encode UTF-8, and compare the resulting bytes. The existing maps use the built-in synthetic Culvert Crossing and Abbey demos and scripts `fixtures/bridge-tour.json` and `fixtures/abbey-tour.json` at 1366×768, scale 1, dark style, `--color-elevations on` and no custom camera. The 190 Culvert and 82 Abbey frames use seeds 1213 and 493. The raw traces match the existing-map base; every pair's first-person viewport matches pixel-for-pixel. The saved fixtures were not edited to make the replay pass. Dark/light openings and ordinary paint, pan and zoom were also checked at both scales without saving either legacy fixture.

These captures demonstrate the named cases at two UI scales, including the exact first-click interaction and new-copy reopen. They are not a claim about frame rate, all filesystem failures, imported geometry, physical input devices or every collision case.

