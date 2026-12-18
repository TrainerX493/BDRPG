# Ordinary Apply on the fixed two-map fixture

Use a fresh copy of seed.json. Keep map 7 open and selected. Change 3.000 to 3.750, then click Apply once. The offer stays live and the editor keeps focus. Assume input delivery, continued repaint and successful local I/O.

Expect one call for (7, 3750), one changed Session commit after refresh, then Ok(true). Expect no other commit. From the first completed UI output without the dialog after the Apply choice until Ctrl+S reaches Save, require the Inspector to draw 3.750 m, the status bar to draw Revision 1 and Unsaved, and Session to agree. No error, reopened dialog or changed peer height may intervene. A pass can still paint the dialog even though its handler has cleared the next dialog. Judge the final draw list in each frame. Fail on missing evidence. The first stale output must fail even if the call returns before the renderer consumes that output.

Before Save the file must match the input bytes. After Save all three builds must match the full parsed input with only map 7's wall_height_mm replaced by 3750. The deferred control should draw 3.000 m and Saved for one closed frame, then recover before Save. Stock supplies only endpoint and screenshot checks.
