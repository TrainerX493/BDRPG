# Preview dock width
     
The right column opens at the same width. With the left dock unchanged, pulling the right divider beyond its limit now stops at 60% of the entire window.

| 1280×720, UI 1× | Default | After dragging as far as it goes |
|---|---:|---:|
| Before | 230 px | 480 px (37.5%) |
| Candidate | 230 px | 768 px (60.0%) |

The default screenshots are identical. At max drag the left dock stays 210 px wide and the Map View goes from 590 px to 302 px. The existing Preview height did not change. The 221×125 pixel 3D view moved within the wider dock but is pixel-identical after aligning its bounds.

Default-feature releases from `6ac8fcc116764d7f8cd464a2aa355b240533b50d` and `d15056787f6d65334c16a46469a11674637e04cd` with the same synthetic Lantern Abbey, UI scale 1×, and starting view. An isolated native compositor replayed only Play and a horizontal divider drag. The fixture bytes and Saved revision stayed unchanged. See [measurements.json](measurements.json).

No usable stock candidate frame was captured at 1366×768 / UI 1.5×. Both isolated startups there were blank before input. Targeted in-memory layout checks at that size are separate from these native pairs.
