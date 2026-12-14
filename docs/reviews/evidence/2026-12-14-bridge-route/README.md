# Walking under a bridge and back over it

Culvert Crossing is a small original map made for this demo. A culvert runs east along row 3 at level 0. A deck crosses it at level 12 (3000 mm), and Tile Space 135 sits directly above Tile Space 35 at cell (4, 3). The [tour script](../../../../fixtures/bridge-tour.json) (seed 1213) walks under the deck through 35, climbs the stair from 39 to 119, comes back along the upper walkway and crosses the deck through 135. Lantern Abbey, the editor and the renderer are unchanged. Master has no bridge map, so there is no before recording.

Recorded at `5c3fac4` plus the tour-turn change in this branch, with a release editor built from the unchanged `desktop/` (it reports `cd838eba`, dirty). Linux, Xvfb 1920×1080×24, Vulkan on Mesa llvmpipe 25.2.8 (LLVM 20.1.2), editor at 1366×768, scale 1, dark theme, color elevations on, Map View at elevation 0.

## Replay

Use fresh output paths and a newly generated project. From the root, run [command.txt](command.txt) through the two normal takes, stopping before the low-deck section (drop the `xvfb-run … env VK_ICD_FILENAMES=…` prefix on a machine with a display), then:

```sh
for file in trace.jsonl tour.mp4; do cmp ".evidence/take-1/$file" ".evidence/take-2/$file"; done
cmp .evidence/take-1/trace.jsonl docs/reviews/evidence/2026-12-14-bridge-route/trace.jsonl
cargo test --locked --test bridge_route
tools/verify.sh
```

`--compare` printed "Trace identical". Both takes have 190 frames at 12 fps (15.833 s) and the same peak eye movement per sample, 0.8367 m ([metrics.json](metrics.json)). That is a repeatability check, not a speed claim.

| Frame | What to verify in [trace.jsonl](trace.jsonl) |
|---:|---|
| 1 | Turn right to face east along the culvert. |
| 37 | Walk 34 → 35. The actor is on Tile Space 35, centre (9, 0, 7) m, under the deck. Permission true. |
| 91 | Stair 39 → 119. The actor rises to 3 m. |
| 163 | Walk 125 → 135. The actor is on Tile Space 135, centre (9, 3, 7) m: the same x and z as frame 37, 3 m higher. |
| 181 | The tour ends on 155, beyond the deck. |

Every move asks permission once and gets true. No link joins 35 and 135 directly; the only way between the levels is the stair.

| SHA-256 | Artifact |
|---|---|
| `b20ee2bde2ea8f42c0d9cdeaf52644546e63b74b8359fe7a5de6b4bf2a02388c` | Recording editor |
| `20bf4fe01fb92397918d6dbea0297416223ddf93610e5afa4c527547170784e4` | Generated `.evidence/bridge/project.json` |
| `a9af62f5ab416e2ff96d17b0cdc4ca740c8315e9b478e8906723b2f49490f46e` | `fixtures/bridge-tour.json` |
| `859ce10d076b3e169cdc9d522e3a6eb263c4d2161d3b56bc5959c683269ef0e7` | Both traces |
| `41cb26888684e40710edbfbfba4877c45b85465ad6fbe9b763b87282601c8d5b` | Both MP4s |

Driver and encoder differences may change image or video bytes on another host. The trace should not change.

## Too-low clearance

In a **new** `.evidence/low-bridge` directory, copy `.evidence/bridge/project.json` as `project.json` and change only Tile Space 135's `"level": 12` to `"level": 7` (sha256 `9d32566c23dc92af09bd7fbf3bb7fb2f460f1261e96371d519878eb820f1e9a7`). The deck then sits 1750 mm above the culvert floor, below the 1800 mm body. Record it with the last line of [command.txt](command.txt).

In [low-deck.jsonl](low-deck.jsonl) (sha256 `f0127fca7fd401f6909260a5550820f942cc0411f9723f6921cc2c8c072241f2`), frame 37 is step 34 → 35 `blocked` by the deck's generated west wall at level 7, with permission `null` (never asked). The actor stays on 34 and every later destination is `missing`. Frame 40 shows "Blocked #34 to #35 … No room to stand · #35" in Diagnostics.

`tests/bridge_route.rs` covers the same boundary in the kernel: level 7 blocks before permission and marks floor 35 obstructed by slab 135; level 8 clears; a 3000 mm body clears the level-12 deck and a 3001 mm body is blocked. With generated walls turned off, the same boundaries hold and the verdict names slab 135 itself, so the check does not depend on the deck's side walls.

## Checks

`tools/verify.sh` passed: 162 Rust tests per workspace profile (158 before plus 4 new), 39 Workshop checks, the walk routes including the new bridge walk, and the scratch-cleanup fixture. `cargo clippy --all-targets -D warnings` passed for the host and `wasm32-unknown-unknown`, and `cargo fmt --check` passed.

In a disposable checkout, apply one row of [mutation-controls.json](mutation-controls.json) at a time to unmodified sources (file, unique original text, replacement) and run `cargo test --locked --test bridge_route`. Each failed exactly the tests listed in `caught_by`, and all four tests passed before each change. These are targeted controls, not a mutation score.
