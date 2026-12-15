# Independent R1e UI probe receipt

The exact source, tree, evidence and release digests are in verification.txt. The local Git comparison is against the pr-111 subtree, not an HTTP check. No implementation files changed.

## Replay the deterministic controls

Use a new detached, clean scratch checkout of the candidate. Keep this receipt in P and the frozen R1e input-control directory in F, both outside the checkout. Use the locked offline toolchain (rustc 1.100.1 here), default features, no live desktop or clipboard. The earlier R1d commit must be available locally for the boundary variants.

```sh
export CARGO_NET_OFFLINE=true CARGO_BUILD_JOBS=2 CARGO_PROFILE_DEV_DEBUG=0
cap() { systemd-run --user --scope --quiet -p MemoryMax=6G -p MemorySwapMax=0 -- "$@"; }
cap bash tools/verify.sh
cap cargo fmt --manifest-path desktop/Cargo.toml -- --check
cap cargo clippy --manifest-path desktop/Cargo.toml --all-targets --locked --offline -- -D warnings
cap cargo test --manifest-path desktop/Cargo.toml --locked --offline
cap cargo build --manifest-path desktop/Cargo.toml --release --locked --offline
cap bash tools/verify-desktop.sh

mkdir -p .evidence/fixtures
cp fixtures/door_and_shortcut.rs .evidence/fixtures/
cap python3 -I "$P/stage.py" "$F"
probe() {
  name=$1
  shift
  CARGO_TARGET_DIR="$PWD/desktop/target" cap cargo test --manifest-path ".evidence/probe-$name-r1e/Cargo.toml" --locked --offline -- "$@" --test-threads 1 --nocapture
}
probe keys review_r1c_ check_r1d_ indep_
cap python3 -I "$P/bound.py"
probe bound workspace::tests::boundaries
cap python3 -I "$P/adapter.py"
probe adapter workspace::tests::adapter
```

Stock results: verify.sh passed including 224 workspace tests per profile, 24 Workshop and 15 Workshop UI tests, host and Wasm linting, and signed-source checks. Desktop fmt, Clippy, 163 debug, 163 release, release build and verify-desktop.sh passed including the expected failures in its two picker negative controls. This is not a fresh formal proof or a performance measurement. The initial private harness builds lacked the copied preview fixture and used the wrong optional string fallback type; corrected only in the scratch probes. The original raw-log digests include both failures. No product error is hidden by those setup retries.

## Read the receipts

- widget.txt: 8 test functions. 4,820 display, directed-range and revision checks cover 241 tenths in both directions at two scales and five positions. They do not assert 4,820 paints. ROW contains 47 sequences × 3 delivery modes × 2 scales. m0 combines keys and a map gesture, m1 settles the grouped keys then clicks, m2 splits tokens and pointer phases. Except for the sentinels below, each ROW requires exact tenths, first Floor #1 or Fill #9, one revision and matching undo/redo IDs. The display at m0 is intentionally not sampled independently of that update.
- ROW want=999: rejection, no authored edit. 998: refusal required if invalid departure and click share an update, not on a later separate click after the field reverts. 997: observation, not a passing oracle. A=select all, R=Shift+Home, U/D=Up/Down, T/ST=Tab/Shift+Tab, p=synthetic Paste, B=Backspace, Sp=Space. The earlier 96 order and 160 typed cases pass. All 162 MORE agree. The 8 of 246 R1D differences use '<' pointer before keyboard in one raw update. They are retained, not counted as passes or evidence of physical arrival order. OPEN and HOVER are exploratory observations.
- direct.txt and adapter.txt: the same 272 state observations per delivery method, identical after removing the row label. The adapter uses synthetic Bevy WindowEvent::KeyboardInput and runs the production frame-start and keyboard conversion systems before handing the resulting packet to the control. PACKET preserves the exact ordered output. No native Tab was delivered. The fixture settles a typed 3 on a zero-height empty map and leaves the spinner focused. split=false delivers all bracketed keys in one update, true separates tokens. No pointer in those packets. The test checks that the map remains floorless and that any changed wall setting undoes and redoes. These are observations, not assertions that unwanted revisions are correct.
- workspace uses the complete production workspace and shortcut route. e and d use the R1e and R1d fields, respectively, with the same adjacent checkbox. base places the integer DragValue setup from the base beside the checkbox in this harness. The Session is the candidate in all four. This is not execution of an old binary.
- boundary.txt isolates the full workspace cases and later first-Floor results. Compare [Sp T] to [T Sp]; [Enter T] to the split case; and [A 6 Enter T], [U Enter T] and [U T T] to their split cases. Only suffix activation should reach the checkbox. A split key sequence is a control, not a recommendation to depend on a particular typing speed.

