# PM1: height and blocked ways on a painted map

**Proposed. Not signed.** This is a draft for the owner to read, for the Bend model. Nothing here has been approved.

## In plain words

A painted map is a set of tiles with a height each, the walls between them, and the Smooth uphill choice on each tile. The player is a square body on that map, standing at a tile's center or on the way between two joined tiles.

1. **Height.** The player always stands on the highest floor under them: some painted floor under the body is that high, and none is higher. Off the painted tiles and the ways between joined ones, the answer is "nowhere". A blocked way still has heights. No other answer fits.
2. **Blocked ways.** Beside a ramp, the way between two joined tiles is blocked exactly when a step on it is higher than the step limit. A step between two tiles that no ramp touches has no limit beyond the 0.7 that joins them.

Both hold for every painted map, tile size, step limit and body width, with one condition: the body is narrower than a tile. The game refuses any other size, and [the examples](../examples.bend) show both laws false for a body as wide as a tile.

**The step limit isn't the 0.7.** Two neighboring tiles with no wall between them are joined when they are at most 0.7 apart. The step limit is a second, smaller number: the map's 250 mm, which is 0.1 of elevation at the default sizes. It counts only beside a ramp, which means on every way to or from a tile that a ramp touches, straight on as well as sideways. So a ramp can close a way that was open:

| Three tiles in a row, at default sizes | From the second tile to the third |
| --- | --- |
| 0, 0.1, 0.5, with no ramp | open: a step of 0.4 |
| 0, 0.1, 0.5, with Smooth uphill on the first only | blocked, in both directions: the ramp touches the second tile, and 0.4 is over 0.1 |
| 0, 0.1, 0.2, with Smooth uphill on the first only | open: the step is exactly 0.1 |

The ramp itself has no step.

**The step is measured at the body, not from the painted heights.** A ramp going up across the way lifts the body. So from a tile at 0 sideways onto a tile at 0.1, where a ramp starts up to 0.2, the step is 281.25 mm. That way is blocked in both directions, though the tiles are only 0.1 apart.

The game does the same on these four maps.

## The ramp rule you would be agreeing to

The laws take this rule as given. The proof shows what follows from it, not that it's a good rule. The laws hold for any values of the numbers, so signing doesn't settle that 0.7, 250 mm or one tile's width is right.

- **When a tile asks for a ramp.** Its own Smooth uphill is on, and exactly one of its four neighbors is a way up: higher, by at most 0.7, with no wall between. Neighbors that are level, lower, more than 0.7 higher or behind a wall don't count.
- **Two ways up mean that it doesn't ask**, even when one of them would be too steep for a ramp.
- **How steep.** The rise is at most one tile's width. At the default sizes 0.7 is 1,750 mm and a tile is 2,000 mm, so that never stops a ramp.
- **Crossing ramps.** If ramps are asked for both east to west and north to south at one tile, every ramp that touches that tile is left out. A ramp that is left out still counts at its other end, so it can take out more ramps there.
- **Where a ramp is left out**, the floor stays flat and the player takes a plain step, up to 0.7. If another ramp touches either tile, the step limit counts there.

## Examples

On the run in [ARCHITECTURE](../../../docs/ARCHITECTURE.md), with 2,000 mm tiles at 0, 150 and 300 mm and the default 500 mm body:

| Standing at the center of | Painted height | Highest floor under the body, and so the player's height |
| --- | --- | --- |
| the first tile | 0 mm | 18.75 mm, under the front edge on the ramp |
| the second | 150 mm | 168.75 mm, under the front edge |
| the third | 300 mm | 300 mm, the top of the ramp |

And for a blocked way: two tiles are both painted at height 0, and a ramp goes up from the second one, across the way. It lifts the body as soon as the body touches it. If that lift is more than the step limit, the way is blocked in both directions. If it is exactly the limit, the way is open.

## Exact statements

From [statements.bend](../statements.bend). `P` is [map.bend](../map.bend) and `M` is the model, [subject.bend](../subject.bend).

```python
def Exactly(a: Type, b: Type) -> Type:
  Pair(a -> b, b -> a)

law player_stands_on_the_highest_floor:
  for plan: P.Plan
  for s: P.Spot
  for place: P.Place
  for half: Nat
  for body: Nat
  for fits: AtMost(1n+body, half)
  for answer: Maybe<&2, Nat>
  Exactly({M.player(plan, s, place, half, body) == answer : Maybe<&2, Nat>},
    Stands(plan, s, place, half, body, answer))

law way_is_blocked_by_a_high_step:
  for plan: P.Plan
  for s: P.Spot
  for ahead: P.Side
  for half: Nat
  for body: Nat
  for fits: AtMost(1n+body, half)
  for step: Nat
  Exactly({M.blocked(plan, s, ahead, half, body, step) == True{} : Bool},
    Blocked(plan, s, ahead, half, body, step))
```

A signature would cover exactly these files:

| File | SHA-256 | Holds |
| --- | --- | --- |
| [statements.bend](../statements.bend) | `0481f0eee9505da61203ae40016afb59f810dc75db723f5b5632e5b7917930a8` | The meaning, and the two laws |
| [map.bend](../map.bend) | `2ca937539cb13d59e1162cf764d5906b1cbac28a7312652cfd356fd618a88333` | What a painted map is |
| [subject.bend](../subject.bend) | `7e5ed6ca0ffe87bdf857423854136e264f6e0ea88abd02a6c41d710594892bfd` | The model |
| HS1's [subject.bend](../../highest-support-162/subject.bend), unchanged | `ac5f12737b9bccb926316371473c5e73a73e3f3dcf99b69478c7e6f5d78ce353` | The part of the model that HS1 signed |
| Bend 2.0.41 `base.bend` | `bf00428ba6320fc92de5db11d2c2efd59ebbea8716b0ff8406b19e6f0a97676a` | Numbers and lists |

