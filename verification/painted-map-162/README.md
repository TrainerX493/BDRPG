# Height and blocked ways on a painted map (#162)

**Proposed. Not signed.** A Bend proof about a model of BDRPG's painted maps: the player always stands on the highest floor under them, and beside a ramp a way is blocked exactly when a step on it is over the step limit. It proves nothing about the Rust code, which is [compared with the model](#the-model-and-the-game) on generated maps instead. [PM1](laws/PM1.md) has the exact statements, what they mean and what they leave out. Read that page first.

It carries [HS1](../highest-support-162/README.md) over from one row of given floor pieces to a whole map, where the tiles, walls and Smooth uphill choices decide what the floor is. It uses HS1's model and proof as they are, and changes no signed law.

| File | Holds |
| --- | --- |
| [map.bend](map.bend) | What a painted map is: tiles, walls, neighbors |
| [statements.bend](statements.bend) | What the laws mean, and the two laws |
| [subject.bend](subject.bend) | The model: links, ramps, floor pieces, heights and verdicts, step by step like the Rust code |
| [proof.bend](proof.bend) and `parts/` | The proofs of both laws |
| [examples.bend](examples.bend) | Hand-worked cases: a ramp run up and down, a 750 mm step, a ramp across the way, corners, walls, blocked ways. Also wrong answers that the meaning refuses, and why the body has to be narrower than a tile |
| [answers.bend](answers.bend), [maps.txt](maps.txt) | A program that runs the model on 303 generated maps, and its answers. It works out a map's ramps once, so it calls `player.on` and `blocked.on`, which `player` and `blocked` in the laws only pass on to |

## Checks

With the pinned [Bend 2.0.41 and Lean 4.34.0](../toolchains/bend-2.0.41/README.md), on Linux x86_64.

| Entry | `--verdict` | Emitted book | Kernel run on the book |
| --- | --- | --- | --- |
| `proof.bend` | ALL PROOFS CHECK | `d0b2b6efad8e90e614b28ef2fd326e95021515d332095aa26fd33afc031b5858` | ALL PROOFS CHECK |
| `examples.bend` | ALL PROOFS CHECK | `444c3405511b04248ffd0693ab44d80c09fc3410f4f8fddb8fd0e8a53f8d2dba` | ALL PROOFS CHECK |

There is no `@unsafe` definition, foreign code or `?` placeholder. In two copies of the emitted book, one law's proof was damaged: half a tile and the body swapped in the first, the body given as the step limit in the second. The kernel refuses both at that law.

The meaning was also worked out directly, by trying every whole place, and compared with the model: 393,472 questions on 600 random 3 by 3 maps, with no difference. That program isn't kept here, because the proof covers what it did. The counts "of 33,952" below come from it too, so they can't be repeated from this folder. The other columns can, except "seems so".

`tools/verify.sh`, and so every GitHub run, checks the exact hashes of the four files a signature would cover, and through `SOURCES.sha256` every other file here but this page. No file can be added or left out. It also compares the hashes on PM1's page with those files and the toolchain lock, and refuses a `maps.txt` that wasn't made with this model. The rest of HS1, which the proof uses, has its own check. It doesn't replay Bend.

## Wrong versions

Each change below was made alone, in a copy. The proof stayed as it is. "Refused at" names the definition where the proof stops, and the file in `parts/` it is in, or `proof.bend` when none is given. The examples were checked without the ones that use the two laws, because those can't pass without a proof.

### Wrong models

Each makes a law false, and not only unproved: it gives a wrong answer to some of 33,952 questions on 50 random small maps, where the right model gives none. It also changes the recorded answers for some of the 303 maps.

