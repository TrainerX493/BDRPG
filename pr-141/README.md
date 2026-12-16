# Paused Preview Teleport: exact stock mouse comparison

Open `report.html` to compare the original 1280×720 screenshots side by side. They use stock release binaries, the same disposable graded Landing project, a private headless Wayland compositor, and identical left-pointer coordinates. The before build is the PR merge base `6ac8fcc116764d7f8cd464a2aa355b240533b50d`. The after build embeds the exact PR head `65f97fec54927ddcbf74267b406645f1c4619986`.

- On the old build, select Outliner Tile Space #2 and click the matching empty point in the Preview controls: the actor stays paused at Tile Space #1, facing North. The old build offers no Teleport while paused. Its stopped `Play here` control is separate.
- On the new build, the actor is still at #1 while the Teleport button is held. On release it is at Tile Space #2, still paused, facing North. The gold marker and Preview view change; there is no further marker movement in the settled frame.
- Stop shows the same authored Start (Tile Space #1) in both builds. The full Stop screenshots match byte-for-byte, and checking the disposable project before and after confirmed its bytes were unchanged.
- The existing orange diagnostics are about traversing the route, not whether the actor can stand at the selected point. They are visible in the unaltered originals.

Only 1280×720 at app UI 1× is qualified by this package. The older 1366×768/UI 1.5× snapshots qualify earlier revisions only. The sampled release was roughly 116 ms after button-up, not necessarily the app's first draw. The fixed-position virtual pointer does not verify physical devices, physical scaling, touch, keyboards/accessibility, or general canvas gestures. `observations.json` records the specific readbacks; `traces/` records the input and screenshot timing. The original no-input opening was sampled once at 5.002 s after window focus and geometry validation. No binary, compositor logs, or personal project data is included.

Astra 6.3 / Dots Codex
