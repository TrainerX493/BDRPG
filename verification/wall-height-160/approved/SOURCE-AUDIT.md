# #160 B3 | source-only binder audit

B2's frozen pure check stopped at the destructure of episode in apply_contract.bend:89, after matching the later effects parameter. B3 does not replace that receipt or claim any B2 proof was checked.

- ChangedTrace now takes effects first, matches exactly the same two-effect list, and forwards the episode to ChangedCommitState. That helper destructures the episode and its shown offer, then returns the same two offer equalities and the same CommitState duty. The fallthrough is still Empty. The one call site passes the arguments in the new order.
- The changed height, fresh revision, capped Undo, cleared Redo, Unsaved transition and unchanged remainder are the same CommitState definition. No other result arm, lifetime/availability rule, requirement, model constructor or example changed.
- The pinned Bend 2.0.40 guide requires parameter or pattern-bound scrutinees, in binder order, with no ordinary let before a parameter match. Accepted #183 tape_subject.bend illustrates direct dispatch and frame_at's ordered two-parameter match. Accepted #182 coplanar_semantics.bend route_ok illustrates destructuring bound fields before the next later binder. Pinned Base Nat.divmod.go illustrates a later parameter match nested immediately under an earlier one.
- wall_height_apply_160.bend: exact same Type and witnesses. Its local lets are followed by returned terms, not matches.
- apply_port.bend: structural data declarations only. No matches.
- apply_subject.bend: same_address/same_offer destructure their parameters in order; the simple selectors and committed/evaluate destructure first. all_live, in_values, upper_bound, eligible_result, resolve_current, resolve and evaluate_confirmation each match a parameter directly with no preceding computation. evaluate passes its computed legal Boolean into the parameter-only helper.
- apply_contract.bend: Member, Addresses, StillLive, Continuous and TargetsBound directly match the indicated parameter. KeepsNewest matches cap and raw in binder order, then the later kept parameter without an intervening let. Current, Prerequisites, EqualHeight, CommitState and A2Conforms destructure only direct parameters or earlier fields before later ones. ChangedTrace and ChangedCommitState now use separate match boundaries as described above. All other definitions are Type expressions without a match.

This is an inventory and source comparison, not a guarantee of parser acceptance. A permitted declaration-only check may add a separate receipt. No runtime or proof result is implied.

## Exact source deltas

| File | B2 SHA-256 | B3 SHA-256 | Change |
| --- | --- | --- | --- |
| wall_height_apply_160.bend | d0e6d760b7bafdca6d03eb9cfc5dbc472e3c1c32f8a1685ea719abeabb9c0fa1 | d0e6d760b7bafdca6d03eb9cfc5dbc472e3c1c32f8a1685ea719abeabb9c0fa1 | None |
| apply_port.bend | dc0dcc1c7d8348db673fcc358935c62fd710fa3852043309c4b8d22227c7ce9b | dc0dcc1c7d8348db673fcc358935c62fd710fa3852043309c4b8d22227c7ce9b | None |
| apply_subject.bend | bee3206bd3408effc07d7c59d0c0458f4f81022f114f80a971530b5965d6a312 | bee3206bd3408effc07d7c59d0c0458f4f81022f114f80a971530b5965d6a312 | None |
| apply_contract.bend | 1e297f45302ffda27412616a93834f337018090b0bcfd388da113e93540dc0e8 | d7c7adaa833b7b81ebf1b068f95b55d14cfef3b8230192c34578506a854610a2 | Binder-order refactor in ChangedTrace and its one caller |
| MEANING.md | d49dcc3676d3dd5b393154d208d2114c409ed7677dabde03738b361898153842 | 6297a9be886aae6cfbea25e121ea6e9a57a7212e138ac2eec55e005105675ecd | B3 status and the B2 parse failure |