| Change to `subject.bend` | Refused at | Maps changed, of 303 | Wrong answers, of 33,952 | Examples |
| --- | --- | --- | --- | --- |
| Links go through walls | `link` (ramps) | 151 | 1,252 | pass |
| A step of exactly 0.7 isn't joined | `link` (ramps) | 81 | 561 | refused at `side_steps` |
| A level neighbor counts as a way up | `rising` (ramps) | 278 | 795 | refused at `beside_heights` |
| With several ways up, the first one wins | `ways_view` (ramps) | 299 | 366 | pass |
| No steepness limit | `one_ramp` (ramps) | 22 | 285 | pass |
| A ramp without Smooth uphill | `infer_sound` (listed) | 277 | 131 | refused at `step_heights` |
| Crossing ramps: only the low end is checked | `kept_sound` (kept) | 220 | 275 | pass |
| Crossing ramps: only the high end is checked | `kept_sound` (kept) | 103 | 53 | pass |
| Crossing ramps stay | `kept_sound` (kept) | 220 | 320 | pass |
| No lift from a ramp, standing or across the way | `high_back` (raise) | 301 | 206 | refused at `run_centers` |
| The lift looks at one side only | `high_back` (raise) | 257 | 103 | pass |
| No lift from a ramp across the way | `shape.on` (face) | 182 | 180 | refused at `beside_heights` |
| A falling half measured from its high end | `front_half` (line) | 190 | 330 | refused at `down_ways` |
| A way west or north isn't turned around | `right` | 267 | 850 | refused at `run_ways` |
| The body reaches ahead only | `walk_is` (walk) | 298 | 210 | refused at `down_ways` |
| An empty spot has a height | `right` | 291 | 372 | refused at `nowhere` |
| A step of exactly the limit blocks | `up_is` (jump) | 54 | 322 | refused at `side_steps` |
| Only a step up blocks | `up_is` (jump) | 227 | 66 | pass |
| Leaving a tile isn't checked | `jumps_split` (blocked) | 227 | 66 | pass |
| Plain steps count for the limit | `verdict` (blocked) | 245 | 376 | refused at `plain_steps` |
| Only a ramp on the first tile counts | `verdict` (blocked) | 243 | 76 | refused at `side_steps` |
| The step limit a little too big | `verdict` (blocked) | 6 | 6 | refused at `side_steps` |
| A way is never blocked | `verdict` (blocked) | 243 | 154 | refused at `side_steps` |
| A way is always blocked | `verdict` (blocked) | 303 | 12,646 | refused at `side_steps` |
| The player can never be anywhere | `right` | 303 | 4,472 | refused at `run_centers` |

The examples mostly check the meaning of a ramp, not the model's list of ramps, so they let most wrong ramp rules in the model pass. The proof and the 303 maps don't.

### Weakened meaning

A law can also be hollowed out by a wrong definition. A number counts the answers that no longer fit the model, of the same 33,952. "False" without a number has a counterexample worked out by hand.

| Change to `statements.bend` | Refused at | The law is then | Examples |
| --- | --- | --- | --- |
| `joined` ignores walls | `link` (ramps) | false, 1,252 differ | refused at `one_way_up` |
| `joined` for any rise | `link` (ramps) | false, 505 differ | refused at `one_way_up` |
| `uphill` counts level neighbors | `rising` (ramps) | false, 795 differ | refused at `smooth_and_level` |
| `asks` with several ways up | `parts` (ramps) | false, 245 differ | refused at `corners` |
| `asks` for steeper ramps | `parts` (ramps) | false, 285 differ | refused at `one_way_up` |
| `asks` without Smooth uphill | `parts` (ramps) | false, 131 differ | refused at `smooth_and_level` |
| `ramp` looks for crossings at one end only | `rule_joined` (meets) | false, 233 differ | refused at `corners` |
| `wanted` only from the lower tile | `rule_joined` (meets) | false, 792 differ | refused at `halfway` |
| `line` stays level past the center | `line_back` (line) | false, 437 differ | refused at `halfway` |
| `floor` has no slope along z | `floor` (face) | false, 411 differ | refused at `halfway` |
| `there` one step past the next center | `way_joined` | false | pass |
| `there` without a joined tile | `way_joined` | false, 4,554 differ | pass |
| `center` stays while walking | `center_is` (walk) | false, 1,595 differ | refused at `edges_count` |
| `Near` reaches one way only | `high.on` (raise) | false, 301 differ | refused at `edges_count` |
| `Under` counts empty ground, at height 0 | `put` (under) | **still true** | refused at `all_lower` |
| `Highest`: no place has to be that high | `on_way.on` (way) | false | pass |
| `Highest`: other places may be higher | `on_way.on` (way) | false | refused at `wide_height_is_wrong` |
| `Stands`: "nowhere" is always right | `standing.no` | false | pass |
| `touches` on the west edge only | `touched` (touch) | false, 108 differ | refused at `wide_verdict_is_wrong` |
| `StepAt` without `touches` | `step_high` (high) | false, 1,246 differ | pass |
| `StepAt` at exactly the limit | `step_high` (high) | false, 322 differ | refused at `wide_verdict_is_wrong` |
| `StepAt` compares the tile with itself too | `step_high` (high) | false | refused at `wide_verdict_is_wrong` |
| `Blocked` with a ramp on the first tile only | `verdict_to` (blocked) | false, 76 differ | pass |
| `Blocked` for plain steps too | `verdict_to` (blocked) | false, 376 differ | pass |
| `Blocked` between tiles that aren't joined | `verdict_to` (blocked) | false, 732 differ | pass |
| `HighStep` past the next center | `step_high` (high) | false, 636 differ | pass |
| The height law without `fits` | `player_stands_on_the_highest_floor` | false | pass |
| The blocked law without `fits` | `way_is_blocked_by_a_high_step` | false | pass |
| Both laws for a body as wide as a tile | `player_stands_on_the_highest_floor` | false | pass |
| `Exactly` only from the model to the meaning | `exactly_over` (jump) | **still true** | pass |
| `Exactly` only from the meaning to the model | `exactly_over` (jump) | **still true** | pass |
| `fits` asks for a narrower body | `player_stands_on_the_highest_floor` | **still true** | pass |

