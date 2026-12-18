# Lower Preview camera (#129)

The existing **Preview** heading opens a small menu. Check **Lower camera** to bring the floor immediately ahead into view. The option is off by default. Unchecking restores the standard view.

| Evidence | What to look for |
| --- | --- |
| [Stock, off and on](preview-camera-comparison.png) | Stock and off show the same view. On reveals the foreground floor panel. All three have Tile Space #1, North and revision 0 beneath the image. |
| [Checked option](preview-lower-camera-checkbox.png) | At the matched 1× layout, the checkbox is under **Preview**, not the separate hide arrow. |
| [Compact dock](preview-compact-heading.png) | At 1366×768 and 1.5×, both the **Preview** heading and hide arrow remain visible with a 256-pixel (170.67 logical-point) dock. |

The exact stock commit was `460b80fa0a91a6c0489f0297bbe3aec154a8e230`; the reviewed candidate was `2f1482973ad5e9efba1822f6179b15e07e429d5f`. These are matched default-feature debug builds. The same four-tile flat synthetic project, dark 1280×720 private Wayland window at 1×, renderer, stationary Start and framing were used for the camera comparison. The project manifest did not change. There was no walking or movement input.

The identical camera crop is 213×120 pixels. Candidate off and restoration have zero differing pixels compared with stock. Lower camera has 14,867 differing pixels in that crop. The panel adds the readout and outside labels, and doubles the original crop pixels equally without filtering. The menu image is a crop of the actual checked control.

The compact check verified dock width and both controls while Preview was stopped; it did not verify the popup at that width. The project remained unchanged. These checks do not establish physical touchpad behavior, arbitrary descending geometry, or performance.
