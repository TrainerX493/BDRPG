# R1d independent editor review, #111

Head 73958d1ac9c7d2cc64c04b100cf22e28165a8de9, tree a9f3835f00066bd7c50b2553aaae4805c2b273a4 vs a553bb85db7043ac52cc24bfbee22d78d5fda7a0. Reviewed staged evidence f79e6db28991926675b06968ef21c87769b61904/pr-111; proof-hashes.json SHA-256 9290b938286a682248f8b2c4b35cb5a9b5af262ddcf372e893da3a1604d1fc05 (all 346 entries verified). Candidate body SHA-256 2026d3cb89dfa8db88f979af6dd49b7336556d7897dd9413352235d28f712597.

## Reproduce without a live editor

Use a fresh, clean detached checkout and its pinned offline toolchain, with this receipt as $P outside the checkout. Use default features only. Run the following separately with two build jobs, CARGO_NET_OFFLINE=true, CARGO_PROFILE_DEV_DEBUG=0, normal project memory limits (6 GiB, no swap) and the documented test prerequisites. No tracked source is edited.

    bash "$P/gates.sh"
    python3 -B "$P/widget.py"
    python3 -B "$P/more.py"

The Python drivers copy production desktop sources into a new uniquely named ignored test package and append only the included tests to its existing workspace test module. more.py requires the copy left by widget.py. The observations are not green assertions: inspect the actual rows in observed.txt and extra.txt. The Rust controls assert tool and map undo/redo behavior for successful creations. The unmodified earlier ordered.rs asserts its own 96 expectations. verification.txt is a compact extraction from stock verification. Both expected picker mutants were rejected.

R1D and MORE: every case starts fresh with a focused, settled draft. U/D=Up/Down, A=Ctrl+A, H=Shift+Home (backwards whole selection from end), S=Shift+Left, B=Backspace, T=Tab, p=synthetic paste, R=Up with two repeats. Number strings are individual characters. MORE adds matching physical digit/period key pairs. No Enter unless named. Each sequence ends with the first canvas click. Run 0 batches keys, press and release into one GUI input update. Run 1 batches keys, then a separate click. Run 2 settles each token separately, then splits press and release. Shown is pre-click text (or “batched” where there is no such frame). height is the final tool level; tile is the actual authored ID and level. All levels in numeric columns are tenths; ticks is intended level (999=reject, 998=interruption control, not a level). Revision and undo/redo refer to the map, not text history. Fill starts with an eight-tile ring at −0.6.

**UI-4: stale cursor on growth.** Both scales, runs 0, 1 and 2, unless noted. Settled edits fail too. Examples:

| Draft | Keys | Expected | Observed |
|---|---|---|---|
| 0.0 | A D 1 or H D 1 | #1 at 1 | #1 at 11, revision 0→1 |
| 3 | A U 6 or H U 6 | #1 at 6 | #1 at 6.1 |
| 9.9 | A U 1 or H U 1 | #1 at 1 | #1 at 10 |
| 9.9 | U B 4 | #1 at 10.4 | 1040, rejected |
| 9.9 | A U p1.2 | #1 at 1.2 | 1.20, rejected |
| 0.0 | A D −0.6 | #9 at −0.6 | −0.61, no Fill, revision 8→8 |
| 1.9 | U B 4 | #1 at 2.4 | correct |
| 10.0 | H D 6 | #1 at 6 | correct |
| 10.0 | A D U 1 | #1 at 1 | #1 at 10 |

Pure shrink (including negative sign loss) and re-selecting after the nudge worked. Preserve selection direction and end-anchored positions through formatting; don't force every partial edit to select all.

**UI-5: Tab discards the preceding edit.** With 3.1 settled, U T → 3.1 (expected 3.2), A 6 T → 3.1 (expected 6), U A 6.0 T → 3.1 (expected 6), A 6.0 U T → 3.1 (expected 6.1), for both scales and runs 0/1. These are actual first-click #1 heights. All four pass run 2. T U keeps 3.1 and U Enter gives 3.2. Handle edits up to Tab before focus moves, without taking ownership of later keys or changing cancellation.

