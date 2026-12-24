# Highest floor under the body (#162)

**Unsigned.** A Bend proof that a model of how BDRPG sets the body's height on flat floors, steps and ramps always gives the highest floor under the body. It proves nothing about the Rust code. [HS1](laws/HS1.md) has the exact statements, what they mean and what they leave out. They need the owner's signature before anyone calls them approved laws.

This extends the ideas of the signed coplanar support proof ([R7](../coplanar-162/README.md)) to sloped and stepped floors, in one direction of travel. It changes no signed law, and it isn't built on one.

| File | Holds |
| --- | --- |
| [subject.bend](subject.bend) | The model of the height calculation |
| [statements.bend](statements.bend) | What "highest floor under the body" means, and the two laws |
| [order.bend](order.bend) | Facts about whole numbers |
| [pieces.bend](pieces.bend), [cases.bend](cases.bend) | One piece of floor |
| [proof.bend](proof.bend) | Lists of pieces, and the proofs of both laws |
| [examples.bend](examples.bend) | Hand-worked cases: a ramp run both ways, a 750 mm step, a gap. Also three wrong answers the meaning rejects: the authored center height, a floating body and no support |

## Checks

With the pinned [Bend 2.0.41 and Lean 4.34.0](../toolchains/bend-2.0.41/README.md), on Linux x86_64. The downloaded tool files and the built kernel match that lock, and [#311's](../ordinary-step-headroom-162/README.md) recorded book came out byte for byte.

| Entry | `--verdict` | Emitted book | Kernel run on the book |
| --- | --- | --- | --- |
| `proof.bend` | ALL PROOFS CHECK | `3db603d10a6a69de66d69af7b6a938f595b99e0b3c8c2f321093ab8f4830a9ee` | ALL PROOFS CHECK |
| `examples.bend` | ALL PROOFS CHECK | `24dc0d92474b63ec8b3b06e51c2fb157ab1ce45ef209596090d2e01231348ccf` | ALL PROOFS CHECK |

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

`SOURCES.sha256` pins the sources. The normal suite neither checks these hashes nor replays Bend.

## Reviews

| Round | Reviewed | Verdict |
| --- | --- | --- |
| R1 | `ff3ec5a0` | [PASS WITH FOLLOW-UPS](https://github.com/TrainerX493/BDRPG/pull/349#issuecomment-8014271571): one Medium, a README sentence that claimed the proof is about BDRPG and not a model of it. Six Low on wording and evidence. No change to the statements, the model or the proof. |
| R1b | `61144969` | [PASS](https://github.com/TrainerX493/BDRPG/pull/349#issuecomment-8014361825): R1 corrected. Three wording suggestions, all taken. |
