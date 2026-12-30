# Height, open ways and step size on a painted map (#162)

**Signed by the owner on 2026-12-27** ([comment](https://github.com/TrainerX493/BDRPG/pull/356#issuecomment-8134960319)). A Bend proof about a model of BDRPG's painted maps, with their walls and their Step and Ramp finishes. The player always stands on the highest floor under them. The way between two joined tiles is always open, whatever is painted. And one lift is never higher than a fixed limit, 2,187.5 mm at the default sizes. It proves nothing about the Rust code, which is [compared with the model](#the-model-and-the-game) on generated maps instead. [PM1](laws/PM1.md) has the exact statements, what they mean and what they leave out. Read that page first.

It carries [HS1](../highest-support-162/README.md) over from one row of given floor pieces to a whole map, where the tiles, walls, finishes and Smooth uphill choices decide what the floor is. It uses HS1's model and proof as they are, and changes no signed law.

| File | Holds |
| --- | --- |
| [map.bend](map.bend) | What a painted map is: tiles, walls, finishes, neighbors |
| [statements.bend](statements.bend) | What the laws mean, and the three laws |
| [subject.bend](subject.bend) | The model: links, ramps, the shape of each tile, heights, lifts and the moving body, step by step like the Rust code |
| [proof.bend](proof.bend) and `parts/` | The proofs of the three laws |
| [keep.bend](keep.bend) | What follows from the law of open ways: a way that is open with no finish and no Smooth uphill anywhere stays open with any of them, there and back. It is checked with the examples, which use it |
| [examples.bend](examples.bend) | Hand-worked cases: where ramps go, turning and crossing ramps, heights, lifts and open ways. Also wrong answers that the meaning refuses, and why the body has to be narrower than a tile |
| [answers.bend](answers.bend), [maps.txt](maps.txt) | A program that runs the model on 303 generated maps, and its answers. It works out a map's ramps once, so it calls `player.on`, `lift.on` and `open.on`, which `player`, `lift` and `open` in the laws only pass on to |

## How the proof goes

- **Ramps.** The model makes lists of ramps, strikes some out and puts others in. `ramps`, `listed`, `sides`, `meets`, `kept` and `paint` in `parts/` show that what is left on a side is what `ramp` in the meaning says there.
- **The floor.** `corner` shows that following ramps around a corner gives the lowest and highest center of the meaning. `spot`, `strip`, `fan`, `turn`, `plain`, `top`, `lift` and `face` show that under the body a tile's straight pieces reach exactly as high as its eight triangles do, for a tile that is flat, straight or turning. The highest piece at a place is HS1's signed theorem.
- **Height.** `way`, `walk` and `under` show that no tile but the two of a way is ever under the body. So the highest piece of those two is the highest floor of the map there.
- **Lifts.** `jump`, `touch`, `ledge` and `rise` show that the model's height changes at once exactly where only an edge of the body is on a tile, from the height without it to the height with it. `near`, `group`, `cap` and `edge` add up how far ramps can climb around one corner, and `low` gets the limit from that.
- **Open ways.** `inside`, `surface`, `room`, `sweep` and `open` show that between two joined tiles the model's look for floor inside the moving body finds nothing at any place it tries. So a way is open exactly when its two tiles are joined.

Many steps need one inequality from others, about sums and products of heights and lengths. `linear.bend` proves a small checker for those. Each use names the numbers to multiply by. A script outside this folder found those numbers. Bend checks every use, so nothing rests on the script.

## Checks

With the pinned [Bend 2.0.41 and Lean 4.34.0](../toolchains/bend-2.0.41/README.md), on Linux x86_64.

| Entry | `--verdict` | Emitted book | Kernel run on the book |
| --- | --- | --- | --- |
| `proof.bend` | ALL PROOFS CHECK | `80da6e9b877068b8a8d71f75f47c28277c44042598f7354877de746e4a917ad4` | ALL PROOFS CHECK |
| `examples.bend` | ALL PROOFS CHECK | `b6129fe8f25a5e85350a15c6412404d92b5689548192503c4332d18d39fe8f83` | ALL PROOFS CHECK |

There is no `@unsafe` definition, foreign code or `?` placeholder. In three copies of the emitted book, one law's proof was damaged: half a tile and the body swapped in the first, the body given as its own height in the second, half a tile given as the place in the third. The kernel refuses each at that law.

The meaning was also worked out directly, by trying every whole place, and compared with the model: 947,371 questions on 2,000 random 3 by 3 maps, with no difference. They ask for the height and the lift at each place, and whether each way is open. That program isn't kept here, because the proof covers what it did. The counts "of 94,283" below come from it too, so they can't be repeated from this folder. The other columns can, except "seems so".

`tools/verify.sh`, and so every GitHub run, checks the exact hashes of the first four files that the signature covers, and through `SOURCES.sha256` every other file here but this page. No file can be added or left out. It also compares the hashes on PM1's page with those files and the toolchain lock, and refuses a `maps.txt` that changed, or that names other model files as its source. It doesn't make the answers again. The rest of HS1, which the proof uses, has its own check. It doesn't replay Bend.

## Wrong versions

Each change below was made alone, in a copy. The proof stayed as it is. "Refused at" names the definition where the proof stops, and the file in `parts/` it is in, or `proof.bend` when none is given. The examples were checked without the ones that use the three laws, because those can't pass without a proof. So a change to a law itself shows nothing there.

### Wrong models

All but one make a law false, and not only unproved. They give a wrong answer to some of 94,283 questions on 200 random small maps, where the right model gives none, or to one worked out by hand. Nearly all change the recorded answers for some of the 303 maps too.

| Change to `subject.bend` | Refused at | Maps changed, of 303 | Wrong answers, of 94,283 | Examples |
| --- | --- | --- | --- | --- |
| Ways go through walls | `link` (ramps) | 144 | 2,894 | refused at `painted_in_vain` |
| A step of exactly 0.7 isn't joined | `link` (ramps) | 126 | 3,271 | refused at `painted_in_vain` |
| A level neighbor counts as a way up | `rising` (ramps) | 212 | 884 | refused at `one_way_up` |
| With several ways up, the first one wins | `ways_view` (ramps) | 219 | 785 | refused at `one_way_up` |
| No steepness limit where nothing is painted | `one_ramp` (ramps) | 14 | 89 | refused at `too_steep` |
| A ramp without Smooth uphill | `infer_sound` (listed) | 182 | 957 | refused at `painted_decides` |
| Crossing ramps: only the low end is checked | `kept_sound` (kept) | 160 | 324 | refused at `corners` |
| Crossing ramps: only the high end is checked | `kept_sound` (kept) | 49 | 143 | refused at `corner_below` |
| Crossing ramps from Smooth uphill stay | `kept_sound` (kept) | 172 | 474 | refused at `corners` |
| Painted ramps that cross are left out too | `ramps_is` (paint) | 216 | 3,175 | refused at `painted_still_counts` |
| A neighbor behind a painted finish isn't a way up | `rising` (ramps) | 175 | 433 | refused at `painted_still_counts` |
| A painted Step changes nothing | `finishes` (paint) | 109 | 295 | refused at `painted_decides` |
| A painted Ramp only takes the old ramp away | `finishes` (paint) | 244 | 4,936 | refused at `painted_decides` |
| No steepness limit for a painted Ramp up to the east or south | `painted_is` (paint) | 21 | 305 | refused at `painted_in_vain` |
| A painted Ramp only goes up to the east or south | `painted_is` (paint) | 225 | 2,620 | refused at `painted_corners` |
| The last of two finishes on one line counts, not the first | `finishes` (paint) | 0 | by hand: two finishes on one line | refused at `painted_decides` |
| A corner follows ramps one way around only | `corner` (corner) | 211 | 1,790 | refused at `beside_lift` |
| A corner follows two ramps at most | `around` (corner) | 40 | 75 | refused at `turn_centers` |
| A corner counts the tile across it without a ramp to it | `around` (corner) | 242 | 1,649 | refused at `turn_centers` |
| A corner is halfway between its own tile and the lowest | `with_p` (corner) | 232 | 1,434 | refused at `turn_centers` |
| A tile where ramps turn is treated as straight, if nothing rises beside the way | `even` (plain) | 93 | 356 | refused at `corner_ways` |
| The lines from the center to the corners are left out | `on_list` (turn) | 13 | 6 | pass |
| The lines under the sides of the body are left out, near the center | `on_list` (turn) | 83 | 158 | pass |
| The same, farther from the center | `on_list` (turn) | 140 | 260 | refused at `corner_ways` |
| Only the left side of a turning tile is looked at | `on_list` (turn) | 118 | 576 | refused at `corner_ways` |
| Standing on a turning tile, corners are left out | `tallest_is` (top) | 162 | 38 | refused at `turn_centers` |
| No lift from a ramp, standing or across the way | `lifted_is` (lift) | 302 | 1,651 | refused at `run_centers` |
| A way west or north isn't turned around | `way_is` (rise) | 287 | 4,686 | refused at `run_ways` |
| The body reaches ahead only | `walk_is` (walk) | 290 | 3,154 | refused at `down_ways` |
| An empty spot has a height | `right` | 282 | by hand: a spot without a tile | refused at `nowhere` |
| No answer past the edge between the tiles | `right` | 303 | 6,478 | refused at `run_ways` |
| Leaving a tile is no lift | `heights_are` (rise) | 217 | 612 | refused at `ledge_down` |
| A lift is where the body's center meets the edge | `heights_are` (rise) | 214 | 1,608 | refused at `ledge_lifts` |
| A lift is always the difference of the two tiles | `lift_is` (rise) | 260 | 1,194 | refused at `ramp_lifts` |
| There are no lifts | `rose_lift` (jump) | 268 | 1,200 | refused at `ledge_lifts` |
| The body is moved along a little too low | `fits.on` (sweep) | 96 | 1,246 | refused at `open_ways` |
| The floor that the body stands on is in its way | `place_free` (sweep) | 96 | 1,408 | refused at `open_ways` |
| The body is moved along at the painted heights | `joined_open` (open) | 96 | 822 | refused at `open_ways` |
| No way is ever open | `open_joined` (open) | 96 | 2,730 | refused at `open_ways` |
| A step of more than 250 mm beside a ramp is closed | `open_joined` (open) | 79 | 464 | refused at `open_ways` |
| Every step without a ramp is closed | `open_joined` (open) | 81 | 1,078 | refused at `open_ways` |
| The body is never held against the floor | `looked` (sweep) | 0 | none: the laws are **still true** | refused at `model_looks` |
| The player can never be anywhere | `right` | 303 | 17,301 | refused at `run_centers` |

The examples let two of the wrong ones pass, about lines under the body that no place in them depends on. The proof and the 303 maps don't.

**One wrong model leaves the laws true:** the one that never holds the body against the floor. On these maps nothing is ever in the way between two joined tiles, so a model that doesn't look gives the same answers. Only `model_looks` in the examples, this proof and a reader of `subject.bend` tell the two apart. No law here says anything about the game's own check for contact.

**Law 2 itself refuses the two that close steps,** and not only this proof. For the tiles at 0, 0.1 and 0.5 in the examples, its words say that the step of 0.4 after the ramp is open, both ways. Bend checked in a copy of each that they contradict that model.

### Weakened meaning

A law can also be hollowed out by a wrong definition. A number counts the answers that no longer fit the model, of the same 94,283. "False" without a number has a counterexample worked out by hand.

| Change to `statements.bend` | Refused at | The laws are then | Examples |
| --- | --- | --- | --- |
| `joined` ignores walls | `link` (ramps) | false, 2,894 differ | refused at `painted_in_vain` |
| `joined` for any rise | `link` (ramps) | false, 6,749 differ | refused at `painted_in_vain` |
| `uphill` counts level neighbors | `rising` (ramps) | false, 884 differ | refused at `one_way_up` |
| `asks` with several ways up | `parts` (ramps) | false, 597 differ | refused at `corners` |
| `asks` for steeper ramps | `parts` (ramps) | false, 89 differ | refused at `too_steep` |
| `asks` without Smooth uphill | `parts` (ramps) | false, 957 differ | refused at `painted_decides` |
| `wanted` only from the lower tile | `rule_joined` (meets) | false, 990 differ | refused at `corners` |
| `smoothed` looks for crossings at one end only | `rule_joined` (meets) | false, 301 differ | refused at `corners` |
| `smoothed` keeps crossing ramps | `rule_joined` (meets) | false, 474 differ | refused at `corners` |
| `slopes` between level tiles | `slopes` (paint) | false, 358 differ | refused at `painted_in_vain` |
| `slopes` for steeper ramps | `slopes` (paint) | false, 688 differ | refused at `painted_in_vain` |
| `chosen`: a painted Step changes nothing | `step` (paint) | false, 295 differ | refused at `painted_decides` |
| `chosen`: a painted Ramp changes nothing | `step` (paint) | false, 3,921 differ | refused at `painted_decides` |
| `toward` stays level on a ramp | `heads` (face) | false, 3,353 differ | refused at `straight` |
| `leads_beside` only straight there | `corner` (corner) | false, 75 differ | refused at `spiral_corner` |
| `leads_across` one way around only | `corner` (corner) | false, 228 differ | refused at `spiral_corner` |
| `triangle`: a corner is as high as the highest tile | `along_x` (face) | false, 5,160 differ | refused at `straight` |
| `floor`: a corner is halfway to the highest tile only | `floor` (face) | false, 1,990 differ | refused at `straight` |
| `floor` has no slope toward north and south | `floor` (face) | false, 12,416 differ | pass |
| `there` one step past the next center | `facts_of` (rise) | false, 3,244 differ | pass |
| `there` without a joined tile | `facts_of` (rise) | false, 20,680 differ | pass |
| `center` stays while walking | `center_is` (walk) | false, 8,728 differ | refused at `edges_count` |
| `Near` reaches one way only | `place_near` (turn) | false | refused at `edges_count` |
| `Under` counts empty ground, at height 0 | `put` (under) | **still true** | pass |
| `Highest`: no place has to be that high | `on_way.on` (way) | false | pass |
| `Highest`: other places may be higher | `on_way.on` (way) | false | refused at `painted_height_is_refused` |
| `Stands`: "nowhere" is always right | `standing.no` | false | refused at `no_answer_is_refused` |
| `touches` on the west edge only | `touched` (touch) | false, 908 differ | pass |
| `Lifted` without `touches` | `lifted` (ledge) | false | pass |
| `Lifted` where the two heights are the same | `lifted` (ledge) | false | pass |
| `HighestBeside` counts the tile itself too | `lifted` (ledge) | false | pass |
| `HighestBeside`: other places may be higher | `lifted` (ledge) | false | pass |
| `LiftAt` where the player can't be | `lift_to.on` (rise) | false | pass |
| `Low`: at most `reach`, no share | `low_as` (low) | false | pass |
| `Low`: half the share | `low_as` (low) | false | pass |
| `Low`: the share is always of `reach` | `low_as` (low) | **still true** | pass |
| `Low`: `steep` in place of the whole `reach` | `low_as` (low) | false | pass |
| `Plain`: only the lower height | `plain_as` (low) | **still true** | pass |
| The height law without `fits` | `player_stands_on_the_highest_floor` | false | pass |
| The law of open ways without `fits` | `joined_ways_are_open` | false | pass |
| The law of lifts without `fits` | `lifts_are_low` | false | pass |
| The height law for a body as wide as a tile | `player_stands_on_the_highest_floor` | false | pass |
| The law of open ways for a body as wide as a tile | `joined_ways_are_open` | seems still true: no way differs on 800 maps | pass |
| The law of lifts for a body as wide as a tile | `lifts_are_low` | false | pass |
| `fits` asks for a narrower body, in the height law | `player_stands_on_the_highest_floor` | **still true** | pass |
| A way is open only between level tiles | `joined_ways_are_open` | false | pass |
| `Plain` with a ramp on the next tile too | `lifts_are_low` | false | pass |
| `Exactly` only from the model to the meaning | `lifts` (low) | **still true** | pass |
| `Exactly` only from the meaning to the model | `lifts` (low) | **still true** | pass |

Six are still true, so a changed proof would pass:

- Empty ground at height 0 under the body changes nothing, because only the two joined tiles of a way are ever there.
- The other five make a law say less. Only reading them and the pinned hashes protect against that.

One more seems true, the law of open ways for a body exactly as wide as a tile. The law doesn't promise it, and the game has no such body.

### The same mistake in both

The proof can't see a mistake that is in the meaning and the model alike. These were made in both, or in `map.bend`, which both use. "Seems so" means that this proof no longer fits, but 94,283 questions (5,803 for `map.bend`) found nothing wrong, so a changed proof would probably pass. The last column is what [the comparison with the game](#the-model-and-the-game) would show after making the answers again.

| Change | Refused at | The laws still hold | Examples | Maps changed, of 303 |
| --- | --- | --- | --- | --- |
| `map.bend`: no walls at all | nowhere | **yes, still proved** | refused at `painted_in_vain` | 144 |
| `map.bend`: a line to the west is looked up on the wrong tile | `walled_back` (sides) | false | refused at `walls_behind` | 233 |
| `map.bend`: Smooth uphill is always on | nowhere | **yes, still proved** | refused at `painted_decides` | 182 |
| `map.bend`: the last of two tiles on one spot counts, not the first | `infer_complete` (listed) | seems so | pass | 0 |
| `map.bend`: no west or north rim | `home` (logic) | false | pass | 303 |
| `map.bend`: every height one lower | nowhere | **yes, still proved** | refused at `painted_in_vain` | 303 |
| `map.bend`: finishes are never found | `finishes` (paint) | false | refused at `painted_decides` | 0 |
| `map.bend`: Step and Ramp are swapped | `finishes` (paint) | false | refused at `painted_decides` | 0 |
| A step of exactly 0.7 isn't joined | `link` (ramps) | seems so | refused at `painted_in_vain` | 126 |
| Ways go through walls | `link` (ramps) | seems so | refused at `painted_in_vain` | 144 |
| A neighbor behind a painted finish isn't a way up | `rising` (ramps) | seems so | refused at `painted_still_counts` | 175 |
| No steepness limit where nothing is painted | `parts` (ramps) | false | refused at `too_steep` | 14 |
| No steepness limit for a painted Ramp | `slopes` (paint) | false | refused at `painted_in_vain` | 28 |
| A ramp without Smooth uphill | `parts` (ramps) | seems so | refused at `painted_decides` | 182 |
| Crossing ramps from Smooth uphill stay | `rule_joined` (meets) | seems so | refused at `corners` | 172 |
| A painted Step changes nothing | `step` (paint) | seems so | refused at `painted_decides` | 109 |
| A corner is as high as the highest tile | `corner` (corner) | false | refused at `straight` | 302 |
| A corner follows two ramps at most | `around` (corner) | seems so | refused at `spiral_corner` | 40 |

Three that are false break only the third law: with corners that high, or with steeper ramps, a lift can be higher than the law allows. The two about finishes in `map.bend` change only the meaning, because the model goes through the list of finishes itself.

So against a mistake like the others, the proof is no protection. The examples, the comparison with the game and a careful reader are. One gets past everything but the reader: which tile counts if a list has two on one spot. The game has no such map without stacked floors, which are left out.

## The model and the game

[`generated_painted_maps_match_the_bend_model`](../../tests/ordinary_painted_maps.rs) runs in the normal suite. It builds 303 maps of 6 by 6 tiles in the game and compares them with the model's answers in `maps.txt`:

| Compared | How many |
| --- | --- |
| Which ramps there are, on every map | 3,875 ramps, 3,134 of them painted |
| The height of a player at the center of every tile | 3,132 of them lifted by a ramp |
| of those tiles, ones where ramps turn, and ones with a ramp on all four sides | 1,436 and 138 |
| Every way between joined tiles is open | 27,872 |
| of those, ways where the model also moved the body along | 8,336 |
| of those, ways beside a ramp, and plain steps with no ramp | 18,276 and 6,940 |
| No way there: more than 0.7 apart, or a wall | 1,544 and 1,432 |
| The height at places along ways: where a lift can be, just before and after, the ends and between | 11,284 |
| Lifts at those places, with both their heights, and no lift at the others | 913 |
| of those, lifts as high as the law allows | 39 |

The test never works out where a ramp goes. That comes from the Bend side alone. In 29 pairs of maps, one tile or one wall that is next to neither end of a ramp decides whether the ramp is there. In 14 more, a finish painted over a crossing ramp doesn't bring the other one back. Nine ramps from Smooth uphill and 15 painted ones rise by exactly a tile's width. On eight other maps it is 1 mm more, and neither Smooth uphill nor a painted Ramp makes a ramp there. 3,692 ways beside ramps have a body wider than nine tenths of a tile, up to 1 mm narrower than the tile. Those maps have walls only 1 mm thick, because the game blocks a body that doesn't fit between its walls, and PM1 leaves that out. Heights and map corners are also moved far up, down and out, because the model only counts from 0. The test fails if it stops reaching about this many of any kind.

The model tries every whole place, which takes long on maps with fine steps. So `answers.bend` moves the body only where there are few. Elsewhere it gives the model's own `link`, marked `j` and not `o`. `ramps` proves that `link` is the same as `joined` in the meaning, and by law 2 that is the same as open.

No difference was found.

PM1 leaves out maps with doors. ([PD1](../painted-doors-162/README.md) is about those. The owner signed it on 2026-12-30.) The second test there, `doors_change_no_ramp_height_or_lift`, puts doors into 61 of the 303 maps, in about half of the places where two tiles meet without a wall. The model's answers for those maps without the doors still fit:

| Compared, on the 61 maps with doors | How many |
| --- | --- |
| Which ramps there are | 723, 362 of them through a door |
| The height at the center of every tile, and at places along ways | 580 centers lifted by a ramp, and 2,266 places |
| Lifts at those places | 183, 85 of them through a door |

It doesn't compare whether a way through a door is open, because a door blocks some bodies. PM1 doesn't cover these maps. Both tests together take about two seconds in a debug build.

### Faults in the Rust code

These 71 changes to the kernel, each made alone in a copy, all fail the tests:

- **Ramps from Smooth uphill:** several ways up take the first one; no steepness limit; a limit 1 mm too high; a rise of exactly one tile's width is too steep; a level neighbor counts as a way up; the choice is ignored, or missed on some tiles; a neighbor behind any finish, or behind a Step, isn't a way up.
- **Crossing ramps:** all stay; only the low end is checked; only the high end is checked; painted ramps that cross are left out too; a ramp that is painted over no longer crosses.
- **Painted finishes:** Step changes nothing, or makes a ramp; Ramp changes nothing, goes through walls, joins level tiles, has no steepness limit or one that is 1 mm too high, is too steep at exactly one tile's width, or goes up one way only.
- **Corners:** as high as the highest tile, the lowest, the mean of all, or the tile itself; only next tiles count; one side of a ramp isn't joined; joined to the wrong corner.
- **Height:** a ramp's high half stays level; ramps a tenth of a millimeter too high; standing at the painted height; standing without the corners, or without the sides; each of the four kinds of lines under a body on a turning tile left out; one of its sides left out; no lift across a ramp; a turning tile treated as straight; a rising or a falling half measured under the center; a floor lost when the center leaves it; the lowest floor in place of the highest; a line that counts for too long; a way back not turned around, on ramps and on a plain step; a plain step too late; a lift left out, or backwards.
- **Wide bodies:** over 1,900 mm treated as 1,900; every body 1 mm too narrow.
- **Contact:** a turning tile's corners swapped, or its floor too high, or the body too wide there; the parts of a route checked at full length; a ramp that slopes the other way.
- **Links:** 0.69 or 0.71 in place of 0.7; ramps and ways go through walls, or through walls painted from the other tile.
- **Doors:** no ramp goes through one; one is no way up for Smooth uphill; a painted Ramp makes no ramp through one; one closes the way like a wall; one painted from the higher tile is missed; the route through one leaves out the ramps, or stays level at a plain step; ramps through one don't join at the corners. Only the test with doors sees these eight.

So do 194 of 250 random ones, each one word, number or sign in the code for ramps, heights and contact. The other 56 were read one by one:

- 31 are in the game's own check for contact, which then overlooks a floor or stays as it was. This test can't notice that, because on these maps nothing is ever in the way. Other tests of the game catch 19 of them.
- 25 change what is drawn or reported, a rule for stacked floors, or nothing at all. One of them would take a ramp that rises 0.1 mm for flat, which no map here has. Other tests catch 10.

This is agreement on those maps, not a proof about the Rust code. Openings, stacked floors, custom surfaces, portals and roofs aren't on them. An opening counts as no wall: in a run that isn't kept, one on every face without a wall changed nothing on these maps.

### Making the answers again

With the pinned Bend, from the repository root (`split` because Bend runs out of stack on one large file):

```sh
cargo test --locked --test ordinary_painted_maps -- --ignored
rm -rf target/tmp/painted && mkdir target/tmp/painted && split -C 10000 -a 3 target/tmp/painted-maps.txt target/tmp/painted/
bend verification/painted-map-162/answers.bend target/tmp/painted/* > target/tmp/painted-answers.txt
cd verification/painted-map-162
{ sha256sum answers.bend map.bend subject.bend ../highest-support-162/subject.bend; cat ../../target/tmp/painted-answers.txt; } > maps.txt
```

Then update its line in `SOURCES.sha256`, and the hash of that file in `tools/verify.sh`.

## Reviews

An earlier version of this package, up to `adf677cf`, was reviewed in [pull request 356](https://github.com/TrainerX493/BDRPG/pull/356). It described the ramps and the step limit that the game had before #358 and #360, and was never signed. This version replaces it, so those reviews don't cover it. These are the reviews of this version. R1 and R2 read a law 2 with a second half that isn't there any more. R3 read law 2 as it is now, `keep.bend` and the test with doors:

| Round | Reviewed | Verdict |
| --- | --- | --- |
| R1 of the rewritten version | `cdd8ea76` | [PASS WITH FOLLOW-UPS](https://github.com/TrainerX493/BDRPG/pull/356#issuecomment-8132719529): two Low, that PM1's page didn't say what half of law 2 follows from, and that no generated map had a painted Ramp 1 mm too steep. Two suggestions for the page. All taken. No file that a signature would cover changed. |
| R2 | `47b2ea7b` | [PASS WITH FOLLOW-UPS](https://github.com/TrainerX493/BDRPG/pull/356#issuecomment-8134480741): three Low, all about wording on PM1's page, and a recommendation to drop the second half of law 2. That half said that no floor is ever in the way between two joined tiles. It was true by the meaning of its words, whatever the floor is, so it promised nothing. All taken, so `statements.bend` changed. |
| R3 | `507d8aa7` | [PASS WITH FOLLOW-UPS](https://github.com/TrainerX493/BDRPG/pull/356#issuecomment-8134815174): one Low, that this table left out R2. Taken. No file that a signature would cover changed. |
| Codex | `687a9799` | [PASS WITH FOLLOW-UPS](https://github.com/TrainerX493/BDRPG/pull/356#issuecomment-8135142684), read from the source after the signature: one Low, that this page named the wrong source for the answers marked `j`. Fixed. |