## Synthetic release observations

Only fresh, private headless US-keymap sessions, using disposable synthetic projects. The driver and raw compositor logs are excluded. setup.txt, interactive.txt, live.txt and extra.txt are data recording each independent sequence; native.sha256 identifies the retained original 108 application images, not deterministic image hashes promised on other machines. launch starts a fresh instance; lane* is a read-only copy of replay-fixture/legacy-lane, ring* is replay-fixture/ring, fresh is a new, previously unused synthetic folder. The app settled for 2.3 seconds. m is pointer x,y; k is a US evdev key number and state; b is mouse button (0 primary, 2 middle) and state; w is a wheel input. The last column of input rows is the delay in seconds; 0 is no deliberate pause, not a guarantee of one frame. shot names the capture after moving the pointer aside. Do not replay these inputs on any user seat or existing project.

Independent inspection, 1280×720 at 1× and 1366×768 at 1.5×:

- digits, in ID order: 1, 6, 10.4, 2.4, −0.4. order: 6, 6, 6.1, 5.7, −1.4. Both are Inspector readbacks, not inferred only from text. No tile on 1.29 or ±12.1; ±12 clamp. #9 on first ring Fill at −0.6, revision 1→0→1. Extra controls include focus vs Wall/Floor shortcuts, a horizontal drag to 0.6, zoom/pan, stacked −0.5 and 0.5, muted elevations, invalid loaded 13, a dormant multiple-rise preference and a low overhead obstruction.
- Live: paint the three centers 0, 0.6, 1.2 and two flat approach tiles. Set Start #1. Inspect #1 and #2, toggle Smooth, undo/redo #2. Compare Play here on #5 before and after. Play from #1, Up, Left, Right, Up, Down, Down. Observe #1, #2, #2, #2, #3, #2, #1. Check the warning before the sole create, then reopen that copy and inspect #2. Focused Up adjusts the brush; after Escape a fresh Up moves to #2. No subsequent save.
- Use the respective synthetic tour sources and --size 1366x768 --color-elevations on --scale SCALE --tour SCRIPT NEW_OUTPUT. legacy: archived standard-project.json/standard.json at 1; bridge and abbey: stock bridge_project and demo_project example outputs with fixtures/{bridge,abbey}-tour.json at 1; lane and perch: replay-fixture/diagnostic-{lane,perch} with {lane,perch}-tour.json at 1.5; copy: the single created copy with copy-tour.json at 1.5. For verify.py supply the archived 64-frame tape directory, the pinned pr-111 asset directory, a directory with legacy/bridge/abbey/lane/perch capture subdirectories, and a directory with the live captures, lanegrade, fresh and copy. It checks 501 pose/sidecar/PNG triples, supported eye positions on lane and copy, the copy contents, legacy bytes, eight dock crops and 36 shared-edge readbacks. assets.py takes a staging root with r5/asset, r5/body.md, review-evidence/r1d/independent-ui/native.sha256 and the evidence Git object available locally.
- This review checked the first-copy behavior of the stated pin only. Subsequent normal Save with outside-change refusal needs separate implementation and review.
