# Ordinary Compare Layers settings

Exact source commit: `44b2b0ae30fa8beb09b4c104ab0906db2328f4d0`; reviewed tree `666b68a2d3ef59457a9df3243394b276b162838f` on `3ef5e7324e11d49d605664f9a3a22e9f65ccaebe`.

[Fixed band, popup open](fixed-zero-open.png) and [after dismissal](fixed-zero.png): the entered reference band is displayed as 0 and the Gallery overlay persists. [Incompatible reference](annex-incompatible.png) and [its Layers controls](annex-layers.png): Survey Annex has 3,000 mm cells instead of 2,000 mm; the overlay is absent and geometry controls are disabled. Both disposable project copies remained Saved, revision 0, with unchanged bytes.

Two focused egui-model checks passed independently. The isolated, compiled original close-on-click policy failed the expected numeric-control persistence assertion. An independent review examined all 23 original private Sway images and verified the actual missing ordinary Fixed/Annex cases. [Evidence and hashes](compare-layers-evidence.json). No Play, Save, general editor smoke, or unrelated control was substituted for this focused evidence. No geometry, ramp-sample, or legacy-format changes; #286 remains open.
