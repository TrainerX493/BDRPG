# Culvert Crossing: ordinary ramps and inner wall contact

Source commit: `2ba770067f2257d76176341bf989eb129e31ded9`; tree `fceffe42a4f947a9a579fd5d250934e6c7fec28c` on `3ef5e7324e11d49d605664f9a3a22e9f65ccaebe`.

[Before at #39](culvert-before-ramp-f0090.png) and [after](culvert-after-ramp-f0090.png) use the same camera. [Below the bridge before](culvert-before-lower-f0045.png), [after](culvert-after-lower-f0045.png), [the upper deck](culvert-after-upper-f0180.png) and [the new current tour](culvert-after-current-tour.mp4) show the separate bridge routes and retained open space.

The generated map has 27 Tile Spaces and 50 authored boundaries; its SHA-256 is `cc822d32d4e918b8d7d34261346f247cd50c74940fc2c37d24e1b3971df268ba`. Author 4 current and 5 historical tests passed. An independent generator repeat and intended Smooth-off assertion passed. The normal marked writer and separate Save/reopen passed; native recordings did not save. Ordinary Play checked 47 visible states and 36 moves, returning to the original start at revision zero.

The renderer's author and independent focused runs each passed 32/32. The separately compiled omission control failed at the intended gap-pixel assertion. Exact candidate-generated release editor SHA-256 `2f99971bd9a8e533be8e2782d476f6f112987a4f2982b391138441ea3e544b88`.

Both actual 199-frame takes matched settings and the full movement trace (SHA-256 `7620bc66b7bfa0dedefe5d4b5e7d3b6f2ab9802ce80a16b6efbbef078bc65004`). All changed pixels were confined to Preview, and 112 frames were identical. At the ramp toe the large paired gaps closed; the real side opening into the upper gallery and the lower route stayed open. The existing stock app supplies the matched before evidence; neither copy changed.

Four warmed batches of eight identical moving views each yielded median scene-render averages 2.493→2.489 ms (flat), 2.674→2.663 ms (door/opening, no eligible Wall), and 5.265→5.541 ms (eligible authored Wall). The first two varied within noise. The last records ~0.276 ms of additional work for this one finite case, not whole-app FPS or an individual-frame tail.

Scope: current synthetic sample, ordinary authored-flank interior finish and specific Preview views. No collision, release-format, full-wall pitch, signed-law, historical-fixture or legacy Stair removal claim. Refs #162, #286 and #291; all remain open.