Four are still true, so a changed proof would pass:

- Empty ground at height 0 changes nothing, because only the two joined tiles of a way are ever under the body.
- The other three make the laws say less. Only reading them and the pinned hashes protect against that.

### The same mistake in both

The proof can't see a mistake that is in the meaning and the model alike. These were made in both, or in `map.bend`, which both use. "Seems so" means that this proof no longer fits, but the 33,952 questions found nothing wrong, so a changed proof would probably pass. The last column is what [the comparison with the game](#the-model-and-the-game) would show after making the answers again.

| Change | Refused at | The laws still hold | Examples | Maps changed, of 303 |
| --- | --- | --- | --- | --- |
| `map.bend`: no walls at all | nowhere | **yes, still proved** | refused at `one_way_up` | 151 |
| `map.bend`: the wall to the west is looked up on the wrong tile | `walled_back` (sides) | false | refused at `walls_behind` | 131 |
| `map.bend`: Smooth uphill is always on | nowhere | **yes, still proved** | refused at `step_heights` | 277 |
| `map.bend`: the last of two tiles on one spot counts, not the first | `infer_complete` (listed) | seems so | pass | 0 |
| `map.bend`: no west or north rim | `home` (logic) | false | pass | 303 |
| `map.bend`: every height one lower | nowhere | **yes, still proved** | refused at `run_centers` | 303 |
| A step of exactly 0.7 isn't joined | `link` (ramps) | seems so | refused at `side_steps` | 81 |
| Links go through walls | `link` (ramps) | seems so | refused at `one_way_up` | 151 |
| With several ways up, the first one wins | `ways_view` (ramps) | seems so | refused at `one_way_up` | 299 |
| No steepness limit | `parts` (ramps) | seems so | refused at `one_way_up` | 22 |
| A ramp without Smooth uphill | `parts` (ramps) | seems so | refused at `step_heights` | 277 |
| Crossing ramps stay | `rule_joined` (meets) | seems so | refused at `corners` | 220 |
| A step of exactly the limit blocks | `up_is` (jump) | seems so | refused at `side_steps` | 54 |
| Plain steps count for the limit | `verdict_to` (blocked) | seems so | refused at `plain_steps` | 245 |
| Only a ramp on the first tile counts | `verdict_to` (blocked) | seems so | refused at `side_steps` | 243 |

So against a mistake like these, the proof is no protection. The examples, the comparison with the game and a careful reader are. One gets past everything but the reader: which tile counts if a list has two on one spot. The game has no such map without stacked floors, which are left out.

## The model and the game

