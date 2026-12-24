# HS1: the body rests on the highest floor under it

**Unsigned proposal.** Nothing here is approved until the owner signs it.

## In plain words

Look at one straight walk from the side. The floor is a list of straight pieces, each flat, rising or falling. The body is a flat-bottomed box that covers everything from its back edge to its front edge, both included.

1. **Highest floor.** For every list of pieces, every position and every body width, the height the model computes is the height of some place under the body, and no place under the body is higher. When there is no floor under the body, it says so instead of giving a height.
2. **Only one answer.** That description fits exactly one height, so no other answer can satisfy it.

On the run in [ARCHITECTURE](../../../docs/ARCHITECTURE.md), with centers at 0, 150 and 300 mm, this gives 168.75 mm at the middle center for the default 500 mm body.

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

A signature covers exactly these files:

| File | SHA-256 |
| --- | --- |
| `statements.bend` | `b41f26d06c0756e59116de5f313312d91a4cc3074bf7465f417a421c72da9a3e` |
| `subject.bend` | `ac5f12737b9bccb926316371473c5e73a73e3f3dcf99b69478c7e6f5d78ce353` |
| Bend 2.0.41 `base.bend` | `bf00428ba6320fc92de5db11d2c2efd59ebbea8716b0ff8406b19e6f0a97676a` |

## What the words mean

- **Whole units.** Positions and heights are natural numbers in one shared length unit and one shared height unit. Any one layout with fractions fits by choosing small enough units. That scaling is an argument, not part of the proof.
- **Edges count.** A body that only touches the edge of a floor is still held up by it. So at the exact spot where it meets a step, the answer is already the upper floor. The game's vertical lift there runs between the heights just before and at that spot.
- **`body_base`** follows how the game builds its route (`support_piece` and `upper_envelope` in `src/navigation/profile.rs`): the front edge sets the height on a rising piece, the back edge on a falling one, a piece's high end counts until the body has left it, and the highest candidate wins. `Highest` is written separately and mentions none of that.

## What it leaves out

- **The Rust code.** This is about the Bend model. The [generated comparison](https://github.com/TrainerX493/BDRPG/pull/347) tests the Rust kernel against the same rule, and is not a proof.
- **Which pieces there are.** It takes the pieces as given. It doesn't cover how Smooth uphill choices turn into ramps, or which stacked floor counts.
- **Ramps across the walk.** One of those raises the whole piece by a constant, which has to be put into its height first.
- **Whether the walk is allowed.** Walls, roofs, headroom, the step allowance, doors and runtime permission are separate.
