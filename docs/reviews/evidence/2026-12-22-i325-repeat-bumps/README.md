# #325: held nudges repeat whatever blocked the step

Before is `master 13e4bbcd`, after is `f1862488`, both clean release builds (`cargo build --release --locked --offline`). SHA-256: before `91b8a8c05bb2d33ffb5bfd4347dc58ba5c11a7871193c442c9b56e7bdde8d36b`, after `954cb08e0dedeac5f8382d1b03b7f2194625f4744ce812eeea6c51d73899f2e3`.

**Setup:** private headless Sway (1366×768, scale 1, gles2 renderer), Intel GPU through its Vulkan driver, dark theme, 1× speed, default shortcuts. The project is Lantern Abbey from `examples/demo_project.rs` with `door_height_mm` changed from 2200 to 1799, so Door #1 is 1 mm too low. `seat.py`, `sway.conf` and `points.json` are the unchanged [#118 files](../2026-12-22-i118-hold-forward/). `python3 drive.py CASE before|after` needs them, `low/`, `editor-before` and `editor-after` beside it.

Each run holds one real key for 3 s and samples the Preview about every 12 ms. `timeline.jsonl` lists when the picture left its resting frame.

| Held key | Before | After |
|---|---|---|
| Down at #288, wall behind (`back`) | 1 nudge | 12 nudges, 259 to 274 ms apart, none after release |
| Up at #242, low door ahead (`door`) | 1 nudge | 12 nudges, 257 to 295 ms apart, none after release |
| Down at #242, clear step behind (`clear`) | one step, to #265 | one step, to #265 |

A step takes 240 ms, plus the update that ends it and the one that starts the next.

**Mutations** (`mutate.py WORKTREE`, output in `mutations.txt`): each of eight changes to the new behaviour fails at least one named test. M1 is the wall-only rule from #305.

**Not shown:** 0.5× and 1.5× speed in the running editor (tests cover the timing), scale 1.5, the light theme and macOS.
