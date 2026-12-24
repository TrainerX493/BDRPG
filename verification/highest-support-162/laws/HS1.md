# HS1: the body rests on the highest floor under it

**Signed by the owner on 2026-12-23** ([comment](https://github.com/TrainerX493/BDRPG/pull/349#issuecomment-8015357889)), for the Bend model.

## In plain words

Look at one straight walk from the side. The floor is a list of straight pieces, each flat, rising or falling. The body is a flat-bottomed box that covers everything from its back edge to its front edge, both included.

1. **Highest floor.** For every list of pieces, every position and every body width, the height the model computes is the height of some place under the body, and no place under the body is higher. When there is no floor under the body, it says so instead of giving a height.
2. **Only one answer.** For any one position and width, that description fits exactly one answer, a height or "no floor".

On the run in [ARCHITECTURE](../../../docs/ARCHITECTURE.md), walking up, with the default 500 mm body:

| At the center of | Floor there | Highest floor under the body, and so the body's height |
| --- | --- | --- |
| the first Tile Space | 0 mm | 18.75 mm, under its front edge |
| the second | 150 mm | 168.75 mm, under its front edge |
| the third | 300 mm | 300 mm, flat from there on |

## Exact statements

From [statements.bend](../statements.bend), with every definition they use in that file and [subject.bend](../subject.bend):

```python
law body_rests_on_highest_floor:
  for patches: List<&2, S.Patch>
  for back: Nat
  for width: Nat
  Highest(patches, back, width, S.body_base(patches, back, width))

law highest_floor_is_unique:
  for patches: List<&2, S.Patch>
  for back: Nat
  for width: Nat
  for a: Maybe<&2, Nat>
  for b: Maybe<&2, Nat>
  for first: Highest(patches, back, width, a)
  for second: Highest(patches, back, width, b)
  {a == b : Maybe<&2, Nat>}
```

The signature covers exactly these files:

| File | SHA-256 |
| --- | --- |
| `statements.bend` | `b41f26d06c0756e59116de5f313312d91a4cc3074bf7465f417a421c72da9a3e` |
| `subject.bend` | `ac5f12737b9bccb926316371473c5e73a73e3f3dcf99b69478c7e6f5d78ce353` |
| Bend 2.0.41 `base.bend` | `bf00428ba6320fc92de5db11d2c2efd59ebbea8716b0ff8406b19e6f0a97676a` |

The checker itself, `bend` and `bendtt.lean`, is pinned in the [toolchain lock](../../toolchains/bend-2.0.41/README.md).

## What the words mean

- **Whole units.** Positions and heights are natural numbers in one shared length unit and one shared height unit. The laws speak about whole-unit places. Any one layout fits, with negative positions, negative heights or fractions, by measuring from a low enough corner and choosing small enough units. Every end of a piece and both edges of the body are then whole-unit places, and a piece is straight between its ends. So nothing in between is higher than the highest whole-unit place, and if no whole-unit place is under the body, no place is. These are arguments, not part of the proof.
- **Edges count.** A body that only touches the edge of a floor is still held up by it. So at the exact spot where it meets a step, the answer is already the upper floor. Going up, the game's vertical lift there runs between the heights just before and at that spot. Going down, it runs between the heights at and just after it.
- **`body_base`** follows how the game builds a walk that touches a ramp (`support_piece` and `upper_envelope` in `src/navigation/profile.rs`): the front edge sets the height on a rising piece, the back edge on a falling one, a piece's high end counts until the body has left it, and the highest candidate wins. `Highest` is written separately and mentions none of that. Where no ramp is involved, the game uses a simpler route (`walk_route` in `src/navigation/grade.rs`).

## What it leaves out

- **The Rust code.** This is about the Bend model. The normal test suite compares the game with the model's answers on [1,000 generated walks](../README.md#the-model-and-the-game), which is not a proof.
- **How much of it the game uses.** The game walks between two Tile Spaces that touch, so there it is at most four pieces and always some floor. Longer runs, gaps and "no floor" go beyond the game. Standing still uses a formula of its own, compared at the same time.
- **The walk itself.** It gives the height at each position. It doesn't describe the route between positions, such as where the vertical lifts go.
- **Which pieces there are.** It takes the pieces as given. It doesn't cover how Smooth uphill choices turn into ramps, or which stacked floor counts.
- **Ramps across the walk.** One of those raises the whole piece by a constant, which has to be put into its height first.
- **Whether the walk is allowed.** Walls, roofs, headroom, the step allowance, doors and runtime permission are separate.
