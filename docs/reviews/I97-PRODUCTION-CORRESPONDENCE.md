# #97: what ties the proofs to the game's code

[Issue #97](https://github.com/TrainerX493/BDRPG/issues/97) · 2026-12-25 · game code read and linked at [`9588278`](https://github.com/TrainerX493/BDRPG/commit/9588278402e7468304c0bb69958fd0fbc0964b46) · [reviews](#8-reviews)

- **No proof covers the game's Rust code.** Every signed law is about a Bend model. What ties the game to the models is tests.
- **Those tests now ask the models themselves.** For contact, links and headings, the normal suite compares the game with thousands of [answers from the signed models](../../verification/production-97/README.md). Of [114 deliberate breaks](evidence/2026-12-25-i97-correspondence/README.md) in the game, the suite misses three, and by reading the code those three change no answer. A rarer mistake can still slip through.
- **The game rounds differently from the signed contact law in two known cases.** Neither can happen on a map with the editor's own settings.
- **For the owner to decide:** what to do next. [The options](#6-options-for-the-owner) are at the end. The pick is the same check for histories of Wall Height, Undo and Redo, which four signed laws cover, with one small rounding fix beside it. Nothing here changes how the game works, installs anything or asks for a signature.

**Update, later on 2026-12-25:** with the owner's yes, [option 3](#6-options-for-the-owner) is done. The game now has the edges of Tile Spaces where the walls have them, and the [first of the two differences](#2-two-differences-from-the-contact-law) is gone ([evidence](evidence/2026-12-25-i97-tile-edges/README.md)). The faraway roof stays. The rest of this page is as it was before that, but for the last two [reviews](#8-reviews), the next two paragraphs, and what is marked with #161.

**Every hit, also later on 2026-12-25:** this page says that the scenes compare only the first contact, and that whether the index finds every hit is open. The suite now [compares every hit](../../verification/production-97/README.md#what-is-compared) of both searches on the 3,002 scenes ([evidence](evidence/2026-12-25-i162-every-hit/README.md)). For authored maps, ramps and the game in general it is still open.

**Histories, also on 2026-12-25 (#161):** [option 2](#6-options-for-the-owner) is done too. Three of the signed history models [answer 2,524 generated histories](../../verification/production-161/README.md), and the game agrees with all of them. It is a sample. [Every other kind of edit](I161-PRODUCTION-COVERAGE.md#generated-histories) is compared with a reference written in Rust, because no law covers it.

The issue asks for four things: the map (sections 1 and 3), a plan for an experiment (5), a recommendation from evidence (4 and 6) and a proposal for the owner (6).

## 1. The laws and today's code

What "tied" can mean, from strongest to weakest:

| Kind | Meaning |
| --- | --- |
| Universal proof | True for every input that the law names, in the Bend model. All the laws below are this. It says nothing about Rust by itself |
| Every input | The compiled Rust was asked everything that its caller can ask |
| Up to a bound | The compiled Rust was asked everything up to a stated size |
| Sample | Generated inputs, many but not all |
| Single cases | Inputs written by hand |
| Read | Someone compared the code with the law and ran nothing |

Verified equivalence, a proof about the Rust code itself, exists nowhere in this project. "New" marks what #97 added.

| Law, with its sign-off | Rust today | Tied by | Not tied |
| --- | --- | --- | --- |
| [Deletion A and B][s-delete] | [`Edit::Erase`][r-erase] | Sample: [1,000 graphs](../../tests/kernel.rs) against the law restated in Rust. The model itself answers only on request | More than 6 floors. The law says which floors and links remain, not in what order or how many copies of a repeated link. Only the Rust test checks the copies, and nothing checks the order |
| [Plan compilation][s-plan] | The links in [`compile`][r-links], [`within_step`][r-within], the refusals in [`apply`][r-apply] | New, sample: [the model's answers for 2,000 plans](../../tests/bend_models.rs) at the editor's own limit of 0.7 Elevation. Before: [cases and samples](../../tests/connection_cases.rs) with whole levels, against a Rust reference | More than 7 floors, floor IDs of 2^43 and above |
| [Heading request][s-plan] | [`continuation`][r-continuation], used only by [`painted_continuation`][r-painted] | New, every input: [all 1,048,576 questions](../../src/workshop_abi.rs) that the Browser Workshop can ask. **The editor and Preview don't use this code** | Turns and wider limits, beyond the [older cases](../../tests/connection_cases.rs) |
| [Diagnostic identity][s-diagnostic] | [`Diagnostics`][r-diagnostics] and the [map tabs][r-tabs] in the desktop editor | [Single cases](../../desktop/src/workspace/diagnostics/tests.rs) in the desktop tests. Read | Long histories. After a filter change the editor keeps a selected row that is still visible, where the model searches again |
| [First contact][s-contact] | The [search with doubles][r-segment] for ordinary floors, the [exact search][r-exact] for ramps and what is near them, and the [solids, order][r-blocks] and [routes][r-route] that go in | New, sample: [3,002 scenes](../../src/navigation/collision/bend_model.rs) through both searches, comparing all four parts of the answer on a route, and which solid it is for a standing body. The distance is [exact or within a small margin](../../verification/production-97/README.md#what-is-compared). [2,001 authored maps](../../tests/bend_models.rs) through the public API, which says only which solid is in the way | Ramps, which the model doesn't have. Maps that [need both searches][r-seam]. [Two differences](#2-two-differences-from-the-contact-law) |
| [Coplanar support and route, R7][s-r7] | [`walk_route`][r-route] | New, sample: the points of every route on those maps. [Single cases](../../tests/flat_walk_support.rs) | 162.S has no code of its own: a body is narrower than a Tile Space and walks from center to center |
| [Four-way links and steps, R3][s-r3] | The same links, and [`try_follow`][r-follow] in Preview | Up to a bound: [all 511 layouts of a 3 × 3 board](../../tests/flat_reachability.rs), 2,304 starts. New, sample: one Preview step for each link between neighbors on the maps | Layouts of more than 9 floors, but for single maps |
| [Portal then Walk, missing Portal, PW1][s-pw1] | [`try_follow`][r-follow], the [Portal verdict][r-portal] | Single cases: [the handoff](../../tests/portal_then_walk.rs), [IDs that share their low half](../../tests/portal_link_identity.rs). New, sample: Portal verdicts on the maps | Following a Portal on generated maps, and the handoff there |
| [Wall grazing, WG][s-wg] | As first contact, and Preview | [Both exact maps](../../tests/traversal.rs), now also with the contact model's answers | The model's revision and snapshot numbers |
| [Ramp side landing, RS-S1][s-rs] | [`Profiles::walk`][r-profile] | Single cases: [the landing](../../tests/graded_pitch_landing.rs), [the drop on the way](../../src/navigation/profile_sweep_trace.rs) | Which ends of a span are open: Rust has no such record |
| [Ordinary reciprocity, OR-RC1][s-or] | The [0.7 limit][r-limit] and the links | New, sample: the law's two floors and five walls at 14 rises from 1 to 655,350 ticks | Other rises |
| [First-contact choice, FC-MIN1 and FC-SET1][s-fc] | The choice in both searches, and both indexes | New, sample: the first contact in the 3,002 scenes. The model has no index and looks at every solid, so a solid that an index leaves out shows when that changes the first contact | **That FC-SET1 applies.** For that the index has to find the same hits as a look at every solid that is left [after repeated ones are dropped](evidence/2026-12-25-i97-correspondence/README.md#every-hit). The scenes compare only the first hit. Four [older tests](../../src/navigation/flat_support_trace.rs) check every hit of a walk, in the search with doubles, on a few small maps. One of them compares with a look at every solid, on three maps |
| [Highest support, HS1][s-hs] | [`Profiles`][r-profile], [`walk_route`][r-route] | Sample: [the model's answers for 1,000 walks, and the rule itself on 8,000 layouts](../../tests/ordinary_highest_support.rs) | Stacked floors, obstacles over a ramp |
| [Never replace unseen work, UW1][s-uw] | [`Session::save` and `save_as`][r-save], [the saving code][r-binding] | Sample: [13,942 histories](../../crates/editor-model/tests/unseen_work.rs) on real folders, with the model's answers | [Its own list](../../verification/unseen-work-163/README.md) |
| [Without the unsaved mark, everything is saved, SM1](../../verification/saved-mark-163/laws/SM1.md) (#163) | `unsaved`, `refresh` and `mark_saved` in [`Session`][r-height], [`save` and `save_as`][r-save], and reading and writing a project | Sample: [the model's answers for 80 generated histories](../../crates/editor-model/tests/saved_mark.rs) on real folders, with every kind of edit, maps that come and go, and saves that fail at each step. What a tool draws is told to the model | The dialogs, the bar, other programs. [Its own list](../../verification/saved-mark-163/laws/SM1.md#what-it-leaves-out) |
| Histories of a few edits: [#183][s-183], [#196][s-196], [R2][s-216], [Wall Height Apply, B3][s-195] | [`UndoLog`][r-undo], [`Project`][r-project-undo], [`Session`][r-height] | Single histories worked out by hand: [14 calls](../../crates/editor-model/tests/d2_public_history.rs), [13 calls](../../crates/editor-model/tests/d2_disjoint_equal.rs), [Saved and Wall Height](../../crates/editor-model/tests/wall_height_saved_baseline.rs), [20 orders of six actions](../../crates/editor-model/src/two_map_revision_order.rs). [24 histories of 22 calls](../../crates/editor-model/src/height_cursor_readback_probe/mixed_history.rs) against a reference written in Rust. New since #161, sample: [the models' answers for 2,524 generated histories](../../verification/production-161/README.md). R2's model uses B3's for each height | Histories with [any other edit](#what-the-history-laws-cover) can't be asked. For those there is [a reference written in Rust](I161-PRODUCTION-COVERAGE.md#generated-histories), which is no law |
| [Every map keeps its own work, MH1](../../verification/map-work-161/laws/MH1.md) (#161, signed 2026-12-29) | The same, and every edit of a map in [`Session`][r-height] | Sample: [the model's answers for 24 generated histories](../../crates/editor-model/tests/map_work/mod.rs) of mixed edits on three maps, [without some kinds](../../verification/map-work-161/README.md#the-model-and-the-real-code) such as Floor's "Finish only" (#389). What a tool draws comes from [a reference written in Rust](I161-PRODUCTION-COVERAGE.md#generated-histories) | Adding, renaming and deleting maps, IDs, the dialogs. [Its own list](../../verification/map-work-161/laws/MH1.md#what-it-leaves-out) |
| [A number is never given twice, ID1](../../verification/given-numbers-161/laws/ID1.md) (#161, signed 2026-12-30) | [`UndoLog`][r-undo], the checks for new numbers in `Dungeon::apply` and `Layout::apply_claimed`, and saving and opening a project | Sample: [the model's answers](../../crates/editor-model/tests/given_numbers/mod.rs) for 20 generated histories of the editor and 16 of requests to `Project::edit_map`, [without some kinds of edits](../../verification/given-numbers-161/README.md#the-model-and-the-real-code) such as Floor's "Finish only" (#389). What a tool draws comes from a reference written in Rust | That nothing gets lost, which the laws don't say. The numbers of maps, files made by hand, the end of the numbers. [Its own list](../../verification/given-numbers-161/laws/ID1.md#what-they-leave-out) |
| [Nothing gets lost, NL1](../../verification/nothing-lost-161/laws/NL1.md) (#161, proved, not signed yet) | Every edit of a map in [`Session`][r-height] and the kernel, [`UndoLog`][r-undo], and saving and opening a project | Sample: [the model's answers](../../crates/editor-model/tests/nothing_lost/mod.rs) for 16 generated histories on up to five maps, with "Finish only", freehand and line strokes and every brush size. What a stroke covers comes from the pointer and the brush, by a restatement in Rust, not from the game. [Some steps are left out](../../verification/nothing-lost-161/README.md#the-model-and-the-real-code) | Which cells and sides a tool covers, that a tool does everything it was asked for, when it has to refuse, and what a copy holds: the comparison has these, the laws don't. [Its own list](../../verification/nothing-lost-161/laws/NL1.md#what-they-leave-out) |
| [Wall Height Apply button, U2][s-203] | The [dialog][r-dialog] in the desktop editor | Single cases in the desktop tests, in the same file. New since #161, sample: [600 generated steps on two maps](../../desktop/src/dialogs/wall_height/routed.rs) through the editor's routing, against an expectation written in Rust, not the model. Read | Everything beyond them |

### What the history laws cover

| Law | Edits | Size |
| --- | --- | --- |
| #183 | Opening a map, Wall Height, Undo and Redo. A height can be new, equal or out of range | Any number of maps and calls, with Undo's limit of 50 steps |
| R2 | The same, but each map has a fixed list of allowed heights, and every height is from it. The list has the map's first height, and none out of range | The same |
| B3 | One confirmed Wall Height Apply. No Undo or Redo | One map, whatever its history |
| #196 | As #183, and the Start floor and its facing | Two fixed projects of two maps with two floors each. At most 24 calls and five heights, one of them out of range |

#183 and R2 also start with an empty history, and every edit is to the open map. Generated histories have to keep to the rules of the law that they are compared with. [Those of #161](../../verification/production-161/README.md) do, and the Bend program that asks the models checks it.

None of the laws covers painting, erasing, walls, doors, Portals, Custom Surfaces, Smooth uphill or any other edit. Every edit of a map goes through the same code for Undo and Redo, so a test with Wall Height runs that code too. But no history law says what another edit changes, that it takes one step to undo, or that the IDs it used stay reserved. That needs an expected answer written in Rust, as in the older tests and now in [generated mixes of every kind of edit](I161-PRODUCTION-COVERAGE.md#generated-histories), or a new law.

**Since 2026-12-28 (#161)** there is one more, which the owner signed on 2026-12-29. [MH1](../../verification/map-work-161/laws/MH1.md) covers every kind of edit, for any number of maps and steps, but takes what the edit draws as given. It says that the result goes to the open map only, as one step to undo, and that a refused or equal edit changes nothing. It says nothing about IDs.

**Since 2026-12-30 (#161)** there is a signed law about IDs too. [ID1](../../verification/given-numbers-161/laws/ID1.md) says of a model that an ID which something had on the map never goes to another thing, also after Undo, a removal, and saving and opening, that the next free ones work, and that a thing is there only with an ID that a change asked for, no more often than a change asked for it. It doesn't say that nothing gets lost. Four more laws are about that, proved but not signed yet. [NL1](../../verification/nothing-lost-161/laws/NL1.md) says what may happen to each thing on a map when a tool is used, and that Undo, Redo and opening bring back exactly what was there. It takes the cells and sides that a tool covers as given.

In a quick trial, #183's model answered 300 calls, past the limit of 50 steps, in under a second.

Six more checked Bend packages have no signature. [#162's coverage record](I162-PRODUCTION-COVERAGE.md) has them.

The [breaks](evidence/2026-12-25-i97-correspondence/README.md) touch every law above except the two whose code is only in the desktop editor, which this machine can't build. The desktop tests run on GitHub when the editor, the kernel or the toolchain changes, and weekly.

## 2. Two differences from the contact law

Both are in the search with doubles. The exact search has neither. Two ignored tests showed them. **The first, on a step beside a wall, is fixed**, and its test is a normal case now. [An ignored test](../../verification/production-97/README.md#known-difference) still shows the second.

| | On a step beside a wall | Under a faraway roof |
| --- | --- | --- |
| Cause | [`floor_extent`][r-extent] and [`axis_mm`][r-axis] work out the edge of a Tile Space as a number of subdivisions times the rounded size of one. Walls use whole Tile Spaces. With 30 subdivisions the same line is at 2000.0000000000002 mm and at 2000 mm | A Custom Surface can have a corner between two half millimeters. Very far out, a double can't hold it exactly |
| Effect | In a [run of 12,443 maps](evidence/2026-12-25-i97-correspondence/README.md), most of them with such numbers, 26 of 53,994 walks differed: 24 named another solid at the same place and 2 refused a clear step. None let a body through | The game misses an overlap of 46 nanometers, or finds one that isn't there. [`graded_seams.rs`](../../tests/graded_seams.rs) already relies on the second kind |
| Reach | Subdivisions that aren't a power of two. New maps have 4 and the editor has no control for it, so only a project file from elsewhere has this | Distance in millimeters times subdivisions of 2^50 or more. With 4 subdivisions no map is that large |
| Likely fix | Divide first, then multiply: whole Tile Spaces times their width, in both places. [Tried in a scratch copy](evidence/2026-12-25-i97-correspondence/README.md): its test passes, the whole suite passes, and none of those walks differs | Whole numbers instead of doubles, which is what the exact search has |

## 3. What each result rests on

| Result | Trusted, not proved |
| --- | --- |
| A signed law | Bend's front end, the kernel built with Lean ([trust](../FORMAL-VERIFICATION.md#trust)), and that the statement says what the owner means |
| A model's pinned answers | Bend's front end and its JavaScript evaluator, which the kernel doesn't check, and the reader and printer around the model. Native code from the same front end [gave the same bytes](evidence/2026-12-25-i97-correspondence/README.md#results) |
| "The game agrees" | The tests' own way from a map to a question: every solid, its order and the route. Then rustc and the test build. GitHub checks the hashes of the answers and never runs Bend |
| The search with doubles, between the samples | The rounding argument in [`contact`][r-contact] |
| Running a model in the game (not done) | Bend's front end, its JavaScript or C output, a JavaScript engine or a C compiler, and the code that turns a map into the model's input and its answer back |
| Kani on the Rust code (not done) | [Kani's translation, its model checker CBMC and the solver](https://model-checking.github.io/kani/soundness.html), the property as written and its assumptions. Kani brings its own Rust compiler, not the pinned 1.100.1 that builds the game |
| Verus, Creusot or Aeneas (not done) | Each tool's own translation of Rust, then its solvers, or Lean for Aeneas |

## 4. Three ways, tried on first contact

**The contract.** Given a body, an ordered list of solids and a question (stand here, or follow straight legs along one axis at a time), the answer is nothing, or exactly four things: the leg, how far along it, the solid's place in the order and what the solid belongs to. Touching isn't contact. Of two solids at the same distance, the earlier in the order wins. The Rust functions return only what the solid belongs to; the tests check the other three inside the kernel, the leg and the distance only on a route.

**The domain.** Every body, wall and floor size that [`Dimensions`][r-dimensions] allows, the whole 32-bit grid, the whole Elevation range and up to 65,534 subdivisions. Positions are whole numbers of half millimeters times the subdivisions. Ramps are outside.

[Measured](evidence/2026-12-25-i97-correspondence/README.md) on 2026-12-25 on a 4-core cloud machine, with the questions from before the reviews: 21,748 about scenes and, for the model, 16,034 about maps:

| | A. Compare with the model's pinned answers (done) | B. Run the model itself in the game | C. Prove the Rust code |
| --- | --- | --- | --- |
| Assurance | Sampled agreement of the real code | The law holds for the pure function. The code around it still needs tests | Verified equivalence for one function, or a bounded check if full size is too slow |
| Notices a change in the game | Yes, for nearly every break tried | Only a change in the code around it | Yes, for the function it covers |
| Time per question | The game's own: 0.5 to 0.6 µs with doubles, 0.7 to 0.9 µs exact | As JavaScript in Node, 1.6 to 1.9 µs for scenes and 4.7 to 5.6 µs for maps. As a native program, 7 to 9 µs with reading and printing. In Bend's evaluator, 50 to 60 µs | None in the game |
| Whole map of 128 × 128 | About 0.05 s to compile, 28 MB | Estimated at one to two minutes: the model checks each of 16,896 solids for each of 81,408 questions. In Node it ran out of stack at 5,000 solids | None in the game |
| Memory | No new cost in the game | 11 MB native, about 100 MB in Node, 130 MB in the evaluator | Not measured |
| Numbers | All that the game has | Whole numbers below 2^48. The game's exact positions reach 2^64 | 128-bit integers |
| Build | No new tool. Remaking the answers takes Bend 2.0.41 and about 10 seconds | Bend, and a JavaScript engine or clang 18. gcc 13 refuses the C code. The output is a whole program or a JavaScript module, with no function that Rust can call | Kani with its own Rust toolchain, outside the game's build |
| When it fails | A test prints the map and both answers | Two languages and runtimes to follow | A concrete input that breaks the property |
| Upkeep | Remake the answers when the questions change | Every Bend upgrade changes shipped code. Windows, macOS and the browser need their own checks | Follows changes to the function and to Kani |

**A is enough for now and stays.** It checks the code that ships, costs about two seconds per run and found the two differences. It proves nothing between its samples. The [reviews](#8-reviews) found six changes that alter an answer and got through. Two scenes and a map made by hand now catch all six.

**B isn't worth it.** It swaps a fast tested function for a slow one that covers fewer numbers, and the step from map to question, where a mistake is just as harmful, stays unproved.

**C is the only way to a proof about the Rust code.** It fits the exact search and not the search with doubles. Its contact function is 40 lines of whole-number arithmetic over three axes. The other needs a proof about rounding first.

A [rough trial](evidence/2026-12-25-i97-correspondence/README.md) shows how the two connect. In a scratch copy of `177dec5` every map used the exact search. Both known differences went away, and all 2,003 maps and the 53,994 walks of the wider run agreed with the model. A full 128 × 128 map took about 0.105 s to compile instead of 0.05 s, and 45 MB instead of 28 MB, while still building both indexes. Nine tests failed: seven read the inside of the search with doubles and two expect its rounding. That was a trial, not a change ready for review.

## 5. The experiment for a proof about Rust

Not run. It needs an install, so it needs the owner's yes. Someone who hasn't seen this work can follow it as written.

**Target.** [`Shape::contact`][r-shape-contact] for shapes without an incline, and the [comparison of fractions][r-fraction] that it calls. The code stays exactly as it is in the game.

**Tool.** Kani, because it reads the unchanged function and answers with a concrete input when the property is false. By its documentation it supports [all number types and closure expressions](https://model-checking.github.io/kani/rust-feature-support.html), needs [a fixed bound for every loop](https://model-checking.github.io/kani/tutorial-loop-unwinding.html) unless an experimental feature is used, and is slow with [multiplication and division of large numbers](https://model-checking.github.io/kani/debugging-slow-proofs.html). That last point is the real risk here. The alternatives cost more first: [Verus](https://verus-lang.github.io/verus/guide/features.html) doesn't take closures that change what they capture, and this function uses one. [Creusot](https://creusot-rs.github.io/creusot/guide/print.html) works from annotations in the source. [Aeneas](https://github.com/AeneasVerif/aeneas) translates a subset of Rust to Lean and needs an OCaml setup. None of the four was installed or tried here.

**Property, in words.** Take one solid already grown by the body, and one leg that changes at most one coordinate. Cut the leg into its whole units and look at the middle of each.

1. Nothing is missed: if the middle of any piece is strictly inside the grown solid, the function reports a contact no later than the start of that piece.
2. Nothing is made up: a reported contact is at the start of a piece, the middle of that piece is strictly inside, and the fraction has a denominator above 0.
3. Standing still: a contact at distance 0 when the point is strictly inside, and no contact otherwise.

The tool picks the piece, so this covers all of them without a loop. The function's fraction is 0 or has the leg's length below the line. Requiring that first lets the property compare whole numbers, without the slow multiplication and division. Beyond that it may only add, compare and put heights over one denominator, and it may not call anything from `exact.rs`. This is a description. An exact statement comes with the experiment and gets its own review.

The function's last argument says which part of the leg to look at. The property always gives it the whole leg, 0 to 1. Only [walks on or beside a ramp][r-part] ask about a part.

**Assumptions.** Each is written down beside the line of game code that guarantees it.

| Assumption | Guaranteed by |
| --- | --- |
| The solid's low side is strictly below its high side on every axis | [`Grid::expand`][r-expand] moves them apart by the body, and [`Dimensions::validate`][r-dimensions] keeps its width and height above 0. No solid is inside out before that: [walls][r-walls], [floors and Custom Surfaces][r-surface], [halves of a ramp's floors][r-half-floor] |
| The leg changes at most one coordinate | On ordinary routes [`Grid::walk`][r-grid-walk]. On or beside a ramp [`Profiles::walk`][r-profile-walk] and [`Profiles::standing`][r-profile-standing], but only for level and upright legs. Legs on a slope change two, so they are left out |
| The route's denominator is 1 or twice the width of a Tile Space. The solid's is 1 or 2 | [`Grid::walk`][r-grid-walk] and [`Profiles::den`][r-den]. [Walls, floors and Custom Surfaces][r-shapes] have 1, [halves of a ramp's floors][r-half-floor] 2 |
| Positions and legs stay within the full size below | The 32-bit grid, [the Elevation range][r-elevation], the limit of 100,000 mm in [`Dimensions::validate`][r-dimensions] and 16 bits for [subdivisions][r-subdivisions] |

**Sizes.** The denominators (route, solid) are 1, 1 and 1, 2 on ordinary routes, and twice the width with 1 and with 2 on or beside a ramp. Each step asks all four pairs. The width is fixed, because a free one multiplies two unknown numbers, which is the slow case. 2 mm is the smallest that leaves room for a body, 2,000 mm is the default and 100,000 mm is the largest.

| Step | Positions | Leg | Widths | Checks of the function |
| --- | --- | --- | --- | --- |
| Small | 8 bits | 7 bits | 2 mm | 4 |
| Middle | 32 bits | 16 bits | 2,000 mm | 4 |
| Full | ±2^64 across, ±2^54 up with both denominators | 2^33 across, 2^55 up | 2, 2,000 and 100,000 mm | 8 |

The first two pairs at full size cover every ordinary route on every map that the game accepts: 2^31 Tile Spaces of 100,000 mm in 65,534 parts are below 2^64. The other two cover only these three widths. At these sizes the products in the comparison of fractions fit 128 bits, so its loop never runs. That follows from the sizes. Kani's unwinding checks confirm only that no loop goes past its bound, which has to be 4 for the loop over the three axes. If every check passes at full size, the result holds for every input in the table.

**A dry run was done.** As a plain Rust test over a small lattice, the [property](evidence/2026-12-25-i97-correspondence/small-check.patch) accepts the function, reaches every case listed below, and rejects the changes that can show at that size.

**It must reject** each of these changes to the function, made alone. The exact edits are in [breaks.json](evidence/2026-12-25-i97-correspondence/breaks.json), by name. A change is rejected when at least one of the four pairs rejects it, and accepted when all four accept it. The last two run only at full size, with 1, 1. Today's suite notices every one, the last only since #97.

| Change | Name | What it stands for |
| --- | --- | --- |
| Touching counts as inside | `exact-touch-hits` | A body that just fits is refused: under a stair ([#83](https://github.com/TrainerX493/BDRPG/issues/83)) or beside a slab ([#99](https://github.com/TrainerX493/BDRPG/issues/99)) |
| Distance always 0, in two ways, or measured from the wrong end | `exact-distance-zero`, `exact-entry-never-moves`, `exact-entry-from-wrong-end` | A blocked walk names the wrong solid, as before [`47b61b7`](https://github.com/TrainerX493/BDRPG/commit/47b61b7ac1fb0ef09e8bfdc0253fb528fa030158) |
| The z axis is skipped | `exact-z-skipped` | Solids anywhere to the north or south block |
| Heights compared without their denominators | `exact-denominator-lost` | Needs a denominator other than 1 to show |
| Never a contact | `exact-never` | A function that does nothing |
| Positions rounded to a double first | `exact-rounded` | The cause of #83, #99 and both differences above. Only the full size shows it |
| Positions cut to 64 bits | `exact-64-bit` | Only the full size shows it |

**It must accept** the function as it is, and four changes that mean the same here: its axes in another order (`for i in [2, 1, 0]` in place of `for i in 0..3`), the way out ignored (`exact-way-out-ignored`), an empty overlap counted (`exact-graze-hits`), and the last argument ignored (`exact-part-ignored`). The second and third matter only on slopes, where a leg changes two coordinates. They are harmless here only because the low side is below the high side. The last one matters only for a part of a leg. Today's suite notices the last three.

It must also accept four fixed inputs: [W500](../../verification/wall-grazing-162/laws/SPEC.md) touches and is clear, W600 meets the wall after 250 mm, a start inside is a contact at 0, and a leg that ends at a face is clear.

**Against an empty success.**

- For a leg, in both directions of each axis, Kani has to find five inputs: no contact, a contact at the start, a contact after moving, a leg that ends where the body touches the near side, and one that starts where it touches the far side.
- For standing still, on each axis, it has to find four: outside, strictly inside, touching the low side and touching the high side.
- A case that it can't reach fails the experiment.
- The same check with a false claim at its end has to fail.
- The property, as a plain Rust test, has to agree with the signed model's answers on the 3,002 pinned scenes. That ties it to the law. A scene has several solids and legs, so ask about each solid and each leg alone. The model's answer has to be the contact on the earliest leg, then at the shortest distance, then of the first solid in the order.
- A fresh reviewer reads the property without its name before the first run, and tries to find a wrong function that it accepts.

**Steps.**

1. Copy `master` to a scratch folder. Record the commit, the Kani version, its Rust version and the hashes of what it downloads (`cargo install --locked kani-verifier`, then `cargo kani setup`).
2. Add the checks in a module that only Kani compiles, at the end of `exact.rs`. Change nothing above it.
3. Run the small size, then each change at that size, except the two that only the full size shows. Go on only when each is rejected or accepted as listed. An input that shows a change here is also an input at full size, so these runs aren't repeated.
4. Run the middle size, then the full size, then the last two changes at full size with 1, 1.
5. For every rejected change, replay Kani's input as a plain Rust test and see it fail.

**Limits.** Run one check at a time on 4 cores. A check counts when Kani finishes it within 30 minutes and 6 GB. If it doesn't, try once more with [another solver](https://model-checking.github.io/kani/debugging-slow-proofs.html). Kani rejects a function when the property is false or a number overflows. A failed unwinding check is no bug in the game: raise the bound and run the check again. Stop after 8 hours of machine time in all. Don't change the game's code to help the tool.

**Results.** The first row that fits is the result.

| Result | When |
| --- | --- |
| Finding | The unchanged function is rejected, and the input also fails as a plain Rust test. Stop and report it as a bug |
| Fail | A change goes the wrong way, a rejected input passes as a plain Rust test, a point under "Against an empty success" doesn't hold, an assumption has no line of code behind it, or the property needs code from the target |
| Pass | All eight checks at full size count and accept the function, and every other check in this plan counts too |
| Partly | Anything else. Record the sizes, pairs and widths that passed, if any, and don't adopt it |

**What a pass would show:** for one solid and one whole leg, the exact search's arithmetic is right for every input in the table, in the code as Kani compiles it. **What it wouldn't:** the choice between solids, the index, the growing of a solid by the body, the step from a map to solids, legs on a slope, parts of a leg, other widths near a ramp, or the compiler that builds the game. It also wouldn't cover maps without ramps, because those use the search with doubles.

## 6. Options for the owner

| | What it buys | What it costs | Needs your yes |
| --- | --- | --- | --- |
| **1. Keep this comparison** | Most changes to the contact, link or heading rules in the game fail a test. A rare case can still slip through, because it is a sample | 2 seconds per run | No, it comes with this PR |
| **2. The same for Wall Height histories** ([#161](https://github.com/TrainerX493/BDRPG/issues/161), done, 2026-12-25) | Opening maps, Wall Height, Undo and Redo, checked on thousands of generated histories [within the rules of these laws](#what-the-history-laws-cover): several maps, long runs, past the limit of 50 steps. The Start floor and its facing only on two small fixed projects. No other edit | One PR of tests like this one. No new law, nothing to install, no change to the game. It may find nothing: today's tests already notice all 17 breaks tried there that change an answer | Yes, as the next Bend job |
| **3. Fix the rounding at Tile Space edges** (done, 2026-12-25) | The known difference on a step goes away. In the trial, all 53,994 walks of the wider run then agreed with the signed law, where 26 had not. That is a sample, not every map with unusual subdivisions. The faraway roof stays | A few lines in two places, as its own PR | Yes, it changes answers on such maps |
| **4. One exact collision search for every map** | Both known differences go away, and the same 53,994 walks agreed in the trial. One search instead of two, and option 5 would then reach maps without ramps too | A larger change to the core of movement. A full 128 × 128 map took twice as long to compile in the rough trial, 0.105 s | Yes |
| **5. Try the proof about the Rust code** ([plan](#5-the-experiment-for-a-proof-about-rust)) | The first proof about the game's own code, for one function | Kani and its own Rust version on the cloud machine, nothing in the game. At most 8 hours of machine time, and it can fail | Yes, for the install |
| **6. Reach the two desktop-only laws** | The problem list and the Apply button checked on every run, with the models' answers | Moving their decisions out of the desktop app into the editor model | Yes |
| **7. Run Bend code in the game** | Little: see [B](#4-three-ways-tried-on-first-contact) | Slower, fewer numbers, a second language in every build | Not recommended |

**Option 2 is done** (2026-12-25, #161): [the models answer 2,524 histories](../../verification/production-161/README.md), and the game agrees with all of them. It found no bug.

**The pick was 2, with 3 as a small PR beside it.** It is a small step: four signed laws whose models no test has asked yet, at no cost to the game. Every edit of a map is undone by the same code, so long mixed runs with Wall Height also test three things that the others rely on: the order of the steps, the limit of 50, and that maps stay apart. They don't test that used IDs stay reserved after Undo, because Wall Height and the Start floor never make an ID. No history law covers that, but today's tests notice the one break tried there. The runs don't test what painting, walls and the rest do either. That would need a reference written in Rust, or a new law that you sign. If you want a proof about the code itself, do 4 first and then 5, because 5 alone covers only maps with ramps.

No option adds a required proof check or changes a signed law. A new exact law would come to you first. One idea, for later: a law about a model of the index, in two parts. The index finds the same hits as a look at every solid that is left after repeated ones are dropped, each with the same distance and the same place in that shorter list. And dropping repeated solids doesn't change the first contact. [FC-SET1 needs the first part](evidence/2026-12-25-i97-correspondence/README.md#every-hit), and today's tests check it only on a few small maps.

A [trial](evidence/2026-12-25-i97-correspondence/README.md#every-hit) of the first part compared every hit in the 3,002 scenes, in both searches, and found no difference. It can become a test in a small follow-up PR, which needs no law, no install and no change to how the game works.

## 7. What wasn't run

- Kani, Verus, Creusot and Aeneas: not installed. What this page says about them is from their documentation and general knowledge.
- The desktop editor's build and tests: its several hundred crates aren't on this machine. Diagnostic identity and U2 are read only, with no breaks tried.
- The Bend proofs: no proof, law or model changed, so none was replayed.
- The model on a whole map: the time is worked out from 0.07 to 0.08 µs per solid, measured with 1,000 solids.

## 8. Reviews

| Round | Reviewed | Verdict |
| --- | --- | --- |
| R1 | `3e294b28` | [CHANGES REQUIRED](https://github.com/TrainerX493/BDRPG/pull/359#issuecomment-8054897253): two Medium. Option 2 promised more than the history laws cover, and the plan for the experiment couldn't be followed as written. Five Low and two suggestions. All are taken, and R1b checked the fixes |
| R1b | `869bd638` | [PASS WITH FOLLOW-UPS](https://github.com/TrainerX493/BDRPG/pull/359#issuecomment-8056133505): both Medium are fixed, and the experiment's plan is sound. Six Low about wording and one suggestion for a test. All are taken |
| R2, by Codex | `177dec59` | [CHANGES REQUIRED](https://github.com/TrainerX493/BDRPG/pull/359#issuecomment-8056805543), documentation only: one Medium and five Low. The Medium (R2-1): this page said that the scenes check what FC-SET1 assumes, the same hits with and without the index, but they compare only the first contact. All points are taken, and R2b checked the fixes |
| R2b | `4d135991` | [PASS WITH FOLLOW-UPS](https://github.com/TrainerX493/BDRPG/pull/359#issuecomment-8057376416): all six points of R2 are fixed. Three Low about wording, all taken, and one suggestion for a test of every hit. Its trial [is kept](evidence/2026-12-25-i97-correspondence/README.md#every-hit) |
| PR 361, R1 | `2d8ae436` | [PASS WITH FOLLOW-UPS](https://github.com/TrainerX493/BDRPG/pull/361#issuecomment-8066436569), on the fix of the first difference: two Low. Two new tests noticed the old rounding on some sides only, and a sentence about the maps left out was incomplete. One suggestion: test edges past the 2^50 limit. All are taken |
| PR 361, R2, by Codex | `f6b8b7f6` | [PASS WITH FOLLOW-UPS](https://github.com/TrainerX493/BDRPG/pull/361#issuecomment-8067116427), from the source and the evidence: two Low. The evidence said that a probe writes down every position, but it keeps only a fingerprint of them. And a new test would have passed with none of its maps left. One suggestion: the commands that repeat all 38 recorded breaks. All are taken |

[s-delete]: https://github.com/TrainerX493/BDRPG/pull/33#issuecomment-7534993816
[s-plan]: https://github.com/TrainerX493/BDRPG/issues/55#issuecomment-7668696491
[s-diagnostic]: https://github.com/TrainerX493/BDRPG/issues/96#issuecomment-7711510531
[s-contact]: https://github.com/TrainerX493/BDRPG/issues/95#issuecomment-7711508809
[s-r7]: https://github.com/TrainerX493/BDRPG/pull/182#issuecomment-7821698636
[s-r3]: https://github.com/TrainerX493/BDRPG/pull/197#issuecomment-7829440314
[s-pw1]: https://github.com/TrainerX493/BDRPG/pull/246#issuecomment-7878836101
[s-wg]: https://github.com/TrainerX493/BDRPG/pull/266#issuecomment-7900015494
[s-rs]: https://github.com/TrainerX493/BDRPG/pull/275#issuecomment-7904895595
[s-or]: https://github.com/TrainerX493/BDRPG/pull/301#issuecomment-7942987251
[s-fc]: https://github.com/TrainerX493/BDRPG/pull/309#issuecomment-7961377239
[s-hs]: https://github.com/TrainerX493/BDRPG/pull/349#issuecomment-8015357889
[s-uw]: https://github.com/TrainerX493/BDRPG/pull/355#issuecomment-8048800245
[s-183]: https://github.com/TrainerX493/BDRPG/pull/183#issuecomment-7822465584
[s-196]: https://github.com/TrainerX493/BDRPG/pull/196#issuecomment-7829264208
[s-216]: https://github.com/TrainerX493/BDRPG/pull/216#issuecomment-7845988676
[s-195]: https://github.com/TrainerX493/BDRPG/pull/195#issuecomment-7827554028
[s-203]: https://github.com/TrainerX493/BDRPG/pull/203#issuecomment-7832620580
[r-erase]: https://github.com/TrainerX493/BDRPG/blob/9588278402e7468304c0bb69958fd0fbc0964b46/src/dungeon.rs#L409-L419
[r-links]: https://github.com/TrainerX493/BDRPG/blob/9588278402e7468304c0bb69958fd0fbc0964b46/src/navigation.rs#L203-L261
[r-within]: https://github.com/TrainerX493/BDRPG/blob/9588278402e7468304c0bb69958fd0fbc0964b46/src/dungeon.rs#L249-L259
[r-apply]: https://github.com/TrainerX493/BDRPG/blob/9588278402e7468304c0bb69958fd0fbc0964b46/src/dungeon.rs#L388-L531
[r-continuation]: https://github.com/TrainerX493/BDRPG/blob/9588278402e7468304c0bb69958fd0fbc0964b46/src/movement.rs#L6-L30
[r-painted]: https://github.com/TrainerX493/BDRPG/blob/9588278402e7468304c0bb69958fd0fbc0964b46/src/workshop_abi.rs#L58-L69
[r-diagnostics]: https://github.com/TrainerX493/BDRPG/blob/9588278402e7468304c0bb69958fd0fbc0964b46/desktop/src/workspace/diagnostics.rs#L66-L215
[r-tabs]: https://github.com/TrainerX493/BDRPG/blob/9588278402e7468304c0bb69958fd0fbc0964b46/desktop/src/workspace/tabs.rs#L38-L98
[r-segment]: https://github.com/TrainerX493/BDRPG/blob/9588278402e7468304c0bb69958fd0fbc0964b46/src/navigation/collision.rs#L170-L248
[r-contact]: https://github.com/TrainerX493/BDRPG/blob/9588278402e7468304c0bb69958fd0fbc0964b46/src/navigation/collision.rs#L257-L278
[r-exact]: https://github.com/TrainerX493/BDRPG/blob/9588278402e7468304c0bb69958fd0fbc0964b46/src/navigation/exact.rs#L368-L442
[r-shape-contact]: https://github.com/TrainerX493/BDRPG/blob/9588278402e7468304c0bb69958fd0fbc0964b46/src/navigation/exact.rs#L313-L352
[r-fraction]: https://github.com/TrainerX493/BDRPG/blob/9588278402e7468304c0bb69958fd0fbc0964b46/src/navigation/exact.rs#L277-L300
[r-blocks]: https://github.com/TrainerX493/BDRPG/blob/9588278402e7468304c0bb69958fd0fbc0964b46/src/navigation.rs#L166-L426
[r-route]: https://github.com/TrainerX493/BDRPG/blob/9588278402e7468304c0bb69958fd0fbc0964b46/src/navigation/grade.rs#L116-L140
[r-extent]: https://github.com/TrainerX493/BDRPG/blob/9588278402e7468304c0bb69958fd0fbc0964b46/src/navigation/grade.rs#L88-L93
[r-axis]: https://github.com/TrainerX493/BDRPG/blob/9588278402e7468304c0bb69958fd0fbc0964b46/src/navigation.rs#L266-L276
[r-seam]: https://github.com/TrainerX493/BDRPG/blob/9588278402e7468304c0bb69958fd0fbc0964b46/src/navigation/seam.rs#L15-L75
[r-follow]: https://github.com/TrainerX493/BDRPG/blob/9588278402e7468304c0bb69958fd0fbc0964b46/src/navigation.rs#L587-L608
[r-portal]: https://github.com/TrainerX493/BDRPG/blob/9588278402e7468304c0bb69958fd0fbc0964b46/src/navigation.rs#L398-L401
[r-limit]: https://github.com/TrainerX493/BDRPG/blob/9588278402e7468304c0bb69958fd0fbc0964b46/src/navigation.rs#L152-L162
[r-profile]: https://github.com/TrainerX493/BDRPG/blob/9588278402e7468304c0bb69958fd0fbc0964b46/src/navigation/profile.rs#L74-L283
[r-save]: https://github.com/TrainerX493/BDRPG/blob/9588278402e7468304c0bb69958fd0fbc0964b46/crates/editor-model/src/lib.rs#L808-L826
[r-binding]: https://github.com/TrainerX493/BDRPG/blob/9588278402e7468304c0bb69958fd0fbc0964b46/src/storage/binding.rs
[r-undo]: https://github.com/TrainerX493/BDRPG/blob/9588278402e7468304c0bb69958fd0fbc0964b46/src/dungeon.rs#L564-L628
[r-project-undo]: https://github.com/TrainerX493/BDRPG/blob/9588278402e7468304c0bb69958fd0fbc0964b46/src/project.rs#L363-L372
[r-height]: https://github.com/TrainerX493/BDRPG/blob/9588278402e7468304c0bb69958fd0fbc0964b46/crates/editor-model/src/lib.rs#L574-L586
[r-dialog]: https://github.com/TrainerX493/BDRPG/blob/9588278402e7468304c0bb69958fd0fbc0964b46/desktop/src/dialogs/wall_height.rs#L598-L612
[r-expand]: https://github.com/TrainerX493/BDRPG/blob/9588278402e7468304c0bb69958fd0fbc0964b46/src/navigation/exact.rs#L178-L197
[r-profile-walk]: https://github.com/TrainerX493/BDRPG/blob/9588278402e7468304c0bb69958fd0fbc0964b46/src/navigation/profile.rs#L169-L282
[r-profile-standing]: https://github.com/TrainerX493/BDRPG/blob/9588278402e7468304c0bb69958fd0fbc0964b46/src/navigation/profile.rs#L155-L167
[r-grid-walk]: https://github.com/TrainerX493/BDRPG/blob/9588278402e7468304c0bb69958fd0fbc0964b46/src/navigation/exact.rs#L96-L123
[r-den]: https://github.com/TrainerX493/BDRPG/blob/9588278402e7468304c0bb69958fd0fbc0964b46/src/navigation/profile.rs#L151-L153
[r-part]: https://github.com/TrainerX493/BDRPG/blob/9588278402e7468304c0bb69958fd0fbc0964b46/src/navigation/profile.rs#L372-L399
[r-shapes]: https://github.com/TrainerX493/BDRPG/blob/9588278402e7468304c0bb69958fd0fbc0964b46/src/navigation/exact.rs#L71-L86
[r-half-floor]: https://github.com/TrainerX493/BDRPG/blob/9588278402e7468304c0bb69958fd0fbc0964b46/src/navigation/exact.rs#L138-L176
[r-subdivisions]: https://github.com/TrainerX493/BDRPG/blob/9588278402e7468304c0bb69958fd0fbc0964b46/src/layout.rs#L359-L366
[r-surface]: https://github.com/TrainerX493/BDRPG/blob/9588278402e7468304c0bb69958fd0fbc0964b46/src/layout.rs#L66-L76
[r-walls]: https://github.com/TrainerX493/BDRPG/blob/9588278402e7468304c0bb69958fd0fbc0964b46/src/navigation.rs#L68-L106
[r-elevation]: https://github.com/TrainerX493/BDRPG/blob/9588278402e7468304c0bb69958fd0fbc0964b46/src/spatial.rs#L43-L44
[r-dimensions]: https://github.com/TrainerX493/BDRPG/blob/9588278402e7468304c0bb69958fd0fbc0964b46/src/metrics.rs#L45-L94