Controls only: “<” puts the click before keys in the raw event vector. Because the native backend groups pointer and keyboard separately, its ordering cannot prove physical chronology. Esc and ! model cancellation and window focus loss respectively; the same-batch click is suppressed. OPEN was an unsuitable opening stimulus: its hold can outlast a click and its split control failed too. HOVER corrects this by first hovering and using a one-step hold: text delivered with opening release, before edit focus, is not like typing after opening settles. No separate pointer-order regression is claimed. Tab and Shift+Home were deterministic UI events, not native inputs.

## Native reproduction

Use disposable copies of pinned replay-fixture/legacy-lane (empty v2) and ring on a private isolated headless compositor with US input. Launch the default release editor with PROJECT --view 0.5,-0.5,56 --elevation 0 --color-elevations on, and --size 1280x720 --scale 1 or --size 1366x768 --scale 1.5. Select Floor. Keep Enter out of the sequence. For each of the two runs below use a fresh empty v2 copy. Native timing does not establish a GUI frame split.

- partial: Click the idle 0.0 box, let the automatic selection settle (selected), tap Down (down), wait, type just 1 (single), and click cell (0,0). Observe −0. selected with 1 left outside, followed by 11 in the input and #1 at 11. Next replace the field with 9.9, pause, Up, Backspace, 4 with ~180 ms pauses; click (0,−1). Then 0.0 followed by a burst Down, Backspace, 4 at (0,−2); 1.9 followed by spaced Up, Backspace, 4 at (0,1); and 0.0 followed by spaced Ctrl+A, Down, −0.6 at (0,2). draft0…3 and pressed0…3 are before and after each press. Inspect (0,0) via Outliner.
- selection: Enter 0.0, then Ctrl+A, Down with ~180 ms pauses, wait, type 1, click (0,0). Enter 3 then Ctrl+A, Up, 6 with ~170 ms pauses and click (0,−1). Enter 9.9 then Ctrl+A, Up, 1 without added delays; click (0,−2). Let each initial draft settle before its keys. Inspect (0,0), undo and redo. Both scales showed #1=11, #2=6.1 and #3=10. Undo removed #3; redo restored byte-identical native Inspector captures.

native.sha256 records the original 42 lossless screenshots, kept separately from the text receipt. Initial harness setup attempts (invalid live theme option, cold startup, then a scratch output name collision after six completed tours) were not used for failed phases. A fresh private run completed remaining controls.

## Other checks

- Paint adjacent (0,0), (0,−1), (0,−2) at 0, 0.6, 1.2, then flat approaches (0,1), (0,2) at 0. Set Start #1, Play here #5 before and after checking Smooth uphill on #1 and #2. Undo and redo the second setting. From Start use Up, Left, Right, Up, Down, Down. The middle stop is #2 in both directions. Inspect the older-build warning, create exactly one copy into an absent sibling, and reopen. The fresh v3 has Start 1, smooth IDs [1,2], levels [0,6,12,0,0] and no transitions. The read-only v2 hash is unchanged.
- replay.txt: release tours named legacy (archived standard tape project and script), bridge-tour, abbey-tour (stock examples/scripts), lane, perch, copy (pinned replay fixtures; copy uses the newly authored map). All 501 sidecars and PNG CRCs matched their exact head and trace. Eight running Preview RGB rectangles match pinned images byte for byte. Support comparison uses a 0.25 m half-footprint and 0.075 slope for this lane only.
- check.py RUN_DIR ASSET_DIR TAPES_DIR verifies those outputs with Python/Pillow. Its only portability adjustment passes the archived tape directory as an argument. Supply both archived R1b/ui/tapes JSONL files. The two source streams differ in object order only. The stock legacy tour byte-matches standard.jsonl. Negative controls preserve numeric spelling and detect array and frame changes.
- pixels.py ASSET_DIR independently verifies all 18 shared-edge positions and 36 nearest-enlarged crop readbacks on the staged evidence. pixels.txt records the measured filtered RGBs. Stock scene tests cover the source texture. The independent 552-view scene oracle was reviewed, not rerun in this UI assignment.
