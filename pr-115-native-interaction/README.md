# PR #115 native check, 2026-12-20 (Claude thread)

Editor (sha256 in editor.sha256): release build of 9388ac2 (clean detached worktree), `cargo build --release --locked`, CARGO_BUILD_JOBS=2.
Host: Ubuntu 24.04 cloud VM, no GPU. Sway 1.9 headless, WLR_RENDERER=pixman (gles2 fails: no DRM device).
Editor adapter: llvmpipe (Mesa 25.2.8), Vulkan. Window 1280x720, scale 1, dark theme.
Fixture: `cargo run --release --example strata_project` at 9388ac2, copied fresh per run.
Input: virtual pointer from the #160 harness seat.py (unchanged), driven by tools/accept.py.

## Acceptance (runs acc-1..3, byte-identical frames)
Launch `--map 1 --scale 1 --elevation 0`, wait for a frame with >100 colours, settle.
View -> hover Compare with map -> B1F Gallery: reference bar and hatched overlay appear.
Show off: overlay hidden, legend says Hidden. Show on: overlay back.
Active map 1, Revision 0, Saved throughout; project.json byte-identical to the seed after close.

## View menu timing
The menu opened in every try: click after settle, click on the first editor frame, click during
the black gap, move+press+release in one write, press+release in one write.
A frame 50 ms after the click shows View highlighted with no menu yet (view-50ms-after-click.png);
the menu is drawn on the next frame. A screenshot taken that soon looks like "the menu didn't open".

## Startup black frame (separate issue)
Runs 2-4: Sway grey until ~0.65 s, then the editor window all black for 0.13-0.26 s, then the editor.
Run 1 (cold): black at 2.9 s, editor at 3.3 s.
