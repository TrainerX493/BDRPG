# #162 indexed first-contact selector: candidate visit-order invariance

**Unsigned two-component proposal.** Exact six-root R8 proof passed separate author and fresh independent Bend 2.0.41 frontend, mathematical verdict and direct BendTT. Both emitted books are byte-identical. No owner reference review, signature, production correspondence or hosted integration is asserted.
Original proof base: `4eb212f7b3d6bf2497b5a99fcf510e51b7a6fa43`.
Historical assembly base: `f705c39b05bdc633cc0ed8fa23905d06a0729457`.
The exact unchanged assembly/meaning locks were independently reviewed on
`cd11db6daa47371da385100a4f990fc962764474` (tree
`6df9f016f44179fdb939ac968afad5af970590ff`).
The package changes
no signed source or production file. See Master §§4,6,14 and
[objective 2 in the verification strategy](../../docs/VERIFICATION-STRATEGY.md).

## Why this is not the existing first-contact proof

- [#95/#109](../../docs/FORMAL-VERIFICATION.md#first-contact) proves
  agreement over a supplied original **ordered** list of solids and
  integer axis queries; exact ties use that list order. Its
  `first-contact/ranking.bend` scans the input list with increasing
  ranks. It does not prove that arbitrary orders/repeated visits of
  stable slots select the same result.
- [#270](../../docs/reviews/I162-WALL-ROOF-TIE.md) established one
  ordinary equal-entry Rust fixture. The lower source slot (the Wall
  in that fixture) won, not a global priority by source type.
  [#284](../../docs/reviews/I162-AUTHORED-FIRST-HIT-SCAN.md) compared
  all authored hits and the indexed winner on one different fixture.
- The current [ordinary collision selector](../../src/navigation/collision.rs)
  compares numeric entry and then the stable index of the deduplicated
  solids vector, retaining the first coincident solid and relative order
  of survivors. This is not a raw pre-deduplication insertion ordinal or
  the time it happens to visit that slot. Its indexed branch visits wide
  solids and buckets, which may repeat or reorder those stable slots.
  Selection invariance is the separate mathematical obligation
  isolated here. Candidate discovery/completeness is not proved.

## Declaration

The subject is a pure left fold over finite slot visits, each Miss or
Hit(entry: Nat, slot: Nat). Entry is an exact *integer measure in one
common unit for the entire single leg*, not an arbitrary continuous
or machine-float coordinate. The selector does not know the solids,
their geometry, source tags, or the index.

The independent order predicate peels a positive unit of distance off
both keys and then uses natural slot order at an equal distance. Miss
is greater than every Hit and equal only to Miss. Membership is an
existential witness of exact observation equality at a list element;
`HasHit` ignores misses. The independent minimum certificate requires
both (1) a selected hit actually occurred; or the result is Miss, and
(2) the selected observation is no larger than *every* observation.
This forbids fabricating a hit, selecting the wrong tie winner, or
always returning Miss when there was an admitted hit. Empty and
all-miss streams have only the Miss minimum.

Two unsigned law roots are proposed:

1. `selector_minimum`: for **every** finite visit stream, the actual
   left fold satisfies the above certificate. No precondition.
2. `same_hits_same_selection`: for every pair of finite visit
   streams with mutual membership of complete admitted hit keys
   (not equal counts or a given winner), the complete selected
   Hit(entry,slot) or Miss is equal. This permits arbitrary order,
   length, duplicates and miss insertions/removals. Coverage of the
   actual full/indexed streams is an explicit precondition, not a
   conclusion or a fact established by this model.

The pure pair theorem even allows conflicting keys for one slot.
Applying it to an immutable collision query *also* requires coherent
per-slot contact observations and independent verification that no
admitted key was dropped or invented. The model does not establish
coherence, physical obstruction identity or the mapping of a stable
slot to a real source. The subject is a model, not a call into Rust.
It proves nothing about the exact Rust floating-point contact estimate,
near ties, candidate index coverage, runtime permission, standing,
clearance, geometry, or multiple-leg ordering. No law asserts that
Wall always beats roof.

## Proof decomposition

1. Show the strict subject improvement Boolean implies independent
   lexicographic order, and its negation implies the opposite
   non-strict order. Use structural induction on paired natural
   distances, and slot induction only when both distances are zero.
   Prove reflexivity, transitivity and antisymmetry for the independent
   order by structural Nat induction. Handle Miss as the top element.
2. `offer(a,b)` has an origin witness: it is equal to a or b. Also
   prove it is at most each. This is the exact one-step subject,
   rather than a separate sorting implementation.
3. Induct on the remaining stream for `scan_from(rest, acc)` having
   a Minimum certificate for `acc <> rest`. In the step, recurse
   with the actual `offer(acc, head)` as the new accumulator.
   Expand its leading membership witness back to acc/head using
   origin; transport its lower bounds back to both via transitivity.
   This avoids an assumed associativity of the chooser or an assumed
   winning candidate. Strip the initial Miss sentinel (a Hit cannot
   equal Miss) to conclude `selector_minimum`.
4. Two minimum certificates over streams with mutual `HasHit`
   functions give the same winner: transfer each selected hit's
   membership across streams and read the other's lower bound.
   Antisymmetry gives exact observation equality. If exactly one
   selected result is a Hit, coverage gives that hit in the
   Miss-selected stream, contradicting the lower-bound condition.
   Two miss results are reflexive.
5. Independently verify concrete literal obligations. The equal-entry
   pair has lower slot 0, higher slot 3, and both orderings with
   duplicates and misses are accepted. A strictly earlier hit with
   slot 9 beats a later slot 0. Empty and all-miss streams return
   Miss, and a real entry at distance 0 is not a miss.

### Checked mathematical evidence and remaining gates

The pinned [Bend 2.0.41 toolchain](../toolchains/bend-2.0.41/README.md)
was used for author and independent verification of all six roots.
Both exact emitted books passed direct BendTT on the pinned kernel.
The prior four-literal author controls rejected wrong tie, wrong
distance priority and always-Miss at their intended named obligations;
the first strict-control quantity error was not counted. The distinct
earlier minimum certificate projection rejected an empty-stream
certificate on author and independent runs. The full R8 wrong SameHits
source proof was rejected at the intended equality in both runs;
the independent run additionally rejected the exact direct wrong
book with unchanged Type and 96 other definitions. See the separate
receipt record for exact hashes and boundaries.

Existing Rust #270/#284 remain bounded context, not a Rust–Bend
correspondence proof for this new theorem. A real index must separately
establish coherent observations and equal admitted key sets. The
independent mathematical and semantic review is evidence for these
unsigned propositions, not owner reference review or approval.

## Proposed declarations and evidence

Two distinct unsigned [minimum (FC-MIN1)](laws/FC-MIN1.md) and
[equal admitted hit set (FC-SET1)](laws/FC-SET1.md) component locks pin
only their respective meaning, with exact reached project definitions,
alias resolutions, dependency edges, external Base and emitted Types.
The four literal roots are supporting evidence, not additional signatures.
Proof-source closure and exact toolchain/replay receipts are separate.
See the [review record](../../docs/reviews/I162-FIRST-CONTACT-VISIT-ORDER-PROOF.md)
and [receipt pins](REPLAY-RECEIPTS.json). The receipt record preserves the
historical proof assembly; the review record also documents later independent
semantic and source-gate review. The dedicated bounded source-only Verify
step checks the exact package, source manifests, lock and Type identities
and pinned toolchain record, without running Bend or editor/runtime checks.
Independent tests of the exact unchanged gate passed 17/17 cases (two
valid baselines and fifteen intended isolated rejections) against the
historical package digest
`3d022f9b0a23f84f8639337fc9ffd99357cad542a4ee0fd37b817b04dcf0a77e`.
The final documentation-only repin changes the package digest, not the
checker, mathematical sources or meaning locks. Verify pins the exact
package at invocation; hosted check results belong to its PR check record.
Existing signed/archival material, toolchain and other Verify steps are unchanged.
Issue #162 stays open. No signature or publication is implied.
