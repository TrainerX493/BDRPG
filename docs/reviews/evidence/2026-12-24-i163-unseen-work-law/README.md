# #163: the comparison with the Bend model catches faults in the saving code

[`every_history_ends_as_the_bend_model_says`](../../../../crates/editor-model/tests/unseen_work.rs) plays 13,297 histories with the real save functions on real folders, and compares every outcome with [the Bend model](../../../../verification/unseen-work-163/README.md#the-model-and-the-real-code). It passes on the code of this branch, whose save code is that of `8159d02` ([#352](https://github.com/TrainerX493/BDRPG/pull/352)) and one hook for tests.

`faults.py`, run from the root of a disposable clone, breaks that code in 31 ways, one at a time, and runs the test. Every fault makes some history end differently, from 6 to 5,583 of them. `faults.txt` has the number for each and its first history, with what the model says and what the broken code did. The first thirteen are wrong ways of saving for which [`controls/`](../../../../verification/unseen-work-163/README.md#wrong-ways-of-saving) proves a law false. The temporary file names in `faults.txt` differ from run to run.

The smallest counts are for the faults that need the most to go wrong: the same bytes saved again in a new file (6), an older project taken for an unreadable one (19), and a copy that follows the folder's path (21). The last one was in the real code until `d4f3d18`.

The hook that stops a save at its steps is only in test builds. A release build of the desktop editor at `e82dffb` has the saving code's names in it, but none of the hook's (`steps`, `SaveStep`, `BEFORE_STEP`). A release build of this test has both.

**Not shown:** that the test would catch every fault. It doesn't see disk syncs or file permissions, which [the evidence of #352](../2026-12-24-i163-save-as-asks-again/README.md) covers, nor the dialogs.