The checker itself, `bend` and `bendtt.lean`, is pinned in the [toolchain lock](../../toolchains/bend-2.0.41/README.md).

## What the words mean

These are the definitions in `statements.bend`, in order. They mention no straight pieces, no candidates and no lists of ramps.

- **Joined** (`joined`). Both tiles are painted, no wall is between them, and neither is more than `reach` higher than the other. In the game `reach` is 0.7.
- **Ramp** (`asks`, `wanted`, `crossed`, `ramp`). A tile with Smooth uphill asks for a ramp when exactly one joined neighbor is higher, and the rise is no more than one tile's width (`steep`). If ramps are asked for along both axes of one tile, they would cross there, and every ramp that touches that tile is left out. This is the rule in ARCHITECTURE, looked up from the four sides of a tile.
- **Painted floor** (`toward`, `line`, `floor`). A ramp runs straight from one tile's center to the next one's, at the same height all the way across. Every other floor is flat.
- **Under the player** (`Under`). Any place on any painted tile of the map that is inside the body's square or on its edge. The definition doesn't say that only two tiles can matter. The proof shows it.
- **Highest floor** (`Highest`). Some place under the player is that high, and no place under the player is higher.
- **Nowhere** (`there`, `Stands`). The player can be at the center of a painted tile, and anywhere from there to the center of a joined neighbor. Anywhere else the only right answer is `None`.
- **A step on the way** (`touches`, `StepAt`, `HighStep`). Somewhere on the way, only an edge of the body is on a tile: the player has just come to it, or is just leaving it. There that tile is higher, by more than `step`, than all other floor under the player.
- **Blocked** (`Blocked`). The two tiles are joined, a ramp is on at least one of them, and there is such a step.

**Edges count**, as in HS1. A body that only touches the edge of a floor is held up by it. So at the exact spot where it meets a step, the answer is already the upper floor.

**Whole units.** Everything is a natural number. That loses nothing for a painted map, by this argument, which isn't part of the proof:

- Only differences matter, so measure heights from the lowest tile, and count columns and rows from a corner outside the map. That leaves no negative numbers.
- The laws hold for every unit. Choose steps so small that half a tile, half the body and the place asked about are whole, and height units so small that the heights and limits are whole. All of these are fractions in the game, so such units exist.
- Then the floor under the body is made of straight parts whose corners are whole places. The highest and lowest floor of a straight part is at a corner, so nothing in between is higher or lower.
- An edge of the body meets an edge of a tile only at a whole step, so no step on the way falls in between.
- Half a tile is `half` steps, and the body reaches `body` steps to each side. Heights on a slope are given times `half + half`, a whole tile, because a slope divides by that.

## What the meaning and the model share

- **`map.bend`:** which tiles are painted, how high and with which choice, which walls there are, and which spot is next on a side. The laws take these as given. A mistake there would be in both, and the proof can miss it. It still passes, for example, if every wall is ignored. The examples and [the comparison with the game](../README.md#the-model-and-the-game) can catch it.
- **The numbers** `reach`, `steep`, `step`, `half` and `body`. The laws hold for all of them. They don't say that the game uses 0.7 or 250 mm.
- **Nothing else.** Joined tiles, ramps, slopes, the body's square and steps are written twice, in different ways. The model goes the way the Rust code does: it lists the ways up, makes a list of ramps, strikes out the crossing ones, turns tiles into straight pieces, takes the highest candidate of the front and back edge (that is HS1's signed model), adds a fixed lift for a ramp across the way, and compares heights at the two places where a floor comes or goes. The proof shows that this gives what the meaning says.

Both follow one rule for where ramps go. So the proof shows that the model carries out this rule, not that this is the right rule. That is for the owner to judge.

## What it leaves out

- **The Rust code.** This is about the Bend model. The normal test suite compares the game with the model's answers on [303 generated maps](../README.md#the-model-and-the-game), which is not a proof.
- **Stacked floors.** One floor in each column.
- **Doors, custom surfaces and portals.**
- **Any map with one of those.** The laws are about whole maps, so a single door or stacked floor anywhere means that the map isn't one of these. No sample map with a ramp qualifies: Lantern Abbey and B2F Cistern have doors, and Culvert Crossing has one floor above another. Survey Annex and the small Cardinal map do qualify, but both are flat.
- **Headroom and roofs.** A way can also be blocked for those. The second law is only about steps.
- **The thickness of walls beside the way.** In the game, a body that reaches into a wall beside it is blocked, and can't stand there. A wall on one side is enough. With 2,000 mm tiles and the default 200 mm walls, that is a body over 1,800 mm wide. The laws only ask whether a wall is between two tiles.
- **The route.** It gives the height at each place. It doesn't say what the route between them looks like, such as where the vertical lifts go. A corner between tiles, or any place off the line between two centers, isn't covered.
- **Which floor is named** when a way is blocked.
- **Rounding.** The game works out heights with floating-point numbers. The model is exact.
- **Changing the map.** The laws are about one map that stays as it is.

It builds on [HS1](../../highest-support-162/laws/HS1.md) and uses its proof. It doesn't change or replace it.