[`generated_painted_maps_match_the_bend_model`](../../tests/ordinary_painted_maps.rs) runs in the normal suite, in about a second in a debug build. It builds 303 maps of 6 by 6 tiles in the game and compares them with the model's answers in `maps.txt`:

| Compared | How many |
| --- | --- |
| Which ramps there are, on every map | 1,624 ramps |
| The height of a player at the center of every tile | 1,624 of them lifted by a ramp |
| Whether each way is open, blocked by a step or not there | 23,668 open, 4,382 blocked |
| of those, ways beside a ramp, and plain steps with no ramp | 12,220 and 12,266 |
| No way there: more than 0.7 apart, or a wall | 1,232 and 1,672 |
| The height at places along 1,356 ways, and no height on 159 that aren't there: where a step can be, just before and after, the ends and between | 9,392 |

The test never works out where a ramp goes. That comes from the Bend side alone. In 22 pairs of maps, one tile that is next to neither end of a ramp decides whether the ramp is there, and in 21 pairs one wall does. 2,400 ways beside ramps have a body wider than nine tenths of a tile, up to 1 mm narrower than the tile. Those maps have walls only 1 mm thick, because the game blocks a body that doesn't fit between its walls, and PM1 leaves that out. Heights and map corners are also moved far up, down and out, because the model only counts from 0. The test fails if it stops reaching about this many of any kind.

No difference was found.

### Faults in the Rust code

These 28 changes to the kernel, each made alone in a copy, all fail the test:

- **Ramp rule:** several ways up take the first one; no steepness limit; a rise of exactly one tile's width is too steep; a level neighbor counts as a way up.
- **Crossing ramps:** all stay; only the low end is checked; only the high end is checked. The first two stop at the game's own check that no tile slopes both ways.
- **Lift:** none when standing; one side only when standing; none across the way; one side only across the way; the falling side counts against it.
- **Height:** a rising or a falling half measured under the center; a floor lost when the center leaves it; a ramp a tenth of a millimeter too high; a plain step not turned around going down.
- **Step limit:** exactly the limit refused; twice the limit; only steps up; never; plain steps count too.
- **Wide bodies:** over 1,900 mm treated as 1,900; every body 1 mm too narrow.
- **Walls:** one painted from the other tile ignored; ramps see through walls. HS1's test catches the other 26 of the 28, but not these two.
- **Links:** 0.69 or 0.71 in place of 0.7.

Two more pass, as expected:

- The lower floor is named for a blocked way, not the higher one. PM1 leaves out which floor is named. HS1's test file catches this one.
- No steepness limit for tiles of exactly 1,700 mm, a size that no generated map has. No test here can rule out a fault at a size or shape it doesn't try.

This is agreement on those maps, not a proof about the Rust code. Doors, stacked floors, custom surfaces, portals and roofs aren't on them.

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

| Round | Reviewed | Verdict |
| --- | --- | --- |
| R1 | `72986c58` | [PASS WITH FOLLOW-UPS](https://github.com/TrainerX493/BDRPG/pull/356#issuecomment-8051742061): no change to a file a signature would cover. One Medium: PM1's page didn't say that walls beside the way are left out. Six Low and one suggestion, on wording and evidence. All taken. The reviewer's own search on 5,100 maps found no difference from the model or the game. |
| R1b | `6c932258` | [PASS WITH FOLLOW-UPS](https://github.com/TrainerX493/BDRPG/pull/356#issuecomment-8051824391): R1 corrected. Four Low on wording, all taken. |
| R2 | `a3bf6b6a` | [PASS WITH FOLLOW-UPS](https://github.com/TrainerX493/BDRPG/pull/356#issuecomment-8052269164), from a fresh reviewer who tested the exact laws against what the owner picked: no change to a file a signature would cover. Two Medium on PM1's page: it didn't say plainly what the step limit is and where it counts, or state the ramp rule. Two Low. All taken. |
| R2b | `37b33d43` | [PASS WITH FOLLOW-UPS](https://github.com/TrainerX493/BDRPG/pull/356#issuecomment-8052269361), on those changes: one Medium, that the step is measured at the body, four Low and two suggestions. All taken. The ramp rule on the page, written again as code, matched the game on 6,000 maps. |
