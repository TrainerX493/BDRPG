# Ordinary Save inside an explicitly created copy

Use the disposable v2 fixture, open the folder read-only and place adjacent
#1–#3 at 0.0, 0.6 and 1.2, plus the two flat approaches #4–#5. Set start #1
and check Smooth uphill for #1 and #2. A valid first Ctrl+S asks for a new
folder and warns that older builds cannot read it. Check the actual unused
path and use Create copy, not Save As or any existing project folder.

In the same creating instance, #6 at (2,0), 0.2, and #7 at (2,−1), 0.7,
each went through Ctrl+S to the same copy. The Undo/Redo control preserved
the distinction between saved bytes and in-memory history. A fresh native
instance reopened that copy and File > Save (not Save As) persisted #8 at
(2,−2), −0.4. A separate control copy was opened fresh before later edits
and gave the same 55 samples. Both new copies used the same earlier v2 bytes.

A one-LF outside update of only that disposable test copy was retained
exactly when the one attempted Save refused; #9 was still dirty in memory
and never written. No retry or rebaseline. Replay receipts record the exact
hashes. The created-copy field is provenance metadata, not authentication.
Removing only its final encoded field from the untouched copy's bytes
reproduced the exact earlier R1e control bytes before changes. Download this
entire folder to follow the relative links.
