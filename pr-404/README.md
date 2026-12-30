# #404 Map View interaction modes — actual native visuals

[PR #404](https://github.com/TrainerX493/BDRPG/pull/404) · [Issue #136](https://github.com/TrainerX493/BDRPG/issues/136)

Actual cold base `2b1ebd3a0659c47ea4083f77a9740268f6e58f46` and actual tested merge trial `56a1c823c6395e6827caa377d0517ff9d2062bc7` (`e064ece46e50c15d4bdac54dbd546346be179cad` source). Real OS input was delivered to an isolated headless Sway compositor; these images are representative actual captures, not mockups. Each PNG is cropped by the bottom 24 logical pixels for privacy and normalized to RGB. Every retained RGB pixel is exact; the two 1.5× captures have a nonopaque original top physical row (alpha 253), now opaque in RGB. The [manifest](visual-manifest.json) preserves original/crop hashes, dimensions, scale, source case and fixture attribution.

- [Before](01-before-1280.png) / [After](02-after-1280.png), 1280×720 at scale 1.
- [Before](03-before-1366-scale15.png) / [After](04-after-1366-scale15.png), 1366×768 at scale 1.5.
- [Pointer targets the actual authored tile](05-pointer-tile.png); [Move before](06-move-before.png) / [after](07-move-after.png) the measured 36×24 pixel drag; [Pencil retains rectangular Selection](08-pencil-select.png).
- Actual held paint [before](09-held-stroke.png) / [canceled by focused keyboard mode activation](10-cancelled-stroke.png).
- [Existing seven-sector palette](11-seven-sector-palette.png), [copy turned](12-turned-copy.png), [after paste Redo](13-paste-redo.png). The red armed duplicate preview in the last image is not a failed placement; exact saved model records prove the committed paste.
- [Reference-only comparison clears Pointer selection](14-reference-only.png); [paused Show wall retains Move](15-show-wall-move.png).

All four size/scale pairs passed, including the other two combinations not repeated here. Exact matching and full model/history, input and failure receipts are recorded in the PR evidence report. Separate native supplements demonstrate stale cancellation/fresh recovery, but exact same-pass/chord ownership and Geometry navigation/activation are primarily verified by compiled routed tests. Stock paint/pan/zoom smoke ran last; its original footer is not published. No owner-display or physical-touchpad acceptance implied.
