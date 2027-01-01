# I438 · Custom-surface Map View footprints

[Issue #438](https://github.com/TrainerX493/BDRPG/issues/438) / [PR #439](https://github.com/TrainerX493/BDRPG/pull/439), Master §§5/7 and P4. Display/pick exact authored rectangles only; no new model editing, geometry or playable Preview support.

| Round / product | Verdict and report |
|---|---|
| R1 `7f40b9dc` | [Scoped PASS](https://github.com/TrainerX493/BDRPG/pull/439#issuecomment-8263089032), one inherited Low nonfinite pick key. |
| R1b `9aeeec89` | [PASS](https://github.com/TrainerX493/BDRPG/pull/439#issuecomment-8263147184), guard prevents retaining nonfinite key and verifies fresh valid cycle recovery. |
| R1b independent actual execution | [PASS WITH FOLLOW-UPS](https://github.com/TrainerX493/BDRPG/pull/439#issuecomment-8264650437), all applicable actual gates. |
| R1b independent evidence audit | [PASS](https://github.com/TrainerX493/BDRPG/pull/439#issuecomment-8264652964), exact receipt/control/image and trace validation. |

No unresolved finding in #438 scope. F1 Low: existing stale “Click to place” status after Escape observed in both before and candidate; paste canceled correctly, copy retained. Separate [#442](https://github.com/TrainerX493/BDRPG/issues/442) with matched evidence, outside this read-only feature. No change to unrelated paste behavior.

## Exact tested product

Head `9aeeec89080dea14215b8210da4882d9cb7d7794`, master `b96c61fc884564ea43feb63054e774a21bcf0b6a`, clean actual trial `72db635b9ccd094bdfdcac9ccc796e7d93f5f989`, tree `ad18019f205198bab7f80af0f1216f4ccdddde82`, candidate release SHA-256 `2c9e95037bb5a3659718bea99d0ed9d5beb8c84e841856d614b64f992397ebd0`. [Compact durable receipt and actual screenshots/traces](evidence/2026-12-31-i438-surface-footprints/README.md). All 12 exact push/trial jobs green: 721/727/721 desktop default/remote/release, Verify 418 passed /14 ignored per profile and Chromium 3/3. Actual local format/default and remote standalone types, normal release (6m29s), manual verify-desktop 721/721, 12 pointer/modifier probes, isolated portal. Seven independently compiled controls (six new methods plus invalid guard); exact clean and dirty artifacts and assertions verified. No duplicated full matching hosted suites.

Four matched actual native pairs (1280×720, 1366×768 ×1/1.5) plus narrow no-view startup, synthetic fixture, exact typed stacked picks/negative bounds, visibility bands, held input and paste controls, correct current map/Frame map. 437 screenshot hashes independently verified, 16 crop measurements no changed pixels outside guards, 55 short-right holds 70.356–70.736ms and minimum settled706ms. File bytes unchanged and visible Revision0/Saved; exact in-memory history/copy assertions in routed regressions. Historical qualified #431 before trial, not rebuilt master. Initial theme-only launch failure and three interrupted exit143 arms preserved; single ordinary reruns passed. Final unmodified stock smoke last exit0, step5-preview, saved one floor and no blank frames. No owner hardware test or new proof claim.

**Integration:** evidence-only final revision differs from exact tested product by this summary and receipt only. Verify final actual applicable hosted checkout/merge trial CI, current master, and unchanged runtime/test inputs before integration. Checkpoint `checkpoint/i438-surface-footprints` after stable merge.
