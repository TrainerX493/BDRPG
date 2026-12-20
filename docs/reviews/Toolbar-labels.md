# Map View toolbar labels and sizes

The pull request [#263](https://github.com/TrainerX493/BDRPG/pull/263) renames and resizes the controls above the Map View at the owner's request on 2026-12-20: **Zoom** with + and − the size of Add map, **Draw Size** as one button that steps 1, 2 and 3, **Auto Wall**, **Steps** or **Ramps** for the new-floor checkbox, and an Elevation field sized for −12.00 (59 pt to 45 pt). Saved data, history and map behavior are unchanged. Evidence: [z-stack-evidence `feacf77`](https://github.com/TrainerX493/BDRPG/tree/feacf77e587727741e02c714f4cb763806a78498/branch-toolbar-labels-sizes).

| Review | Candidate | Result |
|---|---|---|
| [R1](https://github.com/TrainerX493/BDRPG/pull/263#issuecomment-7881848955) | 1bb3724 | Pass with follow-ups: four Low findings (the register said −12.0, the evidence named files that weren't published and had no 1280×720 stills, a wide read-only height can rewrap the toolbar once when left, a conflict with master) and two suggestions (the zoom buttons' minimum width, the Steps sentence in UI.md). |

Fixes in 36bfb9d after merging master in f8b0d91, without another round (Low only): the register records −12.00 and the 24% reduction against the 50–60% first asked; the wide-height case is documented as accepted at `elevation::widths` (a height beyond about ±1000, far past any real map); the zoom buttons' minimum is kept and explained as a guard for fonts whose − is narrower; UI.md's Steps sentence is reworded. The republished evidence adds 1280×720 stills, the action log, the field-width table, the binary hashes and the capture scripts.

Deferred: none. Nothing awaits reinspection. Owner checks: whether 24% narrower is enough, given that −12.00 has to fit, and whether the new names read right on his desktop.
