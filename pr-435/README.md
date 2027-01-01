# #434: native per-connection finish evidence

Exact current base `785a6ef5c80fbb64cf0def7555966b02a1cdbbd0`, product head `31274923aa3fd4f884909a9491ac0a1602512e87`, actual GitHub merge trial `d1b0b5c3deb951b79a618c1bc0ad03c0a2013910`, tree `d6e65bed152183b6b595041ab13ed2895b846481`. Before and candidate are separately built clean normal release executables (SHA-256 `cdb533f70bd6f502738c2619cb378d4b3401b5e3661a1058adb420a29f7615e9` / `63f8d70ca0ebaed67cf4afffa071564489c840f0e0fb519bb812e6cba4dc809c`). Linux private Sway, Intel Iris Xe/Mesa 26.3.1, existing unmodified native harness SHA-256 `4da2aa29ec6baca60466f8bfc6b8cd12c8d3da5b88e55d88293b229c696800ed`, one normal serial guarded slot, 6 GiB memory/no swap. No user's map, display or data. Both roles use the same synthetic v3 fixture. Images are actual native captures, not mockups.

## Representative native screenshots

At 1280×720 / 1.5: [before (old group and status)](before-center.png), [candidate East to #30 · Default, after real Inspector reveal](after-default.png), [choose only East Ramp](after-east-ramp.png). West Step remains. These are actual screenshots at the named interaction stages, not an identical scroll-position pixel diff. [Inactive stored Ramp with wall](blocked-ramp.png) is the separately scoped Map 2 witness.

A real combined click→Enter setup step in the representative original run selected Map 2 without opening it. [Original capture](prior-map-open-stop-redacted.png) has **only** the trailing private Save-path message masked (pixels x630–1279, y687–719; original SHA `7c905152597dbcf595abdb238ee38eda6d15f328dbbf399b95aefe1f25d1b21c`). Both matched fresh diagnostics subsequently showed [explicit focus on Map 2](diagnostic-focus.png), then [Enter actually opened Map 2](diagnostic-opened.png), PNG bytes identical on base and candidate. These demonstrate the focused route, not the cause of the older combined-action discrepancy; no false claim original Enter succeeded. No other image edits.

## Actual scope and data

| Size | Scale | Before | Candidate |
|---|---:|---|---|
| 1280×720 | 1.0 | PASS | PASS |
| 1280×720 | 1.5 | PASS | Ordinary edit/no-op/history/keyboard/saves verified, old terminal remains failed at deliberately stopped setup; separate blocked witness PASS |
| 1366×768 | 1.0 | PASS | PASS |
| 1366×768 | 1.5 | PASS | PASS |

All four ordinary candidate sessions stored only East Ramp, disabled repeat left revision1, Undo returned to saved revision0, Redo to unsaved revision1, actual keyboard focus and Space (1.0) or Enter (1.5) set Step from upper #30, then Save revision2. Full [Ramp](models/saved-ramp.json) and [Step](models/saved-step.json) saves respectively byte-identical across all four candidates. [Exact initial fixture](models/initial.json). Mode, selected exact tile and active elevation visible; brush highlighting is hidden in Pointer, so do not infer brush retention from that styling. In actual transition back to Map List Door is visible again.

Separate matched keyboard diagnostics in new sessions on saved Step model (revision0) use true Tab traversal before Enter; both opened Map2 and never authored. Separate blocked-only candidate uses real context Open, then selects #10 and stores East Ramp while Wall#1 blocks it. Map change resets active elevation to 0.0 before the edit; it remains unchanged during the edit. One save revision1 with [exact blocked result](models/saved-blocked.json); Map1 Step pair, Wall#1, all other geometry and allocations unchanged. Do not call this the old same-session revision3 or four terminal pair passes.

The first native launch stopped before input due unexported shell variables producing a denied unintended root-level path. No access there was retried; the corrected normal intended private path argv independently reviewed. The second native run's old candidate result remains exactly failed at `await blocked-outliner` after a deliberate stop and 180s packet timeout; previous ordinary states and files verified. Later diagnostic+blocked scopes separately observed; both stop receipts linked from PR. No completed accepted edit sequence repeated.

Final unmodified stock **last**, actual fresh v3 Lantern Abbey from pinned root example: [initial](models/stock-initial.json) / [painted saved copy](models/stock-saved.json), initial hash `bc371291ea7f15b8fb663cd1592f52addc1b7a40c97a62eb67b9e021aa66f6c7`, 158→159 floors, initial 196 boundaries, actual pan/zoom, Preview Up and Right 38 samples each zero blank, result `passed` at `5-preview`. No further native input afterward.

[Receipt index](receipt.json) links each arm's actual full action, saved-model and result receipts in `traces/<arm>/` with original SHA-256. All ordinary/supplement terminal and failed statuses preserved. The data model copies are deduplicated by actual byte equality, not assumed. Raw additional screenshots/packets/ACKs independently checked and their capture/packet hashes retained in trace. [Reproduction drivers](reproduce/) use the repository's unmodified native-check and actual inspected pointer/key positions, not generated fake state; use the prescribed normal resource guard, each new output in its own private evidence directory. Original candidate partial is credited only where demonstrated, not rewritten.
