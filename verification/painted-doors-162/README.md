# Doors on a painted map (#162)

**Signed by the owner on 2026-12-30** ([comment](https://github.com/TrainerX493/BDRPG/pull/412#issuecomment-8227614796)). A Bend proof about a model of BDRPG's painted maps with doors: when the way through a door is open. A way is open exactly when its two tiles are joined and the player fits through each door on it. Without a ramp on the two tiles, a doorway as big as the player is enough on any step. And only ramps that climb far beside the way can shut a door. All three laws are proved. The proof says nothing about the Rust code, which is [compared with the model](#the-model-and-the-game) on generated maps instead. [PD1](laws/PD1.md) has the exact statements, what they mean and what they leave out. Read that page first.

It builds on [PM1](../painted-map-162/README.md), the signed law about painted maps without doors, and uses its meaning, model and proof as they are. It changes no signed file.

| File | Holds |
| --- | --- |
| [map.bend](map.bend) | What a door is, and the sizes |
| [statements.bend](statements.bend) | What the laws mean, and the three laws |
| [subject.bend](subject.bend) | The model: PM1's model, the frames, and the body moving past them, step by step like the Rust code |
| [proof.bend](proof.bend) and `parts/` | The proofs of the three laws |
| [any_ramps.bend](any_ramps.bend) | A proof that ramps beside a way never climb more than two of the highest ramps. It's about the meaning alone and uses none of the three laws |
| [at_work.bend](at_work.bend) | What follows from the laws: a doorway with room for two of the highest ramps is open on any map. At the default sizes 2,250 mm is enough whatever is painted, and 1,800 mm where neither tile has a ramp |
| [examples.bend](examples.bend) | Hand-worked cases: ways through doors, doors that the meaning accepts and refuses, and why the laws ask for what they ask for. They use none of the three laws |
| [answers.bend](answers.bend), [maps.txt](maps.txt) | A program that runs the model on 347 maps, and its answers |

## How the proof goes

- **One frame, one move.** The model goes past the frames in moves: up or down at one place, and from each place to the next. `lines` and `blocks` say when a post or a bar is inside the moving body. `frame` puts the three parts of a frame together. A move hits it exactly when the body is in the frame, and the part from `start` up to `end` is between its feet and its head.
- **All moves.** `bits` and `moves` show that the way past a list of blocks is free exactly when each move misses each block. So each door can be looked at alone.
- **Heights.** `level` and `feet` show that the heights that the model moves the body at are those of the meaning: `Feet` holds for the heights from just before a place to just after it, and for no others. This is where PM1's parts about heights and lifts come in.
- **Under or over, all the way through.** On each move the body is under the bar or over the frame. Two moves in a row share a height, so they can't change from one to the other. `chain` carries that through the frame.
- **The first law.** `onway` shows that the doors that the meaning calls on the way are the ones whose frames the model puts on this edge, that both count the opening from the same height, and that no other door on the map is ever hit. `fits` has one door, both ways around, and `doors` all of them. That two joined tiles are open without doors is PM1's second law.
- **The other two follow from it.** `limit` shows that in a frame the feet get no higher than the higher tile and a share of `climb`. Either neither tile has a ramp, and then the share is 0, or the body is slim. For a slim body `climb` works that out from PM1's `highest` and the shape of the floor: beside the way, near the edge, the floor goes up by at most `climb` over a tile's width. `pass` gets from there to one door in a painter's words, and on level tiles back again. For the way back it needs three places: the edge, where the feet are as high as the higher tile, and the two ends of the frame, where the body is on one tile alone. `rules` has the lists of doors and the second law, and `share` the third.
- **Tiles without a size.** The third law also covers a tile that is 0 steps wide, where every height is 0. `zero` has that case.

As in PM1, many steps need one inequality from others, and a script outside this folder found the numbers for [PM1's checker](../painted-map-162/README.md#how-the-proof-goes) of those. Bend checks every use.

## Checks

With the pinned [Bend 2.0.41 and Lean 4.34.0](../toolchains/bend-2.0.41/README.md), on Linux x86_64 with 4 cores.

| Entry | `--verdict` | Time | Emitted book | Size | Kernel run on the book | Time |
| --- | --- | --- | --- | --- | --- | --- |
| `proof.bend` | ALL PROOFS CHECK | 13 s | `fbdb0fcb0fc9d470d646b4089e5f362589b3a7b1c2a9290aae4561ef9bb53f2e` | 3,141,625 bytes | ALL PROOFS CHECK | 2 s |
| `any_ramps.bend` | ALL PROOFS CHECK | 14 s | `b00ce2f8508126879c70c8795d9548524c95a2844b10b4235355b4827a40f6c7` | 3,163,617 bytes | ALL PROOFS CHECK | 3 s |
| `at_work.bend` | ALL PROOFS CHECK | 15 s | `939785062adb4d3989d688aa4f5c84cde1bfa7c96065458bfde13885ec76cdff` | 3,180,489 bytes | ALL PROOFS CHECK | 3 s |
| `examples.bend` | ALL PROOFS CHECK | 37 s | `0ec0b2806cc2c88b5cf3f72b5d986d71afab7238f5cfa66f0e1628bdba6c7afe` | 3,354,220 bytes | ALL PROOFS CHECK | 18 s |

To run them again, in this folder, with `bendtt` for the kernel that the first `--verdict` builds in `~/.bend/bendtt/`:

```sh
bend proof.bend --verdict
bend proof.bend -o proof.bendtt && sha256sum proof.bendtt && bendtt proof.bendtt
```

There is no `@unsafe` definition, foreign code or `?` placeholder. In three copies of the emitted book, one law's proof was damaged: it was given an empty list of doors in the first, what the law asks of the sizes in place of the player's height in the second, and a climb of 0 in the third. The kernel refuses each at that law. It also refused 192 copies with one variable in a random lemma of this folder swapped for another.

The laws were also tried out, before the proof and with the same `statements.bend`. Neither of these programs is kept here:

- **The meaning was worked out directly**, at every whole place of small random maps, and compared with the model: 233,448 ways on 7,200 maps of 3 by 3 tiles, 39,474 of them through doors, with no difference. 26,904 were open, 13,756 had a door without a bar, and 322 were open only because the feet were over a frame. The second law was right on all 11,372 ways through doors without ramps. The third was right on all 17,662 that it covers, 2,486 of them with nothing to spare, and 492 of those with ramps beside the way. The proof covers all of this. The counts under [Wrong versions](#wrong-versions) come from the same program, so they can't be repeated from this folder.
- **The way of moving was compared with a finer one.** 12,090 ways through doors gave the same answer with every step cut into 12, and only "is any part of a frame inside the body at this place" asked at each. Without the straight lines from one whole place to the next, that question gets a few ways in 1,000 wrong at the coarse steps, where a ramp takes the head into the bar between two places. No law is about this.

`tools/verify.sh`, and so every GitHub run, checks the exact hashes of the seven files that the signature covers, and through `SOURCES.sha256` every other file here but this page. No file can be added or left out. It also compares the hashes on PD1's page with those files and the toolchain lock, and refuses a `maps.txt` that changed, or that names other model files as its source. It doesn't make the answers again. PM1 and HS1, which the proof uses, have their own checks. It doesn't replay Bend.

## The model and the game

[`ways_through_doors_match_the_bend_model`](../../tests/ordinary_painted_doors.rs) runs in the normal suite. It builds 347 maps in the game and compares them with the model's answers in `maps.txt`:

| Compared | How many |
| --- | --- |
| Ways through doors, open or shut | 7,362: 3,470 open and 3,892 shut |
| of those, a door on the lower tile, on the higher, on both, between level tiles | 2,102, 2,198, 2,078, 984 |
| of those, on a ramp through the door, and with only other ramps on the two tiles | 2,416 and 3,074 |
| of those, without ramps, open only because the opening counts from the higher tile | 378 |
| of those, open with a doorway lower than the player, because there is no bar | 364 |
| of those, shut only because of ramps, and open only because of them | 410 and 372 |
| of those, open with the feet over the frame, and with the head beneath it | 190 and 38 |
| of those, shut for a body wider than the doorway | 928 |
| Ways without a door on maps with doors, all open | 9,386 |
| Which ramps there are, on every map | 2,570 |
| The height of a player at the center of every tile | 2,309 of them lifted by a ramp |
| The height at places along ways, and the lifts there | 6,524 and 650 |

In 60 pairs of maps the doorway is just high enough for one way, and 1 mm lower in the second map. In 30 more the doorway is too low, but the door has no bar in the first map, and in the second one the frame is 1 mm higher, so there is a bar of 1 mm. The model opens the first and shuts the second, like the game. The last 77 maps are fixed cases, nearly all of them for the numbers on PD1's page. Where the game shuts a way, it names a door on that way.

The same comparison with 80 other seeds, on 21,773 maps with 577,986 ways through doors and 7,373 such pairs, found no difference either. Those aren't kept. They can differ in one odd case, [over a low frame](laws/PD1.md#over-the-frame-or-beneath-it), which these maps didn't hit.

This is agreement on those maps, not a proof about the Rust code. Stacked floors, custom surfaces, portals and roofs aren't on them, and neither are bodies that don't fit between two walls.

### Faults in the Rust code

These 18 changes to the kernel, each made alone in a copy, all fail the test:

- **What the opening counts from:** the tile that the door is painted on, as before; the lower of the two tiles; the next tile; 1 mm more than the higher tile; 1 mm less.
- **The frame:** all of it moves up with the opening; only its top does; only the bottom of its posts does; a bar is left where there is none; a bar of 1 mm is left out; no bar at all; a bar without a top; no posts; a doorway 2 mm narrower; frames 1 mm thick; frames on one axis only.
- **Contact:** the body isn't held against a frame while it goes straight up or down; no frame closes a way.

## Wrong versions

Each change below was made alone, in a copy. The proof stayed as it is. "Refused at" names the definition where the proof stops, and the file in `parts/` it is in, or `proof.bend` when none is given. "Examples" names the first case that refuses the change. The last column counts the ways of 19,592 small random ones (3,418 through doors) where the three laws are then wrong. The examples were checked with the three laws left out, so a change to a law itself shows nothing there.

### Wrong models

| Change to `subject.bend` | Refused at | Examples | Maps changed, of 347 | Wrong for law 1, 2, 3 |
| --- | --- | --- | --- | --- |
| The opening counts from the tile that the door is painted on (the rule before #401) | `linked` (onway) | refused at `steps` | 219 | 488, 58, 356 |
| The opening counts from the lower of the two tiles | `linked` (onway) | refused at `steps` | 244 | 1,012, 116, 756 |
| The opening counts from the next tile's floor | `linked` (onway) | refused at `steps` | 186 | 598, 66, 448 |
| The opening counts from the higher tile, joined or not | `linked` (onway) | pass | 0 | 0, 0, 0 |
| The whole frame stands on the higher tile | `one_past` (doors) | refused at `bars` | 87 | 176, 34, 64 |
| The frame's top counts from the higher tile too | `one_past` (doors) | refused at `bars` | 89 | 190, 44, 70 |
| The posts start at the higher tile | `one_past` (doors) | refused at `low_frames` | 17 | 54, 8, 0 |
| A bar is left where it would start at the frame's top or above | `section_hit` (blocks) | refused at `bars` | 75 | 170, 60, 72 |
| The frame stands on the next tile's floor | `one_past` (doors) | refused at `bars` | 105 | 326, 72, 64 |
| Every frame stands at height 0 | `one_past` (doors) | refused at `bars` | 154 | 506, 142, 0 |
| Only doors on east and south sides count | `each` (doors) | refused at `low_doorways` | 208 | 444, 114, 0 |
| Only the first door on the map counts | `each` (doors) | refused at `low_doorways` | 218 | 972, 270, 0 |
| The body is never held against a frame while it goes straight up or down | `hits` (moves) | refused at `past_the_frame` | 3 | 18, 0, 0 |
| The body is held against the frames only at whole places, not between them | `hits` (moves) | refused at `slopes` | 38 | 26, 0, 0 |
| Only the lower end of a lift or slope counts | `move_two` (moves) | refused at `slopes` | 40 | 32, 0, 0 |
| Only the upper end counts | `move_two` (moves) | refused at `low_frames` | 3 | 32, 0, 0 |
| The body moves at the painted heights, without the ramps | `went` (doors) | refused at `slopes` | 152 | 114, 0, 0 |
| Touching a frame beside the body counts as inside | `hit` (blocks) | refused at `widths` | 81 | 1,122, 230, 342 |
| Touching one in front or behind counts as inside | `hit` (blocks) | refused at `slopes` | 83 | 1,102, 240, 328 |
| Touching one with the head counts as inside | `hit` (blocks) | refused at `steps` | 53 | 354, 46, 210 |
| Touching one's top with the feet counts as inside | `hit` (blocks) | refused at `no_thickness` | 1 | 8, 0, 0 |
| Frames have no thickness | `one_past` (doors) | refused at `slopes` | 66 | 76, 8, 0 |
| Frames on a north to south edge are thick on the west side only | `section_hit` (blocks) | refused at `slopes` | 38 | 16, 0, 0 |
| Frames have no posts | `one_past` (doors) | refused at `widths` | 38 | 444, 126, 0 |
| No posts, and the bar goes all along the side | `one_past` (doors) | refused at `widths` | 38 | 444, 126, 0 |
| Frames have no bar | `one_past` (doors) | refused at `low_doorways` | 202 | 490, 130, 0 |
| The bar has no top | `one_past` (doors) | refused at `bars` | 54 | 324, 92, 116 |
| One post has no top | `one_past` (doors) | refused at `low_frames` | 8 | 108, 26, 24 |
| A frame counts though the body passes beside it | `hit` (blocks) | refused at `steps` | 335 | 3,732, 756, 2,528 |
| A door on a west side stands at the tile's east edge | `flat_on` (frame) | refused at `low_doorways` | 245 | 444, 104, 174 |
| Doorways are half as wide | `one_past` (doors) | refused at `widths` | 103 | 918, 174, 670 |
| A way west or north isn't worked out from its other end | `went` (doors) | refused at `low_doorways` | 261 | 719, 180, 208 |
| Nothing is ever in the way | `hit` (blocks) | refused at `low_doorways` | 244 | 1,072, 298, 0 |
| Any door on the map shuts every way | `went` (doors) | refused at `steps` | 340 | 6,616, 1,322, 4,678 |
| PM1's look for floors in the way is left out | `opened` (doors) | pass | 0 | 0, 0, 0 |

Two leave the laws true. No way crosses a door where nothing is joined, so it doesn't matter there what its opening counts from. And PM1's second law says that no floor is ever in the way between joined tiles, so leaving out that look changes nothing. This proof refuses both, because it follows the model as it is written.

### Weakened meaning

| Change to `statements.bend` | Refused at | Examples | Wrong for law 1, 2, 3 |
| --- | --- | --- | --- |
| `on_way`: only this tile's side | `here_or_there` (onway) | refused at `on_the_way` | 469, 129, 191 |
| `on_way`: only the next tile's side | `here_or_there` (onway) | refused at `on_the_way` | 469, 129, 191 |
| `on_way`: any side of the two tiles | `here_or_there` (onway) | refused at `on_the_way` | 1,332, 338, 0 |
| `EachDoor`: only the first door on the list | `each.on` (doors) | pass | 972, 270, 376 |
| `higher`: always this tile | `joined_here` (onway) | refused at `fits_under` | 493, 0, 0 |
| `higher`: always the next tile | `joined_here` (onway) | pass | 493, 0, 0 |
| `higher`: the lower one of the two | `joined_here` (onway) | refused at `fits_under` | 986, 0, 0 |
| `start`: the bar counts from the tile that the door is painted on | `fits.side` (fits) | refused at `fits_without_a_bar` | 488, 0, 0 |
| `start`: the posts are never in the way | `fits.side` (fits) | refused at `width_is_refused` | 444, 0, 0 |
| `start`: a body as wide as the doorway meets the posts | `fits.side` (fits) | pass | 790, 0, 0 |
| `start`: the posts start at the higher tile | `fits.side` (fits) | refused at `no_thickness` | 54, 0, 0 |
| `end`: counted from height 0 | `fits.side` (fits) | refused at `a_bar_above` | 546, 0, 0 |
| `NoBar`: also for a bar 1 high | `fits.on` (fits) | refused at `refused.by` | 444, 0, 0 |
| `NoBar`: only if the frame ends lower than the bar would start | `fits.on` (fits) | refused at `refused.by` | 106, 0, 0 |
| `Feet`: lifts are left out | `feet_between` (feet) | refused at `fine_feet` | 2, 0, 0 |
| `Feet`: only on lifts | `feet_between` (feet) | refused at `fine_feet` | 630, 0, 0 |
| `InFrame`: as if the frame had no thickness | `fits.side` (fits) | refused at `goes_under` | 26, 0, 0 |
| `InFrame`: only while the center is in the frame | `fits.side` (fits) | refused at `goes_under` | 76, 0, 0 |
| `InFrame`: only right at the edge between the tiles | `fits.side` (fits) | refused at `goes_under` | 136, 0, 0 |
| `InFrame`: without the first and the last place | `fits.side` (fits) | refused at `goes_under` | 26, 0, 0 |
| `InFrame`: one step longer at both ends | `fits.side` (fits) | refused at `goes_under` | 40, 0, 0 |
| `InFrame`: the whole way from center to center | `fits.side` (fits) | refused at `goes_under` | 32, 0, 0 |
| `Under`: the feet, and not the head | `fits.side` (fits) | refused at `goes_under` | 642, 0, 0 |
| `Under`: touching the bar is too high | `fits.side` (fits) | refused at `goes_under` | 354, 0, 0 |
| `Fits`: a missing bar makes no difference | `fits.side` (fits) | refused at `goes_under` | 186, 0, 0 |
| `Fits`: never over the frame | `fits.side` (fits) | refused at `goes_under` | 22, 0, 0 |
| `Fits`: never under the bar | `fits.side` (fits) | refused at `goes_under` | 1,388, 0, 0 |
| `Fits`: always | `fits.side` (fits) | refused at `goes_under` | 1,072, 0, 0 |
| `Bare`: also for a bar 1 high | `rule_fits` (pass) | refused at `a_bar` | 0, 94, 166 |
| `Bare`: the bar counts from the tile that the door is painted on | `rule_fits` (pass) | refused at `no_bar` | 0, 34, 0 |
| `Passes`: a frame without a height counts too | `rule_fits` (pass) | refused at `spare` | 0, 26, 0 |
| `Passes`: a missing bar makes no difference | `rule_fits` (pass) | refused at `spare` | 0, 36, 0 |
| `Passes`: for a body of any width | `rule_fits` (pass) | refused at `spare` | 0, 126, 100 |
| `Passes`: for a player of any height | `rule_fits` (pass) | refused at `spare` | 0, 130, 274 |
| `Passes`: `more` is left out | `rule_fits` (pass) | refused at `no_spare` | 0, 0, 48 |
| `beside`: any side, also ahead and behind | nowhere: the proof still fits | refused at `climbs_there` | 0, 0, 0 |
| `Climbs`: only from this tile | `climbs_no` (rules) | refused at `climbs` | 0, 0, 12 |
| `Climbs`: only one ramp far | `climbs_no` (rules) | refused at `climbs` | 0, 0, 6 |
| `share`: nothing | `ways` (share) | refused at `no_spare` | 0, 0, 48 |
| `share`: half of it | `ways` (share) | refused at `no_spare` | 0, 0, 14 |
| `share`: 1 less | `ways` (share) | refused at `no_spare` | 0, 0, 4 |
| `share`: twice as much | `ways` (share) | refused at `spare` | 0, 0, 0 |
| `Slim`: one step wider | `ways` (share) | refused at `not_slim` | 0, 0, 4 |
| `Slim`: only that a body and a wall fit on one tile | `ways` (share) | refused at `not_slim` | 0, 0, 4 |
| The second law with ramps on the two tiles | `plain_doors_are_open_by_size` | pass | 0, 62, 0 |
| The second law with ramps on the next tile | `plain_doors_are_open_by_size` | pass | 0, 8, 0 |
| The second law for a player without a height too | `plain_doors_are_open_by_size` | pass | 0, 16, 0 |
| The third law for tiles that are not joined too | `ramps_shut_no_door_with_a_share_to_spare` | pass | 0, 0, 7,852 |
| The third law without anything to spare | `ramps_shut_no_door_with_a_share_to_spare` | pass | 0, 0, 48 |
| The first law says nothing of doors | `ways_are_open_where_the_player_fits` | pass | 1,072, 0, 0 |

A wrong `Feet`, `InFrame`, `Under`, `Over` or `Fits` is refused at the lemma that the examples use to try every place, so that column doesn't name a case there. Where the examples pass, the laws are wrong for ways of the sample.

Two show nothing wrong, `beside` for any side and twice the share. They leave the third law true, but it asks for more than it needs to then, and says less. The proof survives the first of them as it is. Only reading the laws and the pinned hashes protect against that.

### The same mistake in both

The proof can't see a mistake that is in the meaning and the model alike, unless it makes the laws false. These were made in both:

| Change | Refused at | Examples | Maps changed, of 347 | Wrong for law 1, 2, 3 |
| --- | --- | --- | --- | --- |
| The opening counts from the tile that the door is painted on | `linked` (onway) | refused at `steps` | 219 | 0, 58, 356 |
| It counts from the lower of the two tiles | `linked` (onway) | refused at `steps` | 244 | 26, 116, 610 |
| The whole frame stands on the higher tile | `fits.side` (fits) | refused at `bars` | 87 | 0, 34, 64 |
| Only the frame's top counts from the higher tile | `fits.side` (fits) | refused at `bars` | 89 | 0, 44, 70 |
| Only the posts start at the higher tile | `fits.side` (fits) | refused at `low_frames` | 17 | 0, 8, 0 |
| Frames never have a bar | `fits.side` (fits) | refused at `low_doorways` | 202 | 0, 130, 0 |
| Frames have no thickness | `fits.side` (fits) | refused at `slopes` | 66 | 50, 8, 0 |
| Doors do nothing (`on_way` is never true) | `hit` (blocks) | refused at `low_doorways` | 244 | 0, 0, 0 |

**The last one leaves all three laws true.** This proof stops at it, but a changed one would fit. If the meaning calls no door on the way and the model never looks for a frame, the laws say nothing about doors. That is why [PD1's page](laws/PD1.md#exact-statements) shows `on_way` in full. The examples and the comparison with the game refuse it.

The meaning says where a frame stands in `start` and `end`, and the signature covers it. So a model alone that moves the frame makes the first law false. If the meaning moves it too, the first law can't tell. The second and the third law say in their own words when a door has no bar (`Bare`, in `Passes`), so at least the second one is false then: for a frame that moves up or down, its top or its posts, for one that never has a bar, and for an opening that counts from another tile. A frame that moves sideways by at most half its thickness makes only the third one false, and only for a body close to the limit of `Slim`. If it moves farther, the second one can be false too. A frame that is thinner, but not without any thickness, may make neither false. `InFrame` says where the frame is, so it has to be read by itself. An earlier draft used `NoBar` there, and then none of the three noticed those mistakes. For a door on the way and a body no wider than the doorway, `Bare` asks the same as `NoBar`. So the two laws mean what they meant before, and only the check on `start` and `end` is new. A scratch proof, not kept here, showed that the old and the new `Passes` agree for every door on the way.

## Making the answers again

With the pinned Bend, from the repository root (`split` because Bend runs out of stack on one large file):

```sh
cargo test --locked --test ordinary_painted_doors -- --ignored
rm -rf target/tmp/doors && mkdir target/tmp/doors && split -C 10000 -a 3 target/tmp/painted-doors.txt target/tmp/doors/
bend verification/painted-doors-162/answers.bend target/tmp/doors/* > target/tmp/doors-answers.txt
cd verification/painted-doors-162
{ sha256sum answers.bend map.bend subject.bend ../painted-map-162/{answers,map,subject}.bend ../highest-support-162/subject.bend; cat ../../target/tmp/doors-answers.txt; } > maps.txt
```

## Reviews

| Round | Reviewed | Verdict |
| --- | --- | --- |
| R1 | `c943bc34` | [CHANGES REQUIRED](https://github.com/TrainerX493/BDRPG/pull/412#issuecomment-8222747389), for the wording only: one Medium, that the page and a comment in `statements.bend` said that a ramp through a door never shuts it. On a step of 0.02 to 0.04 it can, with ramps that climb more than 1.28 beside the way. The laws were right. Two Low, about when the limit is exact and about frames that move sideways, and a suggestion for the test. All taken. `statements.bend` changed in that comment only, and the emitted books are the same. |
| R2, a new reviewer | `e15299bc` | [PASS WITH FOLLOW-UPS](https://github.com/TrainerX493/BDRPG/pull/412#issuecomment-8223649396): R1's findings are fixed. Three Low, that two rows of the page's table left out that no ramp is between the two tiles, that the page said too much about what laws 2 and 3 notice, and a sentence here about frames that move sideways. Two suggestions for the page. All taken. No file that a signature would cover changed. |
| Codex | `6021c498` | [PASS WITH FOLLOW-UPS](https://github.com/TrainerX493/BDRPG/pull/412#issuecomment-8227785274), read from the source after the signature: three Low, that the signature wasn't recorded yet, that a count in the table above called ways straight on from a ramp "beside" it, and that the plain words left out a frame without a height. All taken. No signed file changed. |
