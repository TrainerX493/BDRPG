# Preview blank while the view moves (#408)

## Cause

A changed egui picture is a new image for bevy_egui 0.43.1 each time: `update_egui_textures_system` (`PostUpdate`) adds the image and points the picture at it. The renderer hears of a new image only through `Assets::<Image>::asset_events`, also in `PostUpdate`. bevy_egui doesn't order the two. When the events go out first, the renderer gets the image one frame after the frame that draws it. That frame has no texture to draw, so it skips the picture. While the view moves, every frame changes the picture, so every frame is blank until one more is drawn after the movement.

Which one runs first depended on the systems of the other Bevy plugins. #402 left many of those out, and the order flipped. Bevy marks `Assets` as allowed to be ambiguous, so its ambiguity check doesn't report the pair.

The editor now sets the order (`draw_new_pictures_at_once` in `desktop/src/main.rs`). No dependency or feature changes, so #402's shorter build stays.

## Samples while the view moves

Blank pictures out of all samples in 0.5 s after each press, on private headless Sway, 1280×720, scale 1, llvmpipe (Mesa 25.2.8), release builds. A sample counts as blank when Preview's 344×194 picture is nothing but the dock's background.

| Movement | Before #402 `2b1ebd3a` | #402 alone `1c65b0e1` | Master `052fa724` | Fixed `f8184f66` |
|---|---:|---:|---:|---:|
| Walk, 2 steps | 0 of 58 | 34 of 58 | 33 of 54 | 0 of 56 |
| Up against a wall, 3 times | 0 of 84 | 37 of 84 | 40 of 85 | 0 of 85 |
| Turn right, then left | 0 of 59 | 24 of 58 | 26 of 58 | 0 of 58 |
| Drag to look around | 0 of 15 | 12 of 15 | 11 of 15 | 0 of 15 |

So the fault isn't special to a wall, and it needs no real graphics card.

Geometry's picture had it too, and the same rule covers it. The independent review sampled it with [`r1/geometry.py`](r1/geometry.py): on master 28 of 30 were blank while dragging and 13 of 15 while zooming; with the fix, and before #402, none were.

```sh
tools/native-check.py EDITOR docs/reviews/evidence/2026-12-30-preview-blank OUT --steps docs/reviews/evidence/2026-12-30-preview-blank/motion.py -- --view 0.5,0.5,56
```

`project.json` is the issue's fixture with three more floors, so that there is somewhere to walk.

## What catches it now

| Check | Without the fix | With it |
|---|---|---|
| `picture_tests` in `main.rs` | fails: frame 1 draws an image that the renderer hasn't heard of | passes |
| `tools/native-check.py`, new step `5-preview`, at 1280×720 and at 1920×1080 with scale 1.5 | fails: blank in 17 of 36 and 11 of 22 samples after Up | passes, 0 of 73 and 0 of 44 blank |

GitHub's release job runs that native check on every editor change.

## First pictures

`first-picture.py` watches the first Play and a second editor window as it opens, 4 runs each.

- **First Play:** on master the picture came, went blank and came back in all 4 runs, for 33 to 82 ms. With the fix it never went blank.
- **Window opening:** the window is black for 29 to 68 ms on both builds before the editor's first frame. That is a separate matter: a frame drawn before the render pipelines are compiled is black (#248). The build before #402 has it too: 397 ms in one run and 49 ms in the review's.

Not checked here: a real graphics card, X11, Windows or macOS, and a first start with no shader cache.
