# #162: every hit that the two searches find

Apart from four older tests on a few small maps, the suite compared only the first contact of the game's two collision searches. [`both_searches_find_every_hit`](../../../../src/navigation/collision/bend_model.rs) now compares every hit on the same 3,002 scenes. It replaces the trial that [review R2b](../2026-12-25-i97-correspondence/README.md#every-hit) left behind. From 2026-12-25, at `53a41e1`, on a 4-core x86_64 Linux machine with Rust 1.100.1. What comes after that commit changes documents only.

## What it compares

For each leg of each route, and each standing body, both searches have to find exactly the expected hits: the same distance along the leg, slot and source. The slot is the solid's place among those that are left after repeated ones are dropped. The source here is a made-up name, the solid's place in the scene, so that each solid has its own. The test of the first contact also uses the scene's shared names.

**The expected hits don't come from the game.** The test works them out from the scene in whole numbers, without the game's code. The trial called the game's own contact function for this, so it could not see a mistake there. The first of the expected hits has to be the signed model's pinned answer, for all 21,764 questions. The later ones aren't from the model. In the suite they have only this arithmetic behind them. Outside the suite, the signed model answered for each leg with each solid alone: 262,552 questions, 28,262 contacts, no difference. That idea comes from the [review](#reviews), and [each-solid-alone.patch](each-solid-alone.patch) does it again.

**What the searches found** is written down inside them, by a line that only test builds have. The search with doubles had such lines already, and the exact search got one. The normal build has none of them: its source, with macros expanded and test code left out, is byte for byte the same as on `92a3fdb`.

**The solids that are left** have to be the scene's own, in the same order, without later copies of a box. They are compared by their names, not by their stored corners. So a dropped solid is always a copy of an earlier one that is kept, with the same hits.

**Whether a search used its index:** the search with doubles writes that down where it decides. For the exact search the counts below come from a copy of its condition in the test code, which alone would prove nothing. So the test also reads the order in which that search meets its hits. A look at every solid meets them by slot, each once. On 4,172 legs the order is another one, which only the buckets can give, and the copy says "index" on each of them.

**Distances** are compared in whole units of the scene. The exact search has to give a whole number without a remainder. The search with doubles gives a rounded fraction of the leg: along x and z it has to be the double nearest to the right fraction, and on a vertical leg within 1e-12 of it. FC-SET1 itself asks for equal exact distances, so for that search this is agreement up to this rounding.

## Counts

| | Search with doubles | Exact search |
| --- | --- | --- |
| Legs, standing bodies included | 48,091 | The same, each with three denominators for heights |
| Hits | 25,217 | The same |
| Legs with a hit | 14,492 | The same |
| Legs with more than one | 5,690 | The same |
| Legs where the search uses its index | 36,507 | 36,507 |
| Those with more than one hit | 4,951 | 4,951 |
| Those with a hit on a solid too wide for the buckets | 7,116 | 7,116 |

1,745 solids are repeats. No leg differs. The test asks for more than 40,000 legs, 1,000 repeats and 4,000 legs in each of the last two rows, so it can't pass on empty scenes. It also asks for more than 1,000 legs whose order shows the index of the exact search. It takes about a second in a debug build.

## Breaks

[breaks.json](breaks.json) has 36 small changes to the game's code, 19 in the search with doubles and 17 in the exact one. Each ran alone against all 368 Rust tests of the root workspace. The last two columns say how many fail, and [breaks.txt](breaks.txt) names them, or the first eight where more do.

| Change | Doubles | Exact |
| --- | --- | --- |
| Later solids are skipped once one is met at the start | 1, **only the new one** | 1, **only the new one** |
| The same, inside one bucket | 1, **only the new one** | |
| The same, among the solids too wide for the buckets | 1, **only the new one** | |
| A solid that lies inside an earlier one is dropped, although not identical | 1, **only the new one** | 1, **only the new one** |
| Repeated solids are kept, so later slots are wrong | 2 | 1, **only the new one** |
| A bucket holds at most 10 solids | 7 | 1, **only the new one** |
| The index misses the last millimeter of a solid on each side | 3 | 2 |
| It misses the last 2 mm at the top and bottom | 10 | 2 |
| It misses the last half millimeter | None | None |
| It leaves a solid out of its last row of buckets | 8 | 7 |
| It leaves a tall solid out of the buckets in the middle | 4 | 2 |
| A search doesn't look in its last row of buckets | 15 | 3 |
| Wide solids are skipped | 4 | 2 |
| A look at every solid leaves out the last | 5 | 2 |
| The index is never used, only a look at every solid | | 1, **only the new one** |
| The buckets name the neighboring slot | 19 | 10 |
| Wide solids get the slot before theirs | 4 | 2 |
| Solids that differ only in their top count as identical | 2 | 2 |
| The later of two identical solids is kept | 4 | 7 |
| Distances on vertical legs are a ten-millionth too large | 3 | |

