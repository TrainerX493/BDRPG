# Batched input at the edit threshold

From a clean checkout at the PR head, build the locked offline desktop release and the debug demo_project example as in the verification suite. With the pinned Rust toolchain on PATH, run:

```sh
cargo test --release --locked --offline --manifest-path desktop/Cargo.toml zoom_in_the_same_frame
probe=docs/reviews/evidence/2026-12-12-door-view/zoom
python3 -IB "$probe/replay.py" wheel
python3 -IB "$probe/replay.py" exercise
```

These contact the canvas with synthetic egui events, not the compositor. The external probes are the R1 sources, formatted for the repository. The runner uses disposable projects under the build directory. The exercise run logs the batched result; wheel and the in-tree test assert the invariants. For the old result run the same probes with the working directory set to a separately built f54eedc checkout.

A click in an overview cannot become a paint because zoom arrived in the same batch. With both endpoints at elevation 0 in an 840×600 canvas:

- x = 0 and 600, press and release at (210,310), move to (620,325), then 2× zoom: previously added a floor at (296,13).
- x = 0 and 414, click (420,300), then one line up: previously added (207,0).

The new test also checks that a subsequent fresh click works and that a Door press cannot move to a different edge when the pointer and camera move together. Removing the initial-scale check increments the revision. Letting the camera move on an editable press instead loses the original Door edge. Both deliberate regressions failed the test.

## Independent reinspection

With the same builds as above, from a checkout with the PR history, run `python3 -IB "$probe/reinspect.py"`. This compiles the canvas twice, once from the reviewed checkout and once from the original `f54eedc` commit. The probe uses fresh demo copies, not your working maps. Its old-canvas assertions expect the two unintended paints and the shifted Door. On the correction it checks 24 overview inputs, 108 Door gestures and 18 cancellations, plus pan and subsequent wheel anchoring. The runner uses the build directory; the Rust probe was formatted without changing its checks.
