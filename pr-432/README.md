# PR #432 · #431 reachability report

Product `3a6cf22f90a126fbd357033bcba74a7cb3375d2a`, actual merge trial `90ef64cd68e352ac311372381f0d91d3cbaf9446` (master `c7e08db03e83b23fba3eae8684d30a223bd1f993`). Normal candidate release SHA-256 `01c7ebefba9359208242c303bd93b5b32e20d7b6f600c3fca098b9a288ce6735`. The before binary is the exact historical #427 trial `2d8521d4ddaad39e8fa22715a837e8ce6d63392c`, SHA-256 `edc123c048ea805ae3fdfd4c68219ac107bdd2e269ced0b1b4afd4dfa49023d4`, independently source-qualified only for unchanged Diagnostics/normal interaction without rename or close on this host. It is not a rebuild of current master.

Eight original, unmodified representative PNGs, exact synthetic fixtures, compact action traces, mutation patches and receipt hashes are retained here. Every original capture/trace, including calibration misses, is kept in the private raw run. No actual owner-data or hardware test is claimed. Worker IDs in the public long trace are anonymized in encounter order; the raw trace hash and alias count remain in the receipt. No timing benchmark is claimed.

## Visible proof

| Before and report after, matched Map View at 1280×720 at 1× (narrow, Links on, revision 0 Saved) | |
|---|---|
| ![Before](images/before-narrow-1280x720-s1.png) | ![Report](images/after-report-1280x720-s1.png) |

The Map View crop (211,67,1110,697) is pixel-identical before vs report in this pair. The ordinary Diagnostics view stays the same apart from the new Analyze action. The actual Links-on matched captures at all four physical size/UI-scale pairs differ only within their Diagnostics header. Actual changed-pixel counts: 1280×720 @1: 2,196; @1.5: 3,571 (actual **narrow-links** capture, not the initial missed toggle); 1366×768 @1: 2,196; @1.5: 5,148. Exact bounds and raw image hashes in [receipt.json](receipt.json).

![Actual full report](images/report-wide.png)

Actual wide report from the first candidate session after edit/Undo probes and an accidental divider-calibration paint that was undone before this capture (revision 0, Unsaved from the prior edit history, not a report action; the unreconciled calibration frame is kept separately). It shows the complete assumptions, Start, counts, typed IDs, positions and exact displayed elevations. CLI matched 3/5 reachable (1,2,4), unreachable 3 and 5, and no return from 4. The native report means today's tile-position-only route verdicts under runtime permission granted, not future stateful route reachability.

![Actual compact report at 1366×768, 1.5×](images/report-1366x768-s1.5.png)

The actual minimum-width high-DPI report at revision 0 Saved preserves readable problem kind, ID and elevation; hover exposes its full typed label.

| Unreachable lower Tile Space #3, elevation -0.03 | Reachable/no-return upper Tile Space #4, elevation 0.81 |
|---|---|
| ![Lower](images/stack-lower.png) | ![Upper](images/stack-upper.png) |

These are two exact authored identities at the same horizontal cell (5,-1). Actual row click selects and frames the respective tile; the Inspector identifies it independently, and the active Pencil Floor brush and paint height remain unchanged. Both captures show revision 0 Saved. The separate blocked neighbour #5, missing/blocked Start, valid solo Start, filter/marker recovery, keyboard activation and revision/map invalidation were also exercised in the native traces. Same-ID project replacement and detailed clipboard/paused-actor/held input checks additionally have compiled routed regressions.

## Actual in-flight responsiveness

| Pan while 15,479-space winding analysis is running | Cancelled, no automatic rerun |
|---|---|
| ![Running](images/long-pan.png) | ![Cancelled](images/long-cancelled.png) |

The native pointer moved the map 90 px right / 60 px up while a worker remained active and the spinner visible. Cancel stopped the worker; the cancelled and no-rerun images have identical hashes; a second explicit run became obsolete on map switch. The trace records fresh state and subsequent empty worker samples. This is a scoped real interaction, not a latency/throughput benchmark. The exact long synthetic fixture is gzip-compressed without changing its decoded bytes.

Final unmodified standard stock smoke executed last: direct exit 0, status passed, step 5-preview, exactly one saved new floor #4 at (59,1) elevation 0; paint/pan/zoom widths 27/27/33 pixels, Up and Right each sampled 38 frames with zero blanks. The initial postprocessor selected an unrelated trace event and raised KeyError; its original stopped receipt and independently reconciled direct exit/raw trace/model are preserved, no stock rerun.

## Evidence scope and retained calibration

- All four ordinary/actual Links-on baseline and candidate comparisons used the same synthetic fixture, view, physical size/scale, renderer and host. At 1280×720 @1.5, the first overlay activation missed; the actual paired narrow-links frames are used instead. At 1366×768 @1.5, the baseline divider calibration inadvertently painted one unsaved tile, and that later historical narrow frame is excluded. The verified pre-drag actual matched ordinary/Links frames at revision 0 are used. Candidate minimum-width/report/target captures are separate, valid witnesses. An accidental candidate wide-divider calibration click was undone before the valid wide report; it is not a read-only report action. No accidental calibration state is credited or hidden.
- CLI initially refused malformed synthetic top-level metadata; corrected fixtures set that metadata to null without changing the maps. Original invalid fixtures and rejection logs remain private raw evidence; both validated fixtures and actual CLI output are indexed.
- Full current hosted Verify and Desktop, actual local pinned standalone type checks, normal release, manual desktop verification, 15/15 root reachability tests, all ten named regression controls (nine freshly compiled and one exact historical narrow failure), actual native and stock receipts. Independent tests and actual source/receipt reviews are linked in PR #432. No new proof, signed law, map schema, routing or collision change.

[Detailed compact receipt](receipt.json) · [Synthetic fixtures](fixtures/) · [Native traces](traces/) · [Nine exact control patches](controls/)
