# Interpretation of MixedTypedTwoMapHistory

## Input and independent admission

Choose either approved fixture and either initially open map. Both map histories begin as a single frame, with initial revision and frame symbols tagged by their map and ordinal 0. **Disjoint** carries A tiles 7/9 and B tiles 16/18. **Shared18** carries A tiles 7/18 and B tiles 16/18. Both A seeds retain Start #7/East and the north wall at #7; B retains Start #16/West and its north wall at #16. The `Payload` variants carry the respective untouched record payloads symbolically, including the floor coordinates, walls #23/#31, and ordinary schema data. Initial height is 3000 mm, with fixed door height 2200 mm. There are no allocations, removals, links, or geometry queries in the model. A tag represents equality of the fixed abstract payload, not derivation or byte equality of Rust storage.

The closed operation grammar is Open, Height, Set Start, Set Start Facing, Undo and Redo. An Intended row has a map annotation, but Start arguments are raw numeric IDs, not map-qualified objects. The admission predicate in `source/admission.bend` checks the 0–24 bound, map context from initial and preceding Open entries, the exact height alphabet 3000/3375/3550/3860/100001, and existence in the annotated map's seed roster for both Start operations. All four directions are constructors. It does not inspect anybody's reply, success, revision, current Start, or history availability. Redundant Open, equal edits, 100001, facing the other existing floor, and empty history requests remain admitted. Unknown/mismatched annotations, unavailable tile numbers and other heights are outside the input domain. There is no delayed request or input-authorization premise hidden in this check.

## Two independent operands

`subject.bend` uses a current frame and nearest-first Undo and Redo stacks. The observation loop strips the annotation before calling `dispatch`. The typed call only has the operation/arguments, with either a named Open or an instruction to act in the current context. Dispatch looks up the active map in its own world after the preceding result and selects that map's history. Its tile inspection uses that map's current frame's payload and its own local membership rules. It records the selected map in the receipt, updates that same history, and carries the actual returned next state to the next request. It does not import admission or reference. The annotated request is retained only as the original request in the observation envelope.

`reference.bend` uses chronological frame rows and a cursor per map. Admission independently verifies the intent annotation against the preceding Open; the reference uses that verified intent to select the expected timeline, not the subject's dispatch. It defines the requested authored projection and uses field equality for Unchanged. A different projection keeps the prefix through the cursor and appends one new frame; a refusal preserves the cursor and the entire list. History operations choose an adjacent position if it exists. Its observer splits its own timeline into oldest-first past, current, and nearest-first future. Neither side calls the other's transition or observer. Only the record/observation types and the immutable seed constructors are shared.

For both interpretations, new commits get separate frame and revision names with the selected map and current input ordinal. All requests, including those that do not commit, consume an input ordinal; only changed edits get frame symbols. Moving a cursor or stack entry never mints a label. The two seeds can have equal local ordinal zero or equal eventual display numbers across maps without sharing identity. This Type observes map-qualified symbols, not a global raw numeric allocator.

## Exact check written as a Type

Given any fixture, initial open map, and input list with a proof of independent admission, the declared Type is:

```
{ Some{actual_episode(profile, initial, inputs)} ==
    expected_episode(profile, initial, inputs) : Maybe<&2, Episode> }
```

This is the human layout of the fully qualified literal function in `source/declaration.bend`, not a proof term. The subject produces a concrete episode; the reference readback is optional because a broken index yields absence. Equality cannot pass when the expected trace is absent. Typed invocation, typed outcome, before and after open context, both maps' retained frames and flags, and every row in order are compared, including the initial state for an empty tape. A selected map on refusal is the checked context, not a commit. `NoLocalTile` records an unexpected subject selection under an admitted tape, not an additional admitted refusal input. No cap eviction is modeled: the input bound limits new frames to at most 24 on any map.

## Written controls only

**Disjoint, initially A.** The named labels below are map plus input index; frame IDs and revision symbols are separate fields.

| Row(s) | Request and required effect |
|---|---|
| 1–3 | Open B; Height 3860 commits B2; Undo restores B0 with B2 still in its future. |
| 4–7 | Open A; Set Start #9 commits A5 at 3000/#9/North; turn South commits A6; Undo returns A5 with A6 in Redo. Both futures are armed. |
| 8 | Height 3375 uses A and commits A8 with #9/North. A6 is absent, A0 and A5 remain in the past, B0 and its future B2 are unchanged. |
| 9–12 | Redo A is exhausted. Open B, Redo returns B2, then Open A returns to A8. |
| 13–17 | Undo A goes to A5 and then A0 (#7/East). Redo goes to A5 and then exactly A8. A further Redo is exhausted. |

Replace row 8 with Height 3000, Height 100001, or Set Facing #7/East. The outcomes are Unchanged, OutOfRange, or NotStart #7 respectively, with A5, A6, B0 and B2 still in their previous positions. Clearing either future on refusal disagrees on the same row even with the correct error and current height. Retargeting row 8 to B disagrees on selected map, A's required branch and B's preservation; returning success without a change fails those same observations and already fails the normal change at row 2. Restoring the right height/facing while assigning a new label at row 16 fails revision identity; restoring the discarded South frame also fails contents and frame identity.

**Shared18, initially B.** Open A at row 1. Set Start #18 at row 2 and face #18 South at row 3; only A changes and B keeps B0. Open B at row 4. At rows 5 and 6 perform the identical Set Start #18 and Face #18 South; only B changes and A stays A3. At row 7 turn #18 East while B is open. B7 is a fresh commit and A must still be #18/South at A3. A global numeric-ID-to-one-map resolver cannot make both sets of successful edits. Refusing the alias as ambiguous also differs from Changed, even if no data is altered. Retargeting row 7 specifically to A would make a *valid* unwanted change to A's own #18, so no missing-ID refusal is needed to falsify it.

These comparisons are manually derived from the domain/rules. No witness or mutant has been evaluated.

## Correspondence limits

This is synchronous, within one project and two fixed abstract maps, with an already-typed boundary. It does not decide native input ownership, routing/authorization, a stale document or revision binding, delayed feedback, compiled geometry, diagnostics, raw numeric display labels, Rust private history equivalence, allocation, persistence, or the 50-step cap. The signed #183 law is prior height-only model evidence, not imported. The merged #193 test checks 24 finite public Rust histories with disjoint IDs only. Neither evidence item is a proof of this declared Type or of production behavior at the shared-ID boundary.
