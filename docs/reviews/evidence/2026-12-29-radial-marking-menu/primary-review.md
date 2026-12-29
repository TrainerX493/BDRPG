**PASS — BDRPG #333 / PR #388.** I found no unresolved product defects or missing review gates. All four matched native pairs passed, followed by the standard paint, save, pan and zoom check on the current merge trial.

| Verified revision | Commit |
|---|---|
| Base | `52fd2dda5117b7be4bf296a6a7db146021a9797f` |
| PR head | `72ccd5524dc3a0dc9c8708f701ddc8e72eed5d9c` |
| Merge trial | `894fc3b478a49d1324aaf321255881f73626c03e` |

I rechecked the live refs, clean detached worktrees and both release binaries before and after native verification. The trial has the expected parents and shares tree `613837557130832e6114807ddbe185c888864451` with the head. Both binary SHA-256 hashes matched the assignment.

**Native verification in this continuation**

- At 1280×720 and 1366×768, each at 1× and 1.5×, the trial selected all seven brushes from both center and clamped edge. Short clicks revealed Tile Space #92, cycled #95 → #199 and Tile Space #74 → Start #74, picked east Wall #17 and cleared on empty. Floor stayed active. Existing Inspect mode also stayed active when explicitly entered.
- Center, outside, stationary edge, Esc and focus-loss cancellations passed. P opened the persistent ring. I observed keyboard focus traverse all seven sectors and Space activate Erase. Numeric entry, modal and map-tab interruption, concurrent paint and fresh input passed.
- Both releases rotated at approximately 100 ms. At 1,050 ms the base stayed at 90° and the trial reached 180°. After matching the base with R, both showed the 180° ghost while held before the deadline. The trial cancelled while held, ignored stale release and restarted the same copy with Ctrl+V. The base retained its ghost. Moving and clashing previews also passed.
- Right-first paste blocked placement. Left-first paste placed exactly four floors and one wall. Undo and Redo matched the full project. Across all four pairs, seven shared model snapshots per pair matched byte for byte. Undo retired ID 200, and intervening picks and cancellation preserved Redo.

**Retained evidence reviewed**

I verified all 337 parked checksums and reviewed the prior commands, logs and patches. The parked reviewer completed formatting, default and remote checks and warning-denied Clippy, 265 distinct focused tests, four independent probes, both normal release builds and desktop verification with 625 release tests. I ran no Cargo commands in this continuation.

The 37 compiled controls produced 57 intended assertion failures across all 27 materially changed test bodies. Two adjacent functions were unchanged. The 14 surviving executions covered overlapping field and paste guards, inactive timer paths and clipboard or focus cases outside the particular mutation. Each affected test failed under at least one relevant control. The retained deterministic tests establish the exact 249/250 and 1,199/1,200 ms boundaries.

All four hosted jobs passed at the checked revisions, including 625 default and 631 remote desktop tests and three Chromium tests per Verify job. [PR Desktop](https://github.com/TrainerX493/BDRPG/actions/runs/52423069440/job/162163633221) · [Push Desktop](https://github.com/TrainerX493/BDRPG/actions/runs/52423061974/job/162163607736) · [PR Verify](https://github.com/TrainerX493/BDRPG/actions/runs/52423069492/job/162163633511) · [Push Verify](https://github.com/TrainerX493/BDRPG/actions/runs/52423061986/job/162163607792)

**Evidence and limits**

The original base calibration interruption remains preserved. I retained four native harness failures and corrected the initial brush setup, cursor-covered pixel sample, OCR capitalization and tuple/list comparison. The corrected runs passed. All 5,851 new evidence checksums verified. Progress and commands: `native/progress.txt` · Native results: `native/native-results.json` · Checksums: `native/original-hash-summary.json` (filtered durable artifact hashes: `native/original-artifact-hashes.txt`) · Parked receipts: `primary/parked-receipt.json`

Private headless Sway used Wayland Seat input, GLES2 and Intel Iris Xe with Mesa 26.3.1. Cursor-inclusive `grim -c` frames are sampled recordings. Timings bound host dispatch and acknowledgement. Physical touchpad, IME and owner hardware remain outside this verification.

**PASS**
