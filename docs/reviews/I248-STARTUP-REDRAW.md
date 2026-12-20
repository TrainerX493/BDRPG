# #248 startup redraw review

[PR #264](https://github.com/TrainerX493/BDRPG/pull/264) addresses the
multi-second black window when the editor stops requesting frames before
the render pipelines are ready. [Issue #248](https://github.com/TrainerX493/BDRPG/issues/248)
remains open for the brief first black frame.

| Round | Reviewed checkpoint | Verdict | Report |
| --- | --- | --- | --- |
| R1 | `ab2c848`, master `9b6299b` | Pass with follow-ups on the software renderer | [Independent review](https://github.com/TrainerX493/BDRPG/pull/264#issuecomment-7883109287) |
| R2 | Built `f487fe78`; exact source tree `4aee9fb6`, also at `5719230e` | Intel startup and idle pass; native input still missing | [Independent Intel startup review](https://github.com/TrainerX493/BDRPG/pull/264#issuecomment-7883966470) |
| R2b | Same source and sealed release executable; separate input run | Pass for local verification and implementation review | [Independent input evidence review](https://github.com/TrainerX493/BDRPG/pull/264#issuecomment-7883966608) |

The original PR links the corrected cloud evidence images and documents
the pipeline-retry limitation; it also records why the unit test alone
does not cover the render-world producer. The refreshed change corrects
the documented Bevy wake intervals: five seconds when focused, sixty
seconds when unfocused. There are no outstanding review findings.

[Pinned Intel evidence](https://github.com/TrainerX493/BDRPG/tree/bb50fe40603e0f16746a69ee0af704a61269effa/pr-264/intel)
covers three fresh-cache pairs and one warm pair. The unpatched editor
showed the long wait twice. The patched editor showed the complete map
within 2.88 seconds on all four starts, with no extra idle CPU detected
in the matched interval. This is not a claim that already-fast starts
become faster. The revised input smoke used a separately verified empty
tile: paint added one tile and one revision; middle-drag and Zoom +
changed only the view. The disposable fixture's bytes were unchanged.
No physical touchpad or monitor observation is claimed.

The source refresh and this record do not change the tested desktop
source. The PR records the separate GitHub Verify and Desktop runs on
the final integration tree.