- **Nine fail no other test.** Eight of them change no answer of the game, as far as reading shows. One only never uses the index. The other seven lose or add only hits that can't come first, and matter for [FC-SET1](../../../../verification/first-contact-visit-order-162/laws/FC-SET1.md), which is about all hits. The ninth, a full bucket in the exact search, can change an answer. With a limit of 5 to 9 the test of the first contact notices it too.
- **Two fail no test.** Positions in the scenes are whole half millimeters and heights differ by whole millimeters, so missing half a millimeter loses nothing there. The game can have positions closer together than that, and so small an error in the index would not show.
- **One more, tried in the review and not in the list,** also fails no test: the search with doubles drops a hit in the last thousandth of a leg when it has already met another in the first half. The scenes have no such pair.
- **Every break that the test of the first contact notices here, this one notices too.** That test is still needed for what is done with the hits: which one comes first, and on which leg.

The 38 [earlier breaks](../2026-12-25-i97-correspondence/breaks.json) in the two files ran again too: [earlier-breaks.txt](earlier-breaks.txt). It names only the first eight tests of each, so where it stops short, the new test ran once more alone. It notices 24 of the 38. Of the others, one lets a route with a single point be blocked, and this test looks only at legs and standing bodies. The rest are about choosing between hits or legs, about ramps and parts of a leg, or change nothing in these scenes. `exact-bucket-floor` still fails no test, as before.

The test itself fails when the exact search's test line is taken out, when the arithmetic counts touching as a hit, and when it expects repeated solids to stay.

## Limits

This is a sample. It has no authored maps and no ramps, and at most 11 solids in a scene. Each leg goes along one axis and is looked at whole, so sloped legs and parts of a leg aren't covered. On these scenes the index has the hits that FC-SET1 asks for, with distances compared as above. That doesn't show that it always has them, and it proves nothing about the game's code.

## Reviews

| Round | Reviewed | Verdict |
| --- | --- | --- |
| R1 | `9a651cfe` | [PASS WITH FOLLOW-UPS](https://github.com/TrainerX493/BDRPG/pull/362#issuecomment-8078210688): two Low. The test couldn't tell whether the exact search uses its index, and two sentences here said too much. Two suggestions: a tighter tolerance on vertical legs, and saying where the old trial patch applies. All are taken |
| R2, by Codex | `42fcdb29` | [PASS WITH FOLLOW-UPS](https://github.com/TrainerX493/BDRPG/pull/362#issuecomment-8079254461), from the source and the evidence: two Low about wording. The pages didn't say that the sources are made-up names, or that distances are compared up to rounding and only on whole legs along one axis. Two suggestions: keep the model's check of each solid, and name the break above. All are taken |

## Again

From the root of a disposable copy:

```sh
cargo test --locked --lib both_searches_find_every_hit -- --nocapture
RUSTC_BOOTSTRAP=1 cargo rustc --locked --lib -- -Zunpretty=expanded | sha256sum                       # here and at 92a3fdb
evidence=docs/reviews/evidence
python3 -I $evidence/2026-12-25-i97-correspondence/breaks.py $evidence/2026-12-25-i162-every-hit/breaks.json results.txt   # 10 minutes
```

The model's answer for each solid alone, with Bend 2.0.41 in `$BEND`:

```sh
git apply docs/reviews/evidence/2026-12-25-i162-every-hit/each-solid-alone.patch
cargo test --locked --lib write_each_solid_alone -- --ignored
mkdir target/tmp/alone && split -C 10000 -a 4 target/tmp/alone.txt target/tmp/alone/
$BEND verification/production-97/contact.bend target/tmp/alone/* > target/tmp/alone-answers.txt
cargo test --locked --lib check_each_solid_alone -- --ignored --nocapture
```
