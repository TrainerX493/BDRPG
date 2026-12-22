# #162 Portal followed by wall-blocked ordinary Walk: fixed model evidence

The [source package](../../verification/portal-blocked-walk-162) composes
the actual typed PW1 catalog/settlement and unchanged approved integer
first-contact model on two fixed authored flat snapshots. Both use
Portal 19 from Tile 23 to Tile 7 and the existing adjacent Walk 7→61.
The second request consumes the actual returned state and resolves the
physical query, not a stipulated clearance result, preselected link
or newly initialized landing state.

| Fixed model | Wall width | Collision/arrival | Final Tile |
| --- | --- | --- | --- |
| Far-east Wall 43, thick | 800 mm | Blocked, leg 0, entry 36 scaled units (1,800 mm), rank 3, tag 87, authored BoundaryId43/owner61/East edge (7,0,4) | 7 (actual retained Portal landing) |
| Far-east Wall 43, thin | 400 mm | Exact endpoint graze, Clear, destination standing Clear | 61 |

Both statements compare the full typed Trace, actual nonempty route,
body and complete ordered four-solid geometry, plus actual standing
results. The separate [#251 Rust observation](I162-PORTAL-BLOCKED-WALK.md)
does not establish a Bend/Rust correspondence theorem.

## Checked results and controls

| Evidence | Author | Independent |
| --- | --- | --- |
| R5 exact stock frontend, normal math verdict and emission | Passed | Passed on identical inputs |
| Direct pinned BendTT verdict | Passed | Passed; independently emitted identical book |
| Wrong retained-destination expectation, isolated named frontend root | Intended rejection | Intended rejection, identical diagnostic and complete structured comparison |
| Separate pure-model behavior mutation, commit blocked destination | Not run by author | One independently executed intended named thick-root rejection |

The stock books match byte-for-byte: 246,175 bytes, 310 unique
definitions, SHA-256
`0fcdc94a492c5dcf10696713f4e0a22bbff7d5cacaad401f8f5990b2c537e859`.
Both mathematical paths reported ALL PROOFS CHECK. The two actual
imported-law roots and their type/body seals, source/toolchain pins
and replay receipt digests are in
[REPLAY-RECEIPTS.json](../../verification/portal-blocked-walk-162/REPLAY-RECEIPTS.json).

1. The first separate control leaves the R5 subject intact, changing
   the thick observation's retained-state expectation from 7 to 61
   in isolated root `wrong_retained_destination`. The complete
   diagnostic readback matches actual left-hand Tile 7 versus wrong
   right-hand 61 with every preceding Trace/WalkBlocked field identical.
   Both raw diagnostics have SHA-256
   `510ee8e69f2998285ee2c44ed0235e6d41c20db714832f980a48d3714839beac`.
   This is an incorrect-observation frontend rejection, not a model
   behavior mutation.
2. In the one separately executed model-behavior control, only
   `after_sweep`'s blocked branch supplies provisional `next` instead
   of actual `retained` to `named_block`; the Clear branch, actual hit
   and provenance transport and both correct stock expectations and
   proof bodies are unchanged. The frontend returned its intended
   equality rejection at `L.thick_wall_blocks`, proof line 7: actual
   left-hand Tile 61 versus correct right-hand Tile 7. Full preceding
   fields (body, ordered slabs/Wall, query, 0/36/3/87, exact Wall43
   owner61/East edge) matched; the complete terms were byte-exact
   reversals of the wrong-expectation diagnostic. Raw stderr SHA-256
   `5904f0e3fbb44e47b0717b42a885ce5dcb96fc7feb017b3316f52c1a5b7d9f45`;
   structured audit SHA-256
   `837cfb2c71359cacc3b61b1b42c259a27df2724240ea58b539953cfafe0bfab7`.
   The check stopped at the named thick root; it establishes no separate
   thin-root result and no negative emission or direct kernel verdict.

R2 (computed-pattern grammar), R3 (binder-order grammar) and R4
(unannotated constructor local type inference) stopped in stock frontend
formation, without subsequent mathematical verdict or negative control
and without OOM. R5 repaired the formation issues only. Prior attempts
are recorded as formation-only receipts, not as proof passes or theorem
refutations. All three successful review/control scopes were bounded
offline and released their guards. All ten imported Git blobs were also
read at the delivery base and matched the checked base; no imported
source copies, signed-law, production code or CI/workflow changes.

This is unsigned finite pure-model evidence, not a proof of arbitrary
Portal paths, general standing/support/swept geometry, permission or
runtime effects, physical/persistence contracts, compiler/Rust/editor
correspondence or a new signed law. #162 remains open.
