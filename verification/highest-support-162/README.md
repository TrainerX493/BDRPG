# Highest floor under the body (#162)

**Signed by the owner on 2026-12-23** ([comment](https://github.com/TrainerX493/BDRPG/pull/349#issuecomment-8015357889)). A Bend proof that a model of how BDRPG sets the body's height on flat floors, steps and ramps always gives the highest floor under the body. It proves nothing about the Rust code, which is [compared with the model](#the-model-and-the-game) on generated walks instead. [HS1](laws/HS1.md) has the exact statements, what they mean and what they leave out. Changing them, or a definition they use, needs a new signature.

This extends the ideas of the signed coplanar support proof ([R7](../coplanar-162/README.md)) to sloped and stepped floors, in one direction of travel. It changes no signed law, and it isn't built on one.

| File | Holds |
| --- | --- |
| [subject.bend](subject.bend) | The model of the height calculation |
| [statements.bend](statements.bend) | What "highest floor under the body" means, and the two laws |
| [order.bend](order.bend) | Facts about whole numbers |
| [pieces.bend](pieces.bend), [cases.bend](cases.bend) | One piece of floor |
| [proof.bend](proof.bend) | Lists of pieces, and the proofs of both laws |
| [examples.bend](examples.bend) | Hand-worked cases: a ramp run both ways, a 750 mm step, a gap, steep pieces. Also three wrong answers the meaning rejects: the authored center height, a floating body and no support |
| [answers.bend](answers.bend), [walks.txt](walks.txt) | A program that runs the model on 1,000 generated walks, and its answers |

## Checks

With the pinned [Bend 2.0.41 and Lean 4.34.0](../toolchains/bend-2.0.41/README.md), on Linux x86_64. The downloaded tool files and the built kernel match that lock, and [#311's](../ordinary-step-headroom-162/README.md) recorded book came out byte for byte.

| Entry | `--verdict` | Emitted book | Kernel run on the book |
| --- | --- | --- | --- |
| `proof.bend` | ALL PROOFS CHECK | `3db603d10a6a69de66d69af7b6a938f595b99e0b3c8c2f321093ab8f4830a9ee` | ALL PROOFS CHECK |
| `examples.bend` | ALL PROOFS CHECK | `4324cbab5112f3a5ef93326d20a2731f631d15a462717fb79b1ef9b2d6affdcf` | ALL PROOFS CHECK |

There is no `@unsafe` definition, foreign code or `?` placeholder.

Each of these, made alone, is refused by the frontend at the place named. The last three columns give an input where the changed model really is wrong, so the law is false for it, and not only unproved. Pieces are written `low, length, foot, slope`, all rising, and the body is 2 wide.

| Change | Refused at | Input | Its answer | Right answer |
| --- | --- | --- | --- | --- |
| A rising piece measured under the back edge | `one_fits` | `4,8,0,1`, back at 4 | 0 | 2 |
| A floor stops counting when the body still touches its edge | `one_fits` | `0,8,5,0`, back at 8 | no floor | 5 |
| The lower of two candidates wins | `rising_cases` | `0,8,0,0` and `8,8,40,0`, back at 7 | 0 | 40 |
| Only the first piece of floor counts | `scan_fits` | the same | 0 | 40 |
| The model always answers "no floor" | `body_rests_on_highest_floor` | `0,8,0,0`, back at 0 | no floor | 0 |

An example that expects the authored center height is refused at `run_centers`.

Swapping the position and the width inside the first law's proof, in a copy of the emitted book, makes the kernel refuse it.

### Weakened definitions

A law can also be hollowed out by weakening a definition it uses. Each of these changes to `statements.bend`, made alone, is refused at the place named, with the proof unchanged. [Review R2](#reviews) also searched for inputs and found that each makes one of the two laws false, so no other proof could rescue it.

| Definition | Weakened to | Refused at |
| --- | --- | --- |
| `AtMost` | always holds | `zero_le` |
| `surface` | ignores the slope | `rising_front_bound` |
| `On` | always holds | `rising_end_bound` |
| `UnderBody` | drops the back edge | `falling_back_bound` |
| `UnderBody` | never holds | `rising_front_bound` |
| `NoFloor` | always holds | `nothing_above_none` |
| `NothingAbove` | always holds | `nothing_above_none` |
| `Reached` | always holds | `reach_max` |
| `Highest` | drops `NothingAbove` | `add_piece` |
| `Highest` | always holds | `add_piece` |

Changing the meaning and the model together can keep both laws provable. The examples refuse the ones R2 tried: slope ignored, capped at 1 or reversed in both, and `Highest` rewritten to only repeat the model. They can't refuse every such change, so the files are pinned too.

### Pinned files

`tools/verify.sh`, and so every GitHub run, checks the exact hashes of `statements.bend` and `subject.bend` that the signature covers, and through `SOURCES.sha256` every other file here but this page. No file can be added or left out. It doesn't replay Bend.

## The model and the game

[`generated_walks_match_the_bend_model`](../../tests/ordinary_highest_support.rs) runs in the normal suite. It generates 1,000 layouts, turns each into floor pieces, and compares the game's heights with the ones this model gave, at 8,412 places. In 929 of them the two floors join, and 565 of those walks touch a ramp: there it compares both centers, every place where a floor edge or center passes under the body, and up to two more. In the rest it compares standing at both centers. Bodies go up to 1 mm narrower than the widest Tile Space allowed. The model's answers are in `walks.txt`.

- **The Rust changes:** the test fails if a height changes at one of those places. Nine faults, each made alone, all fail it: a rising or falling floor measured under the body's center, a floor lost when the center leaves it, a missed overtake, no raise or a one-sided raise beside a ramp across the walk, a standing height without the ramp, a plain step not turned around going down, and wide bodies treated as 1,598 mm. It compares heights only. The older test beside it covers vertical lifts and whether the walk is allowed.
- **The model changes:** the pinned hashes fail, and `walks.txt` has to be made again. The first four wrong models above change the answers for 150, 346, 879 and 1,000 of the walks, and a slope capped at 1 for 227.

This is agreement on those walks, not a proof about the Rust code. The game only ever walks between two Tile Spaces that touch, so longer runs of pieces, gaps and "no floor" are covered by the proof alone. Which tiles get a ramp is worked out from the authored rule in the test.

To make `walks.txt` again, with the pinned Bend, from the repository root (`split` because Bend runs out of stack on one large file):

```sh
cargo test --locked --test ordinary_highest_support -- --ignored
rm -rf target/tmp/walks && mkdir target/tmp/walks && split -C 10000 -a 3 target/tmp/highest-support-walks.txt target/tmp/walks/
bend verification/highest-support-162/answers.bend target/tmp/walks/* > target/tmp/answers.txt
mv target/tmp/answers.txt verification/highest-support-162/walks.txt
```

Then update its line in `SOURCES.sha256`, and the hash of that file in `tools/verify.sh`.

## Reviews

| Round | Reviewed | Verdict |
| --- | --- | --- |
| R1 | `ff3ec5a0` | [PASS WITH FOLLOW-UPS](https://github.com/TrainerX493/BDRPG/pull/349#issuecomment-8014271571): one Medium, a README sentence that claimed the proof is about BDRPG and not a model of it. Six Low on wording and evidence. No change to the statements, the model or the proof. |
| R1b | `61144969` | [PASS](https://github.com/TrainerX493/BDRPG/pull/349#issuecomment-8014361825): R1 corrected. Three wording suggestions, all taken. |
| R2 | `cb853153` | [Worth signing as is](https://github.com/TrainerX493/BDRPG/pull/349#issuecomment-8015116159), from a fresh reviewer asked to refute HS1. Two Medium outside the law: nothing checked the hashes, and nothing linked the model to the game. Three Low. All fixed. |
| R3 | `55e36276` | [PASS WITH FOLLOW-UPS](https://github.com/TrainerX493/BDRPG/pull/349#issuecomment-8015238006) on those fixes: three Low and four suggestions, all taken. |
