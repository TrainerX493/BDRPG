# Read-only map comparison overlays

The PR adds a read-only reference map under the active map in the 2D Map View, with alignment, an elevation filter, the Strata demo project and `--compare` capture flags. See [UI.md](../UI.md#compare-two-maps).

| Review | Candidate | Result |
|---|---|---|
| R1 | `5104505` | Changes required: 2 Medium, 6 Low, all addressed in `944d946`..`00f3c36` |
| R2 | `00f3c36` | Pass with follow-ups: no Medium or higher; Low test gaps CO-11 and CO-12 fixed in `7f93621`; CO-13 (fill colour near some elevation colours when zoomed out) and CO-4, CO-7 and CO-9 left as follow-ups |

[Captures, timings and mutations](evidence/2026-12-15-comparison-overlay/).
