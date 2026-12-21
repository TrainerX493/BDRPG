# #227 typed feedback across equal-revision map switches

The [typed Session test][source]
`two_map_revision_order::typed_feedback_follows_the_map_at_equal_revision_labels`
uses production code at [`320c03c`][base]. Map A starts on a floor blocked
by a higher floor. The test moves A's Start to a clear floor, undoes the
move, opens B and then A while both maps are at revision 0, and redoes A's
move. Only A has a pending Redo during those two switches.

At each prefix the test checks the active map and revision, the authored
frame, exact diagnostics, cached playability, and compiled Preview. It
checks A's ordered revision-label/snapshot pairs after the edit, both
history moves, and both map switches. It reads B's name, authored dungeon,
revision and public Undo/Redo availability without reopening it for
those readbacks.

| Active frame | Expected feedback |
|---|---|
| A at its seed, after Undo, and after reopening A | `BlockedStart` and `ObstructedFloor` name the original obstruction. Cached playability and compiled Preview both report that obstruction. |
| A after moving Start, and after Redo | The original floor obstruction remains. Cached playability succeeds and Preview begins at A's clear alternate. |
| B opened at revision 0 | No diagnostics. Cached playability succeeds and Preview begins at B's own Start. |

## Verification

The one exact unit test was selected in each run with pinned Rust 1.100.1:
`cargo test --offline --locked -p editor-model --lib` with the test name
above and `-- --exact`. Each run filtered out 19 other tests. The
independent receipts verified a 6 GiB memory cap and zero swap.

| Run | Staged runtime tree | Result | Log SHA-256 |
|---|---|---|---|
| Author, original stock | `80fe049f6124d9a622aa0de19aaa6e93a78e2ec9` | 1 passed, exit 0 | `841d6a76c6e5fd50c5f55d637f5d1729cf195c2f466294f750134b2a5905215e` |
| Author, original control | `32adb0f82017698908f512f049d295332c539f85` | 1 intended failure, exit 101 | `541634f38ea7a34de5c9a54f7f642e1b806c14e88db9dfd4cb50c0639653fbf2` |
| Independent, formatted R1b stock | `3f863c86f94f1eec2257fd42c86298cc761b4990` | 1 passed, exit 0 | `70d8c4173d6b20c0c2b63271f854f962b214f663da1c94538c0ca867342a5b2c` |
| Independent, formatted R1b control | `9f73ab65c5d59fdee23e7133bc644eb0a1b81f28` | 1 intended failure, exit 101 | `47c8e88b824898bd218c3df0512199331c751c5b61801dc3036fd70a73a225c1` |

R1b resolves formatting finding I227-FMT-1 with three line wraps and
one optional trailing comma. The pinned formatter check passed.
The formatted test-only patch has SHA-256
`8696bd73fa16c55c84423c0cce8bea2921f2cb1fdfe323fc90641aeedae99e70`.
The author results apply to the original trees; the independent runs
tested the exact formatted trees. None of the runtime trees include
this evidence note.

The disposable control kept the previous map's cached playability on a
successful typed switch. It failed at `Open B at revision 0: playability`
with A's blocked result instead of `Ok(())`. B's identity, revision,
authored state, history checks and diagnostics had already passed.
B's subsequent compiled-Preview check was not reached in that control.
The control is not part of the proposed change.

This is one finite typed Session case. It does not check Saved, B's
private revision-label stacks, persistence, editor routing or native
input. It is not an implementation correspondence result or a Bend
proof. [#227][issue] remains open.

[base]: https://github.com/TrainerX493/BDRPG/commit/320c03c67e314919065ab098a3244086feb35307
[source]: ../../crates/editor-model/src/two_map_revision_order.rs
[issue]: https://github.com/TrainerX493/BDRPG/issues/227
