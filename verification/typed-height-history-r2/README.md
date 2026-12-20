# Shared typed Wall Height history (#160 and #161)

This proof compares two independent Bend models for every finite admitted
sequence, with no fixed call-count limit. Starting from a fresh roster of
distinct maps, both models must return a complete, equal observation of the
initial state and every ordered command row. The inputs admit opening a known
map and already-delivered, valid Wall Height, Undo and Redo requests explicitly
naming the current map. Each map has a fixed allowed height set. The admission
checks the supplied inputs, never either result.

The composition reads the actual modeled report and commit from
[B3](../wall-height-160/README.md) and uses its own retained history deltas.
The [#183 reference](../ordinary-history-161/README.md) uses its own states and
history. Its separate observer records the issued revision from its own
returned Changed frame. The comparison includes the active and reported map,
typed status, current height and revision, ordered Undo/Redo, availability and
peers. It distinguishes revision identity by map and issuance, not by numeric
labels. A changed height clears only the selected map's future; it retains at
most 50 past steps without forgetting old issued labels. Equal heights and
exhausted moves leave history unchanged. Missing observations cannot agree.

The [literal declaration](declaration.bend), [approved written scope](approval/APPROVED-SCOPE.md)
and [original declaration packet](approval/PACKET.sha256) are unchanged. The
approval subdirectory preserves its historical pre-proof text. Its original
manifest uses a packet-root layout: the approved documents are archived here,
and all 12 model sources stay at their repo-relative paths. Six prior model
sources are reused unchanged, not copied into this folder. The
[proof sources](PROOF-SOURCES.sha256) pin all 41 local imports and the exact
[proof entry](proof-shared-episode-entry.bend) separately.

## Verification

Run the same source-only check as Verify from the repository root:

~~~sh
python3 -IB tools/check-typed-height-history-r2-sources.py \
    verification/typed-height-history-r2 defbbc6b08e04e2c4fbcbdb725072cf8494a99b2e7db0c7cb9d79e99fa6dbcd9
~~~

This checks package inventory, approval bytes and source hashes. It does not
install tools, run the models or check the proof. For an optional offline
proof replay, preserve the repo-relative import paths in a disposable copy,
match the eight [Base and toolchain pins](../wall-height-160/approved/dependency-manifest.txt)
against Bend 2.0.40 and Lean 4.34.0, and check
BEND_NO_TELEMETRY=1 bend proof-shared-episode-entry.bend --verdict from the
package directory. Both named roots must be accepted with exit 0 and
ALL PROOFS CHECK. See the [checker trust limits](../../docs/FORMAL-VERIFICATION.md#checker-verdict). No verifier binary is part of this package.

### Evidence and limits

The author and an independent offline BendTT verdict accepted both named
roots with exit 0 and empty stderr:
admitted_ordered_prefix_has_both_actual_observations (induction support)
and shared_typed_height_history_exact_D2 (the literal declaration with only
its independent admission premise).

Direct BendTT accepted the unchanged emitted proof. It rejected an isolated
copy with only the final proof expression replaced, at the named exact D2
theorem and its intended equality obligation (exit 1, not a parser error).
Restoring that single expression reproduced the stock bytes. The independent
control review confirmed that no declaration, model, source or dependency
changed.

| Artifact or receipt | SHA-256 |
| --- | --- |
| Author normal verdict scope | dae9a269342afccf41b02d3ec4b4392c35315ee13fc967cb1600c398a7dacac0 |
| Independent normal verdict scope | 8c6de4b34b16d701377585b10d9f15f485dc80022051ddb456f7d9a286a50a5e |
| Compiled BendTT kernel | b8833793dd6a2fa9c9a580c8de4423fcccea8e4ada4ac38a3702ff6c90bb9ba6 |
| Unchanged emitted proof | 18102ae8ac50272c18cf16ef3f1c594b2f3101c28c1c791a6363c4832e843932 |
| Invalid-root copy | b7ca96e6256a0e32b848c1bbadf83728d74b8ed11700bef752c28e24cd8e964f |
| Invalid-root diagnostic | 07bb1df31d8011a3f18e0dcddd6d9bc37c8f9e2c6d5754bd77529ca178ad18b1 |
| Direct stock and invalid-root control scope | f723510421e3173443a243f8a6c202a68133505b4f8894b2b66ceb34d9c02b81 |

Separate finite proof evidence passed a two-map typed-model witness. A false
expectation removed one inactive peer's expected Redo edge after an equal
request, and the checker rejected that named equality (diagnostic SHA-256
503e589e5c4e32b2b3175d0a640d6c2197fc93d481d705e88980c7a9b977d95e).
That is a model-observation control, not the invalid-root proof control.

This establishes model agreement only. It does not establish Rust/editor
correspondence, real command routing, UI behavior, authorization or
persistence. An already delivered equal-height B3 request can return
NoChange. The separate [U2 model](../wall-height-ui-u2/README.md) handles the
modeled disabled Apply on equality, which sends no request, and its Saved
convention. The earlier [mixed-edit proof](../mixed-history-161/README.md)
has a different bounded domain. Nothing here signs a law or closes either
issue.
