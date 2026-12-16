# #140 R1b · Two clicks open the next map

Before: 4ea4d8f2 (clean master). After: de82bbd0 (clean R1b candidate).
At both 1280×720 / 1× and 1366×768 / 1.5×, type ruins in Add or Rename.
Click Court once to finish the name and show Court in the Inspector without
opening it; the second release opens Court. Before, the first click only
finished naming and the second only showed Court in the Inspector.

[Phone step-through](phone/map-list-clicks.mp4), 9.4 seconds; the pauses are
for readability. Use the timestamped capture bounds in replay.json for
the actual timing. Active map is the footer, amber row and selected tab.
The Inspector reports the highlighted map, whether open or not.

Native evidence covers ordinary naming, selection and tab switching.
The third-click control was previously recorded with the exact same
baseline executable and fixture; it was not rerun. Undo across projects
is covered separately by synthetic widget tests, not by this clip.

No project was saved. Verify the evidence with sha256sum -c SHA256SUMS.
replay.json ties stock release and fixture hashes to event timestamps,
native frames, and visual readback. r1-vs-r1b.json lists whole-frame and
readout-region changes. Here the nonidentical pixels were confined to
insertion carets; the published release states and readout crops match.
derivations.json records the source hashes and crop coordinates. The
presentation edits are outside the native crops.
