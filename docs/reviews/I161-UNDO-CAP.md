# Undo limit at the editor transaction boundary

| Round | Reviewed commit | Verdict | Report |
| --- | --- | --- | --- |
| R1 | `0adb13c455672688e92e9c96ca2637f9733a3329` | PASS, test scope | [Independent Max review](https://github.com/TrainerX493/BDRPG/pull/173#issuecomment-7814630915) |

The test commits 51 ordinary, separated Floor edits on one in-memory map. Exactly 50 Undos remain available. At revision 1, the original tile retains its ID, issued IDs remain reserved, and the evicted revision cannot be restored. Redo restores the original next tile, and branching issues a fresh ID and revision without restoring the old Redo or the evicted revision.

The test passed in debug and release in [branch Verify](https://github.com/TrainerX493/BDRPG/actions/runs/50104429674) and [trial Verify](https://github.com/TrainerX493/BDRPG/actions/runs/50104514201); both Desktop jobs also passed. The reviewed trial was `714e5ad994c974141ac1fed6b99d89641c45893b`, before this documentation.

In a separate, unpublished control, increasing the kernel limit from 50 to 51 made the unchanged test fail after its 50th Undo. Revision 1, the original tile, the next allocation ID and Redo availability all matched; only the extra Undo differed. The control compiled and ran the single named test, which failed at that intended assertion.

This is one observed editor-model history. It does not establish a bound on private revision metadata or aggregate memory, native input authorization, or a Bend proof. [#161](https://github.com/TrainerX493/BDRPG/issues/161) remains open.
