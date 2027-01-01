# #97: breaks, trials and timings

What [the record of laws and code](../../I97-PRODUCTION-CORRESPONDENCE.md) and [the comparison with the models](../../../../verification/production-97/README.md) rely on. From 2026-12-25, with the game's code of `9588278` and the tests of #97, on a 4-core x86_64 Linux machine with Rust 1.100.1, Bend 2.0.41 and Node 22.24. Every patch is a trial for a disposable copy. None is part of the game.

Which revision each result is from:

- **`177dec5`, which has the last scenes and maps:** the trials, the small check, the wrong models and the native build under [Results](#results). They gave the same as before.
- **`4d13599`, which differs from `177dec5` in documents only:** the trial of [every hit](#every-hit).
- **`c276e8ba`, with the tests of [#422](https://github.com/TrainerX493/BDRPG/pull/422):** all 114 breaks, made again on 2026-12-31 for [#167](https://github.com/TrainerX493/BDRPG/issues/167). [What is different](#the-breaks-again-after-167) from the first run, at `445003e` and `1fd138f`, is below.
- **Before the reviews:** the timings of both searches and of the model.

| File | Shows |
| --- | --- |
| [breaks.json](breaks.json), [breaks.py](breaks.py), [breaks.txt](breaks.txt) | 114 small changes to the game's code, each run alone against all Rust tests of the root workspace: the law it is about, how many tests fail and which. [Made again after #167](#the-breaks-again-after-167). Three fail none: `workshop-reach-5`, `exact-bucket-floor` and `equal-height-not-caught`. By reading, none of the three changes an answer |
| [wrong_models.py](wrong_models.py) | 17 changes to the signed models in a scratch copy, and how many of the models' answers each changes. It gives the numbers in the comparison's page. It doesn't run the game |
| [wider-maps.patch](wider-maps.patch) | 12,443 maps, most with subdivisions that aren't a power of two |
| [edges.patch](edges.patch) | The likely fix for a rounded edge of a Tile Space |
| [one-search.patch](one-search.patch) | On top of that: every map uses the exact search |
| [small-check.patch](small-check.patch) | The experiment's property as a plain Rust test over a small lattice |
| [every-hit.patch](every-hit.patch) | [Every hit](#every-hit) that both searches find in the 3,002 scenes, against a look at every solid. A trial, not part of the suite |
| [timing.patch](timing.patch), [time_model.mjs](time_model.mjs) | Both searches, and the model as JavaScript, on the pinned questions |

## Results

At `177dec5`:

| Trial | Whole suite | Known differences | Wider maps: 53,994 walks |
| --- | --- | --- | --- |
| The game today | 360 pass | Both show | 26 differ: 24 name another solid, 2 refuse a clear step |
| With `edges.patch` | 360 pass | The faraway roof shows | None differ |
| With both patches | 351 pass, 9 fail | Neither shows | None differ |

All 54,451 answers about standing agree in each. The nine tests are seven in `flat_support_trace.rs`, which record what the search with doubles does inside, and two in `graded_seams.rs`, which expect its rounding far out. The suite has the 2,001 maps, and the known differences are the last two, so with both patches all 2,003 agree. In the first runs `compile_cost 128` took 0.049 to 0.052 s today and 0.103 to 0.114 s with both patches (median of 11, three times), with 28 and 45 MB for the whole program. The runs at `177dec5` took 0.044 to 0.061 s and 0.094 to 0.126 s. The trial still builds both indexes.

**Wrong models.** The answers of each of the 17 also took the place of the pinned ones, one change at a time, and the tests that read them ran. All failed: scenes and maps for the eight changes to the contact model, plans for five of the others, headings for the last four. The 590 maps that name another solid with the distance always 0 differ in the fourth number of an answer.

**Native build.** [contact.bend](../../../../verification/production-97/contact.bend), [connection_parity.bend](../../../../verification/connection_parity.bend) and [headings.bend](../../../../verification/production-97/headings.bend), built with `-o` and clang 18, gave the four pinned files byte for byte: 3,002 scenes, 2,003 maps, 2,000 plans and 16 heading rows. So did Bend's evaluator.

[Reviews R1 and R1b](../../I97-PRODUCTION-CORRESPONDENCE.md#8-reviews) tried 45 and 22 more changes to the game. Six that alter an answer failed no test. Two scenes and a map made by hand now catch all six. Four are in the list: `repeat-ignores-top`, `last-millionth-ignored`, `first-millionth-is-start` and `thin-surface-1mm`. The other two ignore an even smaller last part of a leg, in one search each. One more of R1b's fails no test: the exact search ignores a solid that differs from an earlier one only in its denominator. By reading, that changes no answer that can occur.

`small-check.patch` asks 435,456 questions about legs and points. The low side is always below the high side, and the leg is always looked at whole. It accepts the game's function and reaches every case that the experiment lists. With the changes of `breaks.json` it rejects `exact-touch-hits`, `exact-distance-zero`, `exact-entry-never-moves`, `exact-entry-from-wrong-end`, `exact-z-skipped`, `exact-denominator-lost` and `exact-never`. It accepts `exact-way-out-ignored`, `exact-graze-hits` and `exact-part-ignored`, which change nothing for a whole leg along one axis, and the three axes in another order. It also accepts `exact-rounded` and `exact-64-bit`, which need larger numbers. If the low side may also equal the high side along the leg (`(l..=4)` in place of `(l + 1..=4)`), it still accepts the game's function, but rejects `exact-way-out-ignored` and `exact-graze-hits`. That is why the plan states the assumption.

## The breaks again, after #167

As in the first run, 111 of the 114 fail at least one test, and the same three fail none. Since then other pull requests had moved the code of nine breaks, so their lines in `breaks.json` are new and what they change is the same. Two could not be made any more, and each has another in its place:

| Before | Now | Why |
| --- | --- | --- |
| `exterior-ignores-faces`: an exterior wall also where there is a wall or door already. 8 tests failed | `auto-wall-adds-a-wall-on-compile`: a wall that nobody painted, on each outer side of a map with Auto Wall on. 4 tests fail: the maps, the same with finer subdivisions, the plans, and `unified_boundaries_are_the_only_wall_solids_in_canonical_edge_order` | Since #167, `compile` makes no walls |
| `side-transfer-unlimited`: a side landing without a height limit. 5 tests failed | `side-transfer-limited`: one with the old limit. 15 tests fail | [#360](https://github.com/TrainerX493/BDRPG/pull/360) took the limit out, so that a ramp never closes a step |

`blocked-still-moves` fails 30 tests and not 31. Three of the 31 were gone or had other names before #167, and others came. No other break fails fewer tests than in the first run. Together they fail 2,010 in place of 1,348.

## Every hit

Later on 2026-12-25 both points below became [a test of the suite](../2026-12-25-i162-every-hit/README.md). This section is as it was before that, and its patch applies at `4d13599`.

[FC-SET1](../../../../verification/first-contact-visit-order-162/laws/FC-SET1.md) says that two lists with the same hits lead to the same choice. A hit is a distance and a place in the order. To say with it that the game's index names the same first contact as a look at every solid, two things have to hold:

1. **The index finds every hit.** It finds the same hits as a look at every solid that is left after repeated ones are dropped, each with the same distance and the same place in that shorter list. This is open. In the suite, only four older tests look at every hit, for a few walks on small maps, in the search with doubles.
2. **Dropping repeated solids doesn't change the first contact.** This is from reading the code. Both searches, [the one with doubles](https://github.com/TrainerX493/BDRPG/blob/9588278402e7468304c0bb69958fd0fbc0964b46/src/navigation/collision.rs#L99-L106) and [the exact one](https://github.com/TrainerX493/BDRPG/blob/9588278402e7468304c0bb69958fd0fbc0964b46/src/navigation/exact.rs#L369-L371), drop a solid that is identical to an earlier one once both are grown by the body. It has the same distance and a later place, so it would lose the tie. The solids that are left keep their order.

`every-hit.patch` tries the first on the scenes. It comes from review R2b and isn't part of the suite. At `4d13599` it compared every hit on 48,091 legs, standing bodies included:

| Compared with a look at | Legs that differ, doubles | Legs that differ, exact |
| --- | --- | --- |
| Every solid that is left, by its place in the shorter list | 0 | 0 |
| Every solid of the scene, repeated ones too | 2,442 | 2,442 |

On those 2,442 legs the body meets a repeated solid. Counted separately: on 36,507 of the 48,091 legs the searches use the index, and on the others they look at every solid themselves. The trial does notice missing hits. When the search with doubles skips later solids once one is met at the start, 4,177 legs differ. No Rust test of the root workspace fails then, because no answer changes.

This is a sample, without authored maps or ramps. It proves nothing about FC-SET1 for the game.

## Again

From the root of a disposable copy, with this folder in `$here` and Bend's program in `$BEND`:

```sh
python3 -I $here/breaks.py $here/breaks.json results.txt        # an hour
git apply $here/small-check.patch && cargo test --locked --lib dry_run
git apply $here/timing.patch && cargo test --locked --release --lib -- --ignored --nocapture time_both

# in a fresh copy, because it clashes with timing.patch
git apply $here/every-hit.patch && cargo test --locked --lib r2b_every_hit -- --nocapture

git apply $here/wider-maps.patch                               # then again with edges.patch and one-search.patch
cargo test --locked --test bend_models wider_maps_write -- --ignored
mkdir target/tmp/wide && split -C 10000 -a 3 target/tmp/wide.txt target/tmp/wide/
$BEND verification/production-97/contact.bend target/tmp/wide/* > target/tmp/wide-answers.txt
cargo test --locked --test bend_models wider_maps_check -- --ignored --nocapture
```

For the model's timings, make the questions as in [the comparison's page](../../../../verification/production-97/README.md#making-the-answers-again), then:

```sh
$BEND verification/production-97/contact.bend -o contact.c      # clang 18: -O2 -lm -lpthread
$BEND verification/wall-grazing-162/model/approved_contact/contact.bend -o model.mjs
node $here/time_model.mjs model.mjs target/tmp/scenes.txt verification/production-97/scenes.txt
```
