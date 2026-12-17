# Keep another map’s Redo after a new edit

[#176](https://github.com/TrainerX493/BDRPG/pull/176) covers Redo targeting the open map rather than the inspected row. It did not populate both histories. This editor-model test gives A and B separate future edits, verifies an equal-height no-op leaves both futures in place, then creates a new height branch on A. Only A’s future is cleared. B can still Redo its own exact original height and retained revision without modifying A.

The named debug library test passed on the exact staged candidate. A separately compiled unshipped control cleared B’s future only after the otherwise correct changed-height branch on A. The same test still reached the assertions for A’s valid branch and B’s unchanged authored records, then failed at the intended B history check: no Redo instead of a retained Redo. No such defect is asserted in the unmodified model.

This is an ordinary in-memory history sequence with two populated futures and no new allocation. It is not arbitrary-history, native dispatch, persistence, or Bend proof evidence. [#161](https://github.com/TrainerX493/BDRPG/issues/161) remains open.
