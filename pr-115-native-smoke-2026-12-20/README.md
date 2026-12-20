# #115 native paint, pan and zoom smoke

Independent check of the release editor for #115 draft
`4d4bdfc3cc4fad9ae30846331de968b7019da086`, trial
`b47d03ff6509b42e4b6ca335ff8e7d0502b2dc66`. The executable source tree
`52753caee7d40836c2cf5fbba1cb19264d610dcb` differs from the trial only by
the review note. Release executable SHA-256:
`10cda77f178a31916e42fa798af2bf7fe9cae94c5847dd62530fd8b0b61db31f`.

Private Sway, Intel Iris Xe, Mesa 26.3.1/Vulkan, 1366×768 at scale 1.
The test used a fresh disposable Strata sample and virtual pointer.

| Capture | Observation |
| --- | --- |
| `00-before.png` | Map 1, 99 Tile Spaces, Revision 0, Saved. |
| `01-painted.png` | One Floor stroke adds two cells. 101 Tile Spaces, Revision 1, Unsaved. |
| `02-panned.png` | Both room anchors move 90 px right and 60 px down. Their 260 px spacing is unchanged. |
| `03-zoomed.png` | Map View zoom enlarges the same layout. Anchor spacing becomes 312 px. |

Pan and zoom preserve Map 1, the 101 Tile Spaces, Revision 1 and Unsaved.
The disposable project file and its source seed were byte-identical before
and after the run. No Save action was issued. Only the private editor and
compositor were started and stopped. The original four captures match
the independent action trace's per-frame digests.

This is ordinary native paint/pan/zoom evidence, not the separate
[Compare/Show check](https://github.com/TrainerX493/BDRPG/pull/115#issuecomment-7878291455),
a transport/picker test, or a physical touchpad test. #248 is separate.
