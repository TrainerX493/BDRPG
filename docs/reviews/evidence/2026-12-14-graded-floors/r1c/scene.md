# Wall contact and alternating floor colors

The approach at `b8a474cdf9f19573587e54a246f96527f400d4f3` had a continuous floor and straight wall tops. At the two grid joins, though, each next generated wall still had a rectangular base that was too high. Both marks at the inside foot of the wall followed those joins in the original editor, including the oblique views. This was not just pixel aliasing.

The default example has centers at 0, 0.15 and 0.30 m and a 2 m floor spacing. At the joins the continuous plane is at 0.075 and 0.225 m, while the next wall starts at 0.15 and 0.30 m. Up to 75 mm of the existing floor can be visible below that wall. At the 1.5× approach the error projected to roughly one native pixel, more when enlarged. The outer wall crest is a separate check.

The change in `2d23ed84f4e20b099746f48e0b067faf6976f93a`, tree `1e2b8d6d11560703702886e313d17fa7421aeee4`, is confined to Preview's scene and generated-wall finish. An inside face meets the true plane only on a qualifying, isolated continuous run. It adds no solid block. The exterior, actual openings, stacks and passages below keep their prior geometry. The existing two floor colors now alternate at the grid boundary on the same inclined plane. The renderer does not subdivide the floor into landings to color it.

## Focused checks

The original material and contact checks failed before the correction. On the correction the worker ran these commands serially with the project's locked offline desktop toolchain, two jobs and a 6 GiB limit:

```sh
cargo test --manifest-path desktop/Cargo.toml --locked --offline preview:: -- --nocapture
cargo clippy --manifest-path desktop/Cargo.toml --locked --offline --all-targets -- -D warnings
```

All 58 Preview tests and Clippy passed. The cases include both directions, both cutoff sides, inside and outside views, a point below the ramp, both flanks, a mixed finish, an authored opening, a stacked approach and continuous visibility along a uniform lane. A deliberately low diagnostic eye is not the gameplay camera. The normal eye offset remains 1.65 m.

## Real views

The pre-change diagnostic run used the clean `b8a474c` editor, SHA-256 `d66651fb5453248b6ca894f76de59dfbab778c63a2e3db9b9fa443d2d70d9b24`. Its native tour recorded 100 lane frames and 10 frames from a separate synthetic perch. The views with a rotated camera include the ordinary turns through about 23° and manual look around 24° to each side. The west-facing perch checks the **outer crest**, not the inside base. Neither a single center view nor a side silhouette establishes the full contact.

On the clean integrated `5679293a65d02e9c6f0bb827dcc42a39bdfb783e` release, SHA-256 `8b5c820b109b168ac2a3b9997e9ec4b604f518c182e123b341c88af058784311`, all 100 lane and 10 perch poses exactly matched the original traces. SHA-256 of each LF-terminated trace:

- Lane: `d3b5081750e1a492521042be2a80b2c5bb66cad5f1ada00bb2f21d4a3822cf78`.
- Perch: `612f80dd45fcbf461951169ebbc8fbbb1ff36cc73b3aae068a150ce55d73292b`.

Look at the inside contact in lane frames 0, 3, 21 and 42, then downhill in frames 87 and 90. The old wedges under the walls no longer appear and both colors are visible. Ordinary pixel quantization on diagonal lines remains. All ten exterior perch Preview regions matched. [Camera inputs and matched native captures](https://github.com/TrainerX493/BDRPG/tree/9cd3ec06b4815c4616c8fa468f91f7f4886279ab/pr-111) include both synthetic projects and the two tour scripts. A launch from the separate perch does not mean the player flew through a wall.
