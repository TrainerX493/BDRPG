# #162 production correspondence and coverage

[Issue #162][issue] · Read against [master `6edfb147`][baseline]

This covers the issue's scope-map deliverable under the [#159 strategy][strategy].
It records existing evidence, not a new replay or a proof that Rust implements
Bend. It does not complete the later replay, statement and approval
deliverables, reopen or change #94–#98, or resolve #99 or #126.

## Scope map update at master `23de96d`

This addendum records public evidence through [`23de96d`](https://github.com/TrainerX493/BDRPG/commit/23de96d0f042b6e86dc97be64cf10aa05420d73e).
The original path and permission inventory below keeps its own revision
pin. The [formal index](https://github.com/TrainerX493/BDRPG/blob/23de96d0f042b6e86dc97be64cf10aa05420d73e/docs/FORMAL-VERIFICATION.md) links the signed
specifications and proof receipts; normal Verify checks proof-source bytes
rather than replaying the proofs. No checks were rerun for this update.

| Boundary | Checked Bend model, signed where noted | Finite Rust evidence | Still open |
|---|---|---|---|
| **Topology and Portal** | [Signed R3][r3-sign] covers ordinary four-way links and typed step results under its stated assumptions. [Signed PW1](https://github.com/TrainerX493/BDRPG/pull/246#issuecomment-7878836101) covers each admitted immutable snapshot, one at a time: the modeled ordinary cardinal Walk consumes the actual Portal-returned state. A separate request for an absent full-width ID retains A. | [#252](https://github.com/TrainerX493/BDRPG/pull/252) matched the typed keys, selected endpoints, travel kinds and committed tiles on one positive authored Portal→Walk trace. This opt-in comparison is empirical, not a proof replay. | General topology and Portal geometry, permission policy and Rust refinement are not established by this witness. |
| **Coplanar support and route order** | [Signed R7][r7-sign] and [independent proof receipts][r7] cover rational whole-footprint support on the closed two-floor union and canonical straight route order. | The [flat route][flat-route] and [out-and-back][return] cases check finite route and standing readbacks; no new case is added here. | No general Rust support or sweep proof, or bridge to the full real-valued continuum. |
| **Integer first contact** | The [#95 statement approval](https://github.com/TrainerX493/BDRPG/issues/95#issuecomment-7711508809) pins the model target and inputs. The separate [#109 Bend proof][contact-model] establishes agreement on Clear or exact leg, distance, original list rank and source on supplied ordered solids and integer axis-aligned queries; it is not a Rust result. Ties follow the model's original list order. | The [ordinary Rust sweep](https://github.com/TrainerX493/BDRPG/blob/23de96d0f042b6e86dc97be64cf10aa05420d73e/src/navigation/collision.rs#L172-L251) selects a winner. The [two-slab fixture](I162-FLAT-TWO-SLAB-ORDER.md) checks strictly ordered sources in both directions of a flat Walk with authored `CustomSurface` slabs, not equal entry. | These receipts do not compare ordinary equal-entry source/order or establish agreement with an independent complete scan. |
| **Fixed wall-grazing snapshots** | [Signed W500/W600](https://github.com/TrainerX493/BDRPG/pull/266#issuecomment-7900015494) cover two fixed snapshots: W500 touches without penetration and returns from a standable East pose to the complete West state; W600 reports contact 250 mm along the attempted leg and retains West without advancing. | [#256](https://github.com/TrainerX493/BDRPG/pull/256) checks touch, arrival, standing and return at two placements. [#259](https://github.com/TrainerX493/BDRPG/pull/259) checks the exact blocking Wall and retained West. [#268](https://github.com/TrainerX493/BDRPG/pull/268) measures that Wall's entry as 1/8 of the attempted leg (250 mm), not movement. | #268 observes one winner and a derived standing centre, not a tie, a general slot-to-rank mapping or the model's complete Frame. |
| **Smooth ramps and side landings** | The cited flat and fixed-snapshot proofs do not establish graded support. | [#243](https://github.com/TrainerX493/BDRPG/pull/243) checks a side landing, return and uphill continuation at a pitch change. [#255](https://github.com/TrainerX493/BDRPG/pull/255) adds the downhill return in the same Preview. These are finite route-point, committed-tile and standable-arrival checks. | Continuous ramp support, swept clearance and runtime effect ordering are not established. |

The [historical wall/slab tie discrepancy][contact-tie] (8 of 56 ties on
`66f379f`) and [#99's fractional CustomSurface case](https://github.com/TrainerX493/BDRPG/issues/99) are
separate records. Neither was remeasured here or shown fixed by the cited
Rust fixtures.

[PR #270](https://github.com/TrainerX493/BDRPG/pull/270) merged after this
map's baseline as [`8c2949f`](https://github.com/TrainerX493/BDRPG/commit/8c2949fee776bdbf79728462241fce737c15edfc).
The [test receipt](https://github.com/TrainerX493/BDRPG/blob/8c2949fee776bdbf79728462241fce737c15edfc/docs/reviews/I162-WALL-ROOF-TIE.md)
and [independent review](https://github.com/TrainerX493/BDRPG/pull/270#issuecomment-7901842452)
cover the exact Rust sources on that commit.
In one ordinary Walk, the actual Wall and full-tile roof both enter
at 250 mm along the attempted leg. The Wall wins; the Walk is refused
and West remains unchanged on the same compiled map. A separate
wrong-priority control still refused the Walk and retained West, but
failed only the Wall-priority assertion. Unlike #268's singleton,
this is a tie; it does not remeasure the historical 8-of-56
discrepancy or #99.

This adds one ordinary equal-entry witness, not general tie order,
full-scan agreement or Rust/Bend correspondence. [#162][issue] remains
open.

## Evidence addendum (2026-12-21)

These entries record merged evidence at the linked commits. They do not change the earlier baseline or report a new replay.

| Boundary | Observed result | Still unestablished |
| --- | --- | --- |
| Fractional stair crossing | [#276](https://github.com/TrainerX493/BDRPG/blob/23bcabadc9ecd19d6353173b18235b6b0cd7e660/docs/reviews/I162-STAIR-FIRST-TREAD.md) reads both compiled flights in the fixed four-floor, 700 mm-rise fixture. The first lifts and tread surfaces are at 700/3 and 6100/3 mm, unchanged across body heights; the readback tolerance does not apply to clearance. At 1,800 mm the stored Stair allows Preview to reach B. At 1,801 mm it reports `StairTread(TransitionId(2))` and Preview remains at A. | The obstruction identifies the upper flight, not a winning tread index. No contact fraction, independently checked horizontal tread bounds, or Bend correspondence is established. |
| Ramp side landing, #27 to #61 | [#274](https://github.com/TrainerX493/BDRPG/blob/e6ca25ce1ba1da9a54625e9d590c2d13bf71ee68/docs/reviews/I162-PROFILED-SIDE-SWEEP.md) observes a 12.5 mm drop in the compiler's profiled sweep and Preview arrival at #61. With one roof added, both endpoints still admit standing, but `CustomSurface #1` blocks the Walk and Preview remains at #27. Separately, [signed RS-S1 (#275)](https://github.com/TrainerX493/BDRPG/commit/3528a2e5b3d3644968c329327c6945e07683ce5d) proves that the fixed Bend run projects to `Forward`: a left-closed/right-open span, a transfer, a left-open/right-closed span, and arrival at the full Tile Space ID #61, in that order. | The Bend projection does not establish transfer or arrival coordinates, support, or clearance. The Rust fixture does not measure the roof contact fraction or establish correspondence with the model. |
| Indexed first contact on one flat Walk | [#284](https://github.com/TrainerX493/BDRPG/blob/fab5b8be2d9dafeeb2734da19301905b4e2a1bc9/docs/reviews/I162-AUTHORED-FIRST-HIT-SCAN.md) compares the actual indexed Rust sweep with an independent scan of four authored solids. The typed hits, winner and stored traversal agree: roof at 250 mm before Wall at 1,950 mm; Wall only at 1,950 mm when the roof head-grazes; no hit when both merely graze. A distance-only control failed the hit comparison despite retaining the same roof winner and blocked result. | One fixture, not a new tie check, a general index or contact-order guarantee, or Rust/Bend correspondence. |

## Evidence addendum at master `d615620` (2026-12-22)

The entries below extend the earlier scope maps through [`d615620`](https://github.com/TrainerX493/BDRPG/commit/d615620c2a6c5969e5c464c0399b416e7076150f).
Only the exact scopes authorized by the linked sign-offs are signed; other
checked model roots and Rust/native observations are separate evidence.
Nothing was replayed for this update. Standard Verify is not a Bend proof replay.

| Boundary | Bend model or signed component | Rust / native observation | Still unestablished |
| --- | --- | --- | --- |
| **Ordinary elevation graph** | [#297](https://github.com/TrainerX493/BDRPG/blob/4cfba3f2488b61dfcb0a22aa3b735fa8525d0c37/docs/reviews/I162-ordinary-default-topology.md) checks seven fixed graphs: both reciprocal chains (0.0→0.3→1.0 and 0.0→0.7→1.0), direct 1.00 and 0.71 refusal, either facing Wall and an explicit lower allowance. [Signed OR-RC1 (#301)](https://github.com/TrainerX493/BDRPG/pull/301#issuecomment-7942987251) classifies the two actual crossings in [one fixed authored pair](https://github.com/TrainerX493/BDRPG/blob/83dccec94392fe7c4116626d94cd8913a98ebb94/verification/ordinary-reciprocity-162/laws/SPEC.md) at every positive natural rise and five single-Wall/no-Wall choices: both admit exactly through 70 ticks (0.70 Elevation inclusive) unless either facing side has a Wall. #297 is unsigned. | [#300](https://github.com/TrainerX493/BDRPG/blob/f559bf6139a4161a3290274eb8ab98694f8ec2ba/docs/reviews/I162-ORDINARY-DEFAULT-RUST-READBACK.md) compares the complete compiled key/payload maps of the seven fixed #297 cases using the saved #288 fixture; either facing Wall removes only its own pair. A wrong stale-Wall result loses the unrelated pair and fails the independent comparison. | Fixed complete-map agreement, not arbitrary compiler equivalence, physical support or clearance; OR-RC1 does not classify every edge of an arbitrary map. |
| **One ordinary move at a time** | [#302](https://github.com/TrainerX493/BDRPG/blob/4eb212f7b3d6bf2497b5a99fcf510e51b7a6fa43/docs/reviews/I162-ORDINARY-STEP-CHAIN.md) checks both directions of both fixed chains, missing-link refusal of a direct skip and continuation from the actual returned or retained TileId. Unsigned; this consumer does not model physical support or clearance. | [#288](https://github.com/TrainerX493/BDRPG/blob/23060735aad757fb136c17b4d08cd876f3f38b72/docs/reviews/I126-ordinary-elevation-neighbors.md) completes #126: real private-Sway Preview walks both chains in both directions in Steps and Ramps, one neighboring Tile Space per move; a direct 1.00 rise is refused. | No general state/geometry correspondence, physical motion or permission/effect ordering follows from the fixed chain proof. |
| **Portal selection and subsequent Walk** | [#307](https://github.com/TrainerX493/BDRPG/blob/f705c39b05bdc633cc0ed8fa23905d06a0729457/docs/reviews/I162-TWO-LIVE-PORTAL-CATALOG.md) checks two live Portal IDs sharing low 32 bits and an absent third ID, in both catalog orders. [#310](https://github.com/TrainerX493/BDRPG/blob/a272dc2f5d00f4aeb6829dc9497bb9482a127e09/docs/reviews/I162-PORTAL-BLOCKED-WALK-PROOF.md) checks two fixed Portal→Walk snapshots: after arriving at Tile 7, Wall 43 blocks the Walk and retains 7; a thinner, exact-graze Wall permits committing 61. Both are unsigned, not changes to the signed PW1 scope. | [#241/#247](https://github.com/TrainerX493/BDRPG/blob/74c4a2a2bfc4515952bf123f40ae761a79a4842f/docs/reviews/I162-PORTAL-LINK-IDENTITY.md) check live full-width selection and missing-ID retention in separate Rust fixtures; [#251](https://github.com/TrainerX493/BDRPG/blob/141e1be9f0939f1d5b359c8207a6a62c64bea36a/docs/reviews/I162-PORTAL-BLOCKED-WALK.md) observes the blocked Walk retaining the Portal landing. | The Rust observations and these new model fixtures do not establish a direct correspondence for arbitrary catalogs, physical queries, runtime history or permissions. |
| **First-contact selector** | [Signed FC-MIN1](https://github.com/TrainerX493/BDRPG/blob/5fb4d0ecff04edc4a5e91c688b54bbbde329fd5a/verification/first-contact-visit-order-162/laws/FC-MIN1.md) selects an actual Hit of minimum exact entry distance, then minimum stable slot, or Miss if none; [signed FC-SET1](https://github.com/TrainerX493/BDRPG/blob/5fb4d0ecff04edc4a5e91c688b54bbbde329fd5a/verification/first-contact-visit-order-162/laws/FC-SET1.md) equates selections from finite lists with the same complete admitted Hit keys, independent of order, duplicates or Misses. [#309 sign-off](https://github.com/TrainerX493/BDRPG/pull/309#issuecomment-7961377239) binds only those abstract statements and their definitions. | The earlier #284 authored full-scan comparison and #270 tie case remain finite Rust observations. They are not a proof that candidate visits satisfy FC-SET1's premise. | Candidate-set completeness from production geometry/indexing, slot provenance, floating-point contact exactness and cross-leg composition are open. The historical tie discrepancy has not been remeasured here. |
| **Ceiling and ordinary Step headroom** | [#308](https://github.com/TrainerX493/BDRPG/blob/cd11db6daa47371da385100a4f990fc962764474/docs/reviews/I162-CEILING-CONTACT.md) checks four supplied-box standing and horizontal-sweep outcomes (exact head touch vs one-unit overlap). [#311](https://github.com/TrainerX493/BDRPG/blob/c9c4ba785de05a5e30b9f4a4eef452e327628daa/docs/reviews/I162-ORDINARY-STEP-HEADROOM.md) checks two fixed three-leg Step routes with both endpoints clear; the lower roof blocks ascent leg 1 at distance 2 and descent leg 0 at distance 1. These are unsigned fixed model checks. | [#317](https://github.com/TrainerX493/BDRPG/blob/d615620c2a6c5969e5c464c0399b416e7076150f/docs/reviews/I162-ORDINARY-STEP-HEADROOM-RUST.md) compares #311's two-case expected results with a 500 mm/model-unit authored Rust fixture. Exact head touch clears both directions; the overlap reports Custom Surface 7 at 1,000 mm into the ascent lift and 500 mm into descent's first leg, retains each origin, and the clear round trip commits each destination. Wrong entry distance is detected even with unchanged obstruction identity. | Bounded shared-expectation comparison, not a proof of support or general clearance: the model roof slab and Rust plane differ, their ranks/slots are mapped only for this fixture, and the Rust trace admits its ordinary full-scan fallback. |
| **Mixed ramp / Step collision and support transfer** | No new signed physical support guarantee follows from the ordinary graph or ceiling results. The earlier RS-S1 projection is still bounded. | [#293](https://github.com/TrainerX493/BDRPG/blob/3ef5e7324e11d49d605664f9a3a22e9f65ccaebe/tests/mixed_profiled_walk.rs) checks eight mixed profiled Walk cases: clear round trips and refusals retaining the correct origin with the Wall or roof, including a direction-dependent first obstruction. #288 also observes one 268.75 mm ramp-side support transfer, refused at 268 mm allowance and admitted at 269 mm with the same graph. | The #293 contact thresholds are analytic expectations, not measured internal distances; #288's transfer is one fixture, not continuous or general support. |

The earlier #126 and #99 defects are separately closed: #288 verified the
ordinary-neighbor default; [#273's exact-touch repair](https://github.com/TrainerX493/BDRPG/blob/45a9a33a15c428e281b34c2f10c79bdb41737b08/docs/reviews/I162-I99-EXACT-TOUCH.md)
covers the specified off-cell CustomSurface cases. Neither is a general
resolution of #162, and the earlier revision-pinned observations remain
historical.

[#162](https://github.com/TrainerX493/BDRPG/issues/162) remains open: general authored-to-compiled geometry,
body and support semantics (especially graded/mixed routes), complete
candidate and tie correspondence, and runtime permission/effect/snapshot
coupling still need their own evidence or exact approved statements.
For [#286](https://github.com/TrainerX493/BDRPG/issues/286), the new ordinary Step comparison advances
the replacement checks but does not yet cover the required mixed collision
and support behavior after legacy-flight exceptions disappear. #286 also
has independent replacement-map and format gates; it does not require
closing unrelated #162 work. Legacy Stair is not retired here, and the
existing historical receipts and locked laws are unchanged.

## Addendum: stair flights retired (2026-12-23)

[#286](https://github.com/TrainerX493/BDRPG/issues/286) removes the stored Stair, its derived flight and `StairTread` from the kernel, so
the "Fractional stair crossing" entry above and other observations of
flights describe their linked revisions only. The seven `ordinary-default`
cases are now built from literal heights and saved and reopened, because the
current reader refuses the saved #288 fixture. No Bend model, law, lock or
historical receipt changed, and no signed scope grew.

## Addendum: height on ramps and steps (2026-12-23)

The "Smooth ramps and side landings" and "Mixed ramp / Step" rows above list single fixtures for where the body rests.
[The generated comparison](I162-HIGHEST-SUPPORT.md) adds the approved rule itself: the body base is the highest point of
the two floors under its footprint. On 8,000 generated layouts the compiled ramps, standing heights, every straight piece
of both routes (apart from a millionth at each end) and the verdicts match that rule, worked out from the authored heights and Smooth uphill choices. It
covers unstacked floors in open space. Obstacles over a ramp keep their own fixtures above, and none of this is a proof
or a Rust/Bend correspondence.

## Addendum: comparison with the signed models (2026-12-25)

[#97](I97-PRODUCTION-CORRESPONDENCE.md) maps every signed law to today's code. The signed models for contact, links and
headings now answer generated questions, and the normal suite [compares the game with those answers](../../verification/production-97/README.md).
Three kinds of statement above are out of date:

- **The historical tie discrepancy "has not been remeasured".** It has, and it is gone. On the same 420 maps the game named
  the roof in 8 of 56 ties, and now names the wall in all 56. #273 fixed it.
- **First contact: agreement with an independent complete scan, and tie order, are open.** Both are now sampled for the first
  contact. The model has no index and takes the solids in order. 3,002 scenes and 2,001 authored maps name the same first
  solid, ties included, for ordinary floors, steps, walls, doors and Custom Surfaces. The comparison also found two cases
  where [rounding gave another answer](I97-PRODUCTION-CORRESPONDENCE.md#2-two-differences-from-the-contact-law). One is
  fixed. The other, a roof very far from the middle of a map, remains.
- **First-contact selector: whether the index finds every hit, and slot provenance, are open.** Both are now
  sampled on the 3,002 scenes. FC-SET1 applies only if the index finds the same hits, each with the same distance and
  slot, as a look at every solid that is left after repeated ones are dropped. [A test](../../verification/production-97/README.md#what-is-compared)
  compares every hit of both searches with whole-number arithmetic, and the solids that are left with the scene's own
  list without later copies. None differs, up to the rounding of doubles. For authored maps, ramps and the game in general both stay open.

At the December 25 checkpoint this was agreement on those inputs, not a proof about Rust.

**Subsequent coverage at master [`66fd6f01`](https://github.com/TrainerX493/BDRPG/commit/66fd6f011ffc6efc69628b485c4cd560b69f8f79) (2027-01-01; no new replay).**

- [Signed PM1 (#356)](https://github.com/TrainerX493/BDRPG/pull/356) extends the highest-support, open-way and lift bounds to the model of unstacked painted maps with Step/Ramp finishes and no doors, roofs, custom surfaces or portals, under its stated body-size premises. Its [normal comparison](https://github.com/TrainerX493/BDRPG/blob/66fd6f011ffc6efc69628b485c4cd560b69f8f79/verification/painted-map-162/README.md#the-model-and-the-game) samples 303 maps. A separate check adds doors to 61 of them and compares heights/lifts, not whether doors permit passage.
- [#401](https://github.com/TrainerX493/BDRPG/pull/401) moved a door's opening to count from the highest floor joined through it while keeping the frame on the painted floor. [Signed PD1 (#412)](https://github.com/TrainerX493/BDRPG/pull/412) covers fitting through doors in PM1's model; [347 maps](https://github.com/TrainerX493/BDRPG/blob/66fd6f011ffc6efc69628b485c4cd560b69f8f79/verification/painted-doors-162/README.md#the-model-and-the-game) compare the game with its answers. Neither signed model proves the Rust contact check; PD1 excludes stacked floors, custom surfaces, portals, headroom under other floors, unjoined doors, bodies that do not fit between their walls, and runtime door permission. The package notes that the model can differ from Rust over a very low frame; those maps did not hit that case, which cannot arise at the default sizes.
- The [current whole-map correspondence inventory](https://github.com/TrainerX493/BDRPG/blob/66fd6f011ffc6efc69628b485c4cd560b69f8f79/verification/production-97/README.md#what-is-compared) has 2,003 authored maps (the 2,001 above is historical). #401 re-asked 330 map questions. [#422](https://github.com/TrainerX493/BDRPG/pull/422) made walls saved records; compile adds none, and canonical saved wall/door order precedes floors in ties. It re-asked 506 map questions: 286 answers changed only in reported solid identity, not leg or distance. The whole-map Rust API comparison sees the obstruction identity, not its leg/distance. The separate complete-hit scene sample still does not cover authored maps or ramps.

General stacked-floor/roof support and swept clearance, authored-map candidate-set completeness, runtime permission/effect ordering, and the [known distant-roof rounding difference](https://github.com/TrainerX493/BDRPG/blob/66fd6f011ffc6efc69628b485c4cd560b69f8f79/verification/production-97/README.md#known-difference) remain open. [#162][issue] is not complete; no scope, signed source or proof verdict is changed.

## 1. Topology and committed steps

[The compiler][compile] takes authored Tile Space IDs and cells and publishes
directed `LinkId::Neighbor(from, to)` keys and typed link payloads. The
[plan and heading laws (#55/#72)][plan] are prior model results; the historical
Rust exchange compares sorted link multisets, not production iteration order
or full-width ID transport.

- **R3 [#197][r3] ([signed][r3-sign])** checks the exact zero-or-one Walk
  bucket at each ordered key for a nonempty same-level layout with distinct
  sites, signed 32-bit axes and distinct unsigned 64-bit IDs. A valid modeled
  step commits the stored destination; refusal keeps the current tile. The
  model assumes standing, clearance and unconditional permission and does not
  prioritize two simultaneous faults.
- **Finite Rust.** [#186][origin] checks a wrong-origin refusal and a valid
  directed step. [#190][corner] and [#191][components] check a corner and
  reciprocal walks in separated components. [#194][board] compares exact
  links and minimum committed moves on 511 occupancy masks and 2,304 Starts
  of a fixed 3×3 board; it already exercises large IDs. [#199][sparse]
  adds nine tiles at the signed X/Z limits with IDs sharing their low 32 bits.
  The public table agrees on 10 directed Walks across 81 ordered pairs,
  without wraparound links, and all 10 steps commit to the exact IDs in the
  [independent refreshed run][sparse-run].

The Rust table shows stored entries, not attempts overwritten during
insertion. These fixtures do not certify arbitrary maps, every route or
future angled modes.

## 2. Standing, support and swept contact

The [standing pose and route readbacks][readbacks] do not decide clearance.
The [physical compiler][physical] derives standing obstructions and traversal
verdicts separately: the ordinary flat path tests a standing point with
`Collision::at` and a Walk with `Collision::sweep`.

The [R7 entry checks][r7-domain] require two square floors with distinct
Tile Space IDs sharing a cardinal edge and an elevation, and a square body
narrower than a tile. The route starts and ends at the authored centres in
order and names the correct world, snapshot, map and directed Tile Space IDs.
The model rejects a wrong address even if the geometry is supported.

| Boundary | Model or production evidence | What is still unverified |
|---|---|---|
| **Authored Wall → standing obstruction** | [#171/#174][standing] derive the pose and canonical edge from authored data. Narrow bodies clear; wider bodies name the exact local authored Wall. Omitting one Wall clears its tile, not the other. | These are standing-only fixtures, not evidence of supported arrival or clearance in motion. |
| **Authored floor pair → supported route** | [R7 162.S/162.C (#182)][r7] ([signed][r7-sign]) equate finite interval support with the whole footprint on the closed coplanar union at every rational position, and the canonical check with an ordered straight centre-to-centre route. Canonical implies support, not conversely. [#175][flat-route] checks public `walk_route` readback against an independently calculated strip and observes both crossings and standing at both ends, not the arguments passed to the collision sweep. [#187][return] checks two axes and a translation with one Preview per out-and-back. | No general Rust footprint or route-order proof, real-continuum bridge, or supported-arrival guarantee. |
| **Authored geometry → query inputs → contact** | For a supplied body, ordered solids and an integer axis-aligned query, [#95/#109][contact-model] equate Clear or the exact leg, entry distance, original rank and source in Bend. [#177][raw] records the actual flat slabs and standing/sweep endpoints. [#180][indexed] traces indexed candidate visits for the linked walk, including buckets, slots, typed floor IDs and expanded bounds on the two-floor fixture. | The trace shows candidate visits, not hits, their order or agreement with an independent full scan. The [ordinary Rust comparator][collision] uses binary64 and reports the winning obstruction source, not the model's full answer. The handoff is not established for arbitrary maps, ties, steps, ramps or custom surfaces. |

At the earlier Rust snapshot `66f379f`, the [#95/#109 receipt][contact-tie]
reported that 8 of 56 exact ties chose a slab instead of the earlier wall.
That is a historical discrepancy, not a fresh replay, a finding about current
behavior or evidence of a fix.

## 3. Runtime permission

On one compiled map, [Preview][follow] checks the requested link and its
origin, then the physical verdict, then calls the supplied permission
callback. The convenience `follow` always allows at this final check. Only
success changes the current tile. The [existing door regression][door]
separates a physically clear route from a caller's denial. The #186 and #190
fixtures check that a wrong-origin and a missing-link request, respectively,
never reach the callback. Neither the signed models nor these
finite observations establish a game permission policy, stateful effect
ordering or behavior across compiled snapshots.

## Next positive fixture, proposed only

Status: [#237](I162-PORTAL-WALK.md) implemented and verified this fixed
positive Rust fixture. The text below records the original proposal.

In one compiled map, follow an authored one-way Portal across a gap to a
clear flat wing at a different elevation. Continue with an ordinary local
Walk in the **same** engine Preview. Derive both typed link keys and payloads,
ordered destination IDs and landing centres from the authored records.
Compare the `Portal` then `Walk` verdicts, each committed ID and a separate
standing query at each landing. A Portal checks endpoint occupancy, not a
sweep across the gap.

The [same-level portal replay][portal-reachability] checks reachable and
return sets from compiled links, including a Portal followed by a Walk.
The [cross-elevation fixture][portal-elevation] follows a Portal in
isolation. The proposed fixture checks the ordered handoff from one move to
the next against authored expectations. It is not a native Teleport UI
check, a law claim or approval to implement or run it.

[issue]: https://github.com/TrainerX493/BDRPG/issues/162
[baseline]: https://github.com/TrainerX493/BDRPG/commit/6edfb147125d45173645d480d9ecd4b6c6e137f7
[strategy]: https://github.com/TrainerX493/BDRPG/blob/6edfb147125d45173645d480d9ecd4b6c6e137f7/docs/VERIFICATION-STRATEGY.md#staged-coverage
[compile]: https://github.com/TrainerX493/BDRPG/blob/6edfb147125d45173645d480d9ecd4b6c6e137f7/src/navigation.rs#L362-L388
[plan]: https://github.com/TrainerX493/BDRPG/blob/6edfb147125d45173645d480d9ecd4b6c6e137f7/docs/FORMAL-VERIFICATION.md#approved-connection-laws
[r3]: https://github.com/TrainerX493/BDRPG/blob/552085a9961da2600811e65945c4111107c7e560/docs/reviews/I162-ordinary-four-way-proof.md
[r3-sign]: https://github.com/TrainerX493/BDRPG/pull/197#issuecomment-7829440314
[origin]: https://github.com/TrainerX493/BDRPG/blob/9fea002cee9bf4ec36af0cddfa5e9def925ffdc8/docs/reviews/I162-FLAT-WALK-ORIGIN.md
[corner]: https://github.com/TrainerX493/BDRPG/blob/4a36cea6dcd3bbb2961eefde8ab45b89970b1a1f/docs/reviews/I162-FLAT-CORNER-WALK.md
[components]: https://github.com/TrainerX493/BDRPG/blob/159e4a8280b166dac9c83742c830f5f3fe9a64fb/docs/reviews/I162-AUTHORED-FLAT-COMPONENTS.md
[board]: https://github.com/TrainerX493/BDRPG/blob/f3f58898efd081ec1647b52c44ef12921b8738de/docs/reviews/I162-FOUR-WAY-MOVE-COUNTS.md
[sparse]: https://github.com/TrainerX493/BDRPG/blob/6edfb147125d45173645d480d9ecd4b6c6e137f7/docs/reviews/I162-ordinary-four-way-proof.md#sparse-rust-correspondence-at-the-signed-cell-limits
[sparse-run]: https://github.com/TrainerX493/BDRPG/pull/199#issuecomment-7830265941
[readbacks]: https://github.com/TrainerX493/BDRPG/blob/6edfb147125d45173645d480d9ecd4b6c6e137f7/src/navigation.rs#L690-L747
[physical]: https://github.com/TrainerX493/BDRPG/blob/6edfb147125d45173645d480d9ecd4b6c6e137f7/src/navigation.rs#L538-L597
[standing]: https://github.com/TrainerX493/BDRPG/blob/03416db468248ddcf3abfad5251b960870b4f00a/docs/reviews/I162-FLAT-STANDING.md
[r7]: https://github.com/TrainerX493/BDRPG/blob/901dfda766d77486875efbf80d88dc55cc9a8b01/docs/reviews/I162-coplanar-proof.md
[r7-domain]: https://github.com/TrainerX493/BDRPG/blob/901dfda766d77486875efbf80d88dc55cc9a8b01/verification/coplanar-162/statements/coplanar_semantics.bend#L45-L88
[r7-sign]: https://github.com/TrainerX493/BDRPG/pull/182#issuecomment-7821698636
[flat-route]: https://github.com/TrainerX493/BDRPG/blob/b2bc8e303ef4730e3cdb436ee83486a07597574a/docs/reviews/I162-FLAT-STANDING.md#coplanar-walk-and-the-supported-path
[return]: https://github.com/TrainerX493/BDRPG/blob/62a767a3744f68e2f6144da8ee75cda318ec1677/docs/reviews/I162-FLAT-WALK-ROUND-TRIP.md
[contact-model]: https://github.com/TrainerX493/BDRPG/blob/96e7fd9ad9a4e5963832f7d5db5a6921ea823923/docs/reviews/evidence/2026-12-14-i95-contact-proof/README.md
[contact-tie]: https://github.com/TrainerX493/BDRPG/blob/96e7fd9ad9a4e5963832f7d5db5a6921ea823923/docs/reviews/evidence/2026-12-14-i95-contact-proof/README.md#L38
[raw]: https://github.com/TrainerX493/BDRPG/blob/e0369c1333afe18c72daf87aa605d925d9cfae7d/docs/reviews/I162-RAW-FLAT-COLLISION-INPUTS.md
[indexed]: https://github.com/TrainerX493/BDRPG/blob/1a19fbadcf17e660449b0293b8ae51971ce22de3/docs/reviews/I162-INDEXED-FLAT-CONTACT.md
[collision]: https://github.com/TrainerX493/BDRPG/blob/6edfb147125d45173645d480d9ecd4b6c6e137f7/src/navigation/collision.rs#L172-L268
[follow]: https://github.com/TrainerX493/BDRPG/blob/6edfb147125d45173645d480d9ecd4b6c6e137f7/src/navigation.rs#L787-L813
[door]: https://github.com/TrainerX493/BDRPG/blob/6edfb147125d45173645d480d9ecd4b6c6e137f7/tests/traversal.rs#L126-L147
[portal-reachability]: https://github.com/TrainerX493/BDRPG/blob/6edfb147125d45173645d480d9ecd4b6c6e137f7/tests/reachability.rs#L333-L374
[portal-elevation]: https://github.com/TrainerX493/BDRPG/blob/6edfb147125d45173645d480d9ecd4b6c6e137f7/tests/traversal.rs#L290-L335
