# Compare Layers stays open while you change its settings (PR 295)

[PR #295](https://github.com/TrainerX493/BDRPG/pull/295), found while checking the ordinary samples for #286, keeps **Layers** in Compare open while its settings change. Astra / Dots Codex wrote the change and its first tests (`44b2b0a`). Claude Code merged `master 06ef585` in (`31d60ba`), made the click that closes the menu leave the map alone (`f803d5b`) and ran the native Linux checks.

| Round | Reviewed commit | Verdict |
|---|---|---|
| [R1](https://github.com/TrainerX493/BDRPG/pull/295#issuecomment-7990568964) | `486a5dd` | PASS WITH FOLLOW-UPS: one Low, one suggestion |

**Fixed after R1, not reinspected (`423055a`):** the UI guide now says that dragging on the Map View does nothing until the menu is closed, and that clicking **Layers** again closes it (R1-1). The test of the closing click covers Floor, Fill and Select with the left and right buttons, and a new one covers the drag (R1-2). Only the guide and tests changed.

**Updates:** `4fb53d8` (the Strata sample with ramps, #299) was merged after R1. It doesn't touch the editor, and there were no conflicts. The evidence uses the new sample.

**Left as it is:** a drag or long press on the map isn't a click, so it neither closes the menu nor paints. The Preview camera menu works the same way. Closing both menus on the press would be a separate change.

Method, results and scripts: [evidence](evidence/2026-12-23-pr295-compare-layers/README.md). Not covered: the light theme, a real GPU, macOS and the owner's desktop.
