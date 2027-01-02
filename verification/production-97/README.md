# The game against three signed models (#97)

The owner signed Bend laws about [plans and headings](../../docs/FORMAL-VERIFICATION.md#approved-connection-laws) and about [first contact](../../docs/FORMAL-VERIFICATION.md#first-contact). They are proofs about models, not about the Rust code. Here the signed models themselves answer thousands of questions, and the normal suite compares the game with those answers. No signed law, model or proof changed.

| File | Holds |
| --- | --- |
| [contact.bend](contact.bend) | Runs the first contact model. It imports the [byte-identical copy](../wall-grazing-162/model/approved_contact/contact.bend) of the [signed file](../../docs/reviews/evidence/2026-12-14-i95-contact/unsigned/contact.bend), because Bend can't import a path with a date in it |
| [scenes.txt](scenes.txt) | Its answers to 21,764 questions about 3,002 made-up scenes |
| [maps.txt](maps.txt) | Its answers about standing and walking on 2,003 authored maps. The last one is the [known difference](#known-difference) |
| [plans.txt](plans.txt) | The plan model's links for 2,000 plans, from [connection_parity.bend](../connection_parity.bend) |
| [headings.bend](headings.bend), [headings.txt](headings.txt) | The heading model's answer to every question that the Browser Workshop can ask |

The questions aren't kept, only a hash of each scene, map or plan in front of its answers. The tests make them again, check the hash, and then compare.

## What is compared

**One contact at a time.** [`both_searches_match_the_first_contact_model`](../../src/navigation/collision/bend_model.rs) gives the same scenes to the two collision searches in the kernel: the one with doubles, for ordinary floors, and the exact one, for ramps and what is near them. Scenes have up to 11 boxes on a small lattice, so faces often meet exactly. Some are repeated, some share a source, and some are too wide for the index. Three scenes in four are at an end of the largest map or of the Elevation range, and some are where positions in the exact search outgrow 64 bits. Two scenes are made by hand, for what the others have too rarely: later solids that are larger than the first on one side only, and contacts in the first or last billionth of a very long leg. The test compares the first contact only: its source, its original rank and, on a route, the leg and the distance along it. For a standing body the model always answers 0 for those two, and the test doesn't read them. It doesn't list the other solids that the body would meet, so here a solid that an index leaves out shows only when that changes the first contact. The next test lists them all. 201 of the 8,128 contacts are ties that the body meets after moving, and 1,679 ties at the start.

The leg is checked by asking for the route before it, where nothing may be in the way. The distance is checked like this:

- **The search with doubles.** Along x and z it is exactly the model's distance divided by the length of the leg, as a double. On a vertical leg it is within a trillionth (1e-12) of the leg.
- **The exact search.** Nothing is in the way up to the model's distance, and the right solid is in the way no later than a thousandth of a unit after it. A unit is half a millimeter along x and z and a tenth of a millimeter upward.

**Every hit.** [`both_searches_find_every_hit`](../../src/navigation/collision/bend_model.rs) takes the same scenes one leg at a time, standing bodies included, and compares every solid that each search meets on that leg. A hit is a distance along the leg, a slot (the solid's place among those that are left after repeated ones are dropped) and a source. Here each solid has a source of its own, made from its place in the scene.

- **The expected hits are worked out in the test,** from the scene, in whole numbers and without the game's code. They aren't from the model, which gives only the first contact. The first of them has to be the model's answer.
- **The solids that are left** in each search have to be the scene's own, in the same order, without the later copies of a box. So each dropped solid has the same hits as an earlier one that is kept.
- **Distances** are compared as above in the search with doubles. In the exact search they have to be equal.

There are 25,217 hits on 48,091 legs. 14,492 legs have a hit, and 5,690 of them more than one. On 36,507 legs both searches look in their index, on the others at every solid. For the exact search that number comes from a copy of its condition. On 4,172 of those legs the order in which it meets its hits also shows it, and the test asks for more than 1,000 of these. 1,745 solids are repeats. Of the legs with a hit, 6,364 come after a blocked one, where the game itself would have stopped.

The signed law [FC-SET1](../first-contact-visit-order-162/laws/FC-SET1.md) says that two lists with the same hits lead to the same choice. This test shows that the index has the same hits on these scenes, with the distances of the search with doubles compared up to the rounding above. It doesn't show it for the game in general: it is a sample of whole legs along one axis, without authored maps or ramps, and heights in a scene differ by whole millimeters. [The evidence](../../docs/reviews/evidence/2026-12-25-i162-every-hit/README.md) has the breaks that it notices.

**Whole maps.** [`authored_maps_match_the_first_contact_model`](../../tests/bend_models.rs) works out every solid, its order and every route from the authored records, and compares what the compiled map says: which floors can't be stood on and why, which neighbors are linked, each walk's verdict and route, each Portal's verdict, and one Preview step for each link between neighbors. Of a contact it compares only which solid is in the way, because the public API doesn't say on which leg or how far along. No Portal is followed here: [other](../../tests/portal_then_walk.rs) [tests](../../tests/portal_link_identity.rs) do that for single maps. The maps have walls, doors, openings, exterior walls, steps, stacked floors, bodies that just fit, and other surfaces with corners off the grid. On one, surfaces half a millimeter deep touch a body on all four sides. 443 of the maps are [from 2026-12-14](../../docs/reviews/evidence/2026-12-14-i95-contact/kernel/). In 56 of those a body meets a wall and a roof at the same place. Then, the game named the roof in 8 of the 56. Today it names the wall in all of them. #273 fixed that. The test works out for itself that a door's opening [counts from the highest floor joined through it](../../docs/DESIGN-DECISIONS.md). That rule, from 2026-12-28, changed the question for 330 of the 2,003 maps, and the model answered those again.

Since [#167](https://github.com/TrainerX493/BDRPG/issues/167) every wall is a saved record, and `compile` adds none. So the maps that have Auto Wall on have the walls that it paints: one on every side with no floor within reach and nothing on it yet. The test works them out for itself, and checks that the compiled map has the sides that were painted and no others. It also compiles each map and each valid plan again with the setting changed, and nothing else may change. In a tie, all walls and doors now come in the order of where they are, before the floors. That changed the question for 506 maps on 2026-12-31. The model answered them again: 286 answers read differently, only in the solid that they name, and no leg and no distance changed.

[#449](https://github.com/TrainerX493/BDRPG/issues/449) shortens compiled Walls and Doorframes to the lowest qualifying ordinary floor in either incident column, without changing authored records, links or the model itself. The independent map reference works out the cap from its own line/column geometry. On 2027-01-01 we first replayed the entire unchanged master (all 7,021 answers byte-identical), then kept the same 2,003 maps and all 16,038 ordered questions about standing and walking. 1,034 map question rows have changed solid geometry, and 855 map answer payload rows changed (2,831 individual answers). There were 258 lost contacts and no gained contacts in this sample; the known-difference row, all unchanged geometry questions and answers, and the scene, plan and heading files are byte-identical. No signed model or proof changed.

**The same maps with finer subdivisions.** A map's subdivisions say how finely surfaces can be placed inside a Tile Space. [`finer_subdivisions_change_no_answer`](../../tests/bend_models.rs) compiles these maps again with 15 and 19 times as many, 2,531 maps in all, without those that are too far out for it or would need more subdivisions than a map can have. Nothing moves, only the unit of the question changes. So the model's answers stay the same, but for the distances, which this test doesn't read. The generated maps themselves leave out some numbers of subdivisions, such as 30 with 2,000 mm. The game [used to round](#known-difference) with those. The maps still leave them out, so that no pinned answer changes.

**Links.** [`compiled_links_match_the_plan_model`](../../tests/bend_models.rs) compares the editor's own `Dungeon::compile()` with the model at a reach of 70: the default limit of 0.7 Elevation, with heights in ticks. The older comparison has whole levels and sets the limit itself. The list has to match in order, with each door's ID and each repeated Portal. The size of a level, the stored step size, Auto Wall with its exterior walls, and Smooth uphill vary, and must not matter. Some plans are at the ends of the grid and of the Elevation range, and 157 are invalid. The first 70 are the two floors and five walls of the signed [reciprocity law](../ordinary-reciprocity-162/laws/SPEC.md), at 14 rises.

**Headings.** [`every_painted_continuation_matches_the_heading_model`](../../src/workshop_abi.rs) asks all 1,048,576 questions: 16 headings and 65,536 sets of exits. This check is complete, not a sample. The Node tests already compare the half without an exit straight ahead with the Workshop's old rule, in the browser build. The model says that only the five exits up to two places away matter, and `headings.bend` checked that on every set too. Only the Browser Workshop uses this rule. The editor and its Preview don't.

This is agreement on those inputs, not a proof about the Rust code. Only the heading check covers all of its inputs. The answers come from Bend's JavaScript evaluator, which no proof covers. They rest on it, on the readers in the Bend programs, and on the way that the tests turn a map into a question.

It leaves out ramps and what is on them, which the model doesn't have. [HS1](../highest-support-162/README.md) and its test cover heights there.

## Known difference

The game differs from the first contact model in one known case. It comes from positions that a double can't hold, in the search for ordinary floors. The exact search doesn't have it. The normal suite stays out of it, and an ignored test shows it. It fails today:

```sh
cargo test --locked --test bend_models known_difference -- --ignored
```

**Under a faraway roof.** A roof reaches 46 nanometers into a standing body, 402,653 km from the middle of the map, and the game says that nothing is there. The same rounding can also find an overlap that isn't there, as [`graded_seams.rs`](../../tests/graded_seams.rs) shows. Neither can happen while the distance in millimeters times the subdivisions is below 2^50. The maps compared here stay below that.

[Where the laws and the code meet](../../docs/reviews/I97-PRODUCTION-CORRESPONDENCE.md#2-two-differences-from-the-contact-law) has the cause.

**A second one is fixed.** With some subdivisions that aren't a power of two, the game put the edge of a Tile Space at 2000.0000000000002 mm, where a wall starts at 2000 mm. A step along the end of a low, thick wall could then be refused, although the body only touches the wall. Now both are at 2000 mm, and that step is a normal case of the suite, with the answer that the model had already given. Before the fix, 26 of 53,994 walks in a [wider run](../../docs/reviews/evidence/2026-12-25-i97-tile-edges/README.md) differed from the model. Now none does.

## Checks

### Breaks in the game

Each of these changes to the Rust code, made alone, fails the new check named. "Only" means that no other Rust test in the suite noticed. [All 114 changes](../../docs/reviews/evidence/2026-12-25-i97-correspondence/README.md) are kept with the tests that each one fails, and so is the script for the wrong models below. The table is from before the test of every hit, which is in the same file as the scenes. That test now fails too for some of the changes marked "only", and [notices nine others](../../docs/reviews/evidence/2026-12-25-i162-every-hit/README.md#breaks) that no other test does.

| Change | Fails |
| --- | --- |
| Of two equal contacts, the later solid wins, in the search with doubles | scenes, maps |
| The same in the exact search | scenes |
| Touching counts as a contact, at rest or while moving | scenes, maps |
| Touching counts, in the exact search | scenes |
| The farthest contact wins, or the last leg is checked first | scenes, maps |
| The exact search checks the last leg first, or skips wide solids | scenes, only |
| The exact search cuts its positions to 64 bits | scenes, only |
| The search with doubles skips wide solids, or the first solid in a full scan | scenes |
| The index misses solids near the edge of a bucket | scenes, maps, only |
| Of two identical solids, the later one is kept | scenes |
| Solids that differ only in their top count as identical | scenes, only |
| A contact in the last millionth of a leg is ignored, or one in the first millionth counts as one at the start | scenes, only |
| The body has no width, or no height | scenes, maps |
| Entry distances rounded to fewer digits | scenes, and maps for the coarser rounding |
| Floors before walls, or other surfaces before floors | maps |
| No lintel over a door, one that starts at the floor, a wall off its line or too low, or some walls missing | maps |
| A wall that nobody painted, on an outer side of a map with Auto Wall on, as before #167 | maps |
| Corners on half millimeters rounded, as before #273 | maps |
| The edges of Tile Spaces rounded, [as before the fix](../../docs/reviews/evidence/2026-12-25-i97-tile-edges/README.md): of floors and surfaces, or where a step rises | maps |
| A Custom Surface less than 1 mm deep becomes 1 mm deep | maps, only |
| A step rises too early or too late, or goes down the wrong way | maps |
| A level walk runs backwards, or past the center | maps |
| A Portal ignores what stands on its first floor | maps, only |
| A blocked walk still moves the player | maps |
| A limit of 69 or 71 ticks, one that leaves 70 out, or one from the stored step size | maps, plans |
| Only the nearest floor of a stack is linked, or links go up only | maps, plans |
| Only the lower side's wall counts | maps, plans |
| The upper side's door wins | plans |
| The Workshop allows turns of 3 ticks, or counts its headings backwards | headings, and the Node tests |
| The nearest heading rule leaves out its limit, takes the last of two exits, or doesn't wrap past north | headings |

No test notices three of the changes. By reading the code, they change no answer. The exact index can round its buckets down instead of up. The Workshop can allow 5 ticks, because its headings are always an even number of ticks apart. A Wall Height edit to the same height can leave out its first check, because the commit finds that nothing changed.

### Wrong models

Each of these changes to a signed model, made alone in a copy, changes that many lines of the model's answers. The numbers don't say how often the game was seen to disagree. For each of the 17, the changed answers took the place of the pinned ones once, and every test that reads them failed at the first line that it noticed.

On a route, the scenes test notices a change to any part of a contact. For a standing body it notices only another source or rank, or no contact. The maps test notices only another solid, or none. With the distance always 0, 561 of the 1,256 changed maps name another solid, and that test can't see the change in the others. The numbers of maps were counted again on 2026-12-28, when 330 maps got new answers, and on 2026-12-31, when 506 got new questions. These historical wrong-model counts refer to the 2026-12-31 corpus before #449; that full wrong-model sweep was not repeated for the cap change.

| Change | Lines that change |
| --- | --- |
| Of two equal contacts, the later solid wins | 1,327 of 3,002 scenes, 775 of 2,003 maps |
| Touching a solid's low side counts | 1,961 scenes, 826 maps |
| Touching its high side counts | 2,190 scenes, 1,780 maps |
| The distance is always 0 | 1,498 scenes, 1,256 maps |
| The body has no width | 1,872 scenes, 1,520 maps |
| The body has no height | 1,734 scenes, 1,366 maps |
| Contacts on different legs are compared by distance only | 909 scenes, 805 maps |
| Only the first solid counts | 1,959 scenes, 1,598 maps |
| The reach leaves out its limit | 309 of 2,000 plans |
| Only the lower side's wall counts | 160 plans |
| The upper side's door wins | 59 plans |
| Portals left out | 886 plans |
| Two walls or doors on one edge are allowed | 71 plans |
| The turn limit is left out, the first of two near exits wins, or a wanted exit isn't preferred | all 16 headings |
| Turns don't wrap past north | 4 headings |

The same programs built as native code with `bend -o` and clang 18 gave the same four files, byte for byte. That was at `177dec5`. `maps.txt` has new answers since then, for 330 maps on 2026-12-28, 506 on 2026-12-31, and 1,034 changed questions on 2027-01-01, from `bend` itself and not from native code. The other files are as they were.

### Pinned files

`tools/verify.sh`, and so every GitHub run, checks through `SOURCES.sha256` every file here but this page, that none is missing or added, and that the contact model is the signed one. The plan and heading models have their own check. None of this runs Bend.

## Making the answers again

Needed when a test makes other questions: it then says that the answers are out of date. With the pinned [Bend 2.0.41](../toolchains/bend-2.0.41/README.md), from the repository root (`split` because Bend runs out of stack on one large file):

```sh
cargo test --locked -p bdrpg write_ -- --ignored
answers=verification/production-97
for name in scenes maps plans; do
    program=$answers/contact.bend
    [ $name = plans ] && program=verification/connection_parity.bend
    rm -rf target/tmp/$name && mkdir target/tmp/$name
    split -C 10000 -a 3 target/tmp/$name.txt target/tmp/$name/
    bend $program target/tmp/$name/* > target/tmp/answers.txt && mv target/tmp/answers.txt $answers/$name.txt
done
bend $answers/headings.bend > target/tmp/answers.txt && mv target/tmp/answers.txt $answers/headings.txt
(cd $answers && sha256sum *.bend *.txt > SOURCES.sha256)
```

Then put the hash of `SOURCES.sha256` in `tools/verify.sh`. This takes about 10 seconds. A number in a question has to stay below 2^48, where Bend's reader stops.
