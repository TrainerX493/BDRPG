# PM1: height, open ways and step size on a painted map

**Proposed. Not signed.** This is a draft for the owner to read, for the Bend model. Nothing here has been approved.

## In plain words

A painted map is a set of tiles with a height each, the walls between them, the finish painted between two tiles (Step, Ramp or none), and the older Smooth uphill choice on each tile. The player is a square body on that map, standing at a tile's center or on the way between two joined tiles. Two neighboring tiles are **joined** when no wall is between them and they are at most 0.7 apart. An opening counts as no wall.

1. **Height.** The player always stands on the highest floor under them: some painted floor under the body is that high, and none is higher. Off the painted tiles and the ways between joined ones, the answer is "nowhere". No other answer fits.
2. **Open ways.** The way between two joined tiles is always open, and the way between two tiles that aren't joined never is. So in the model only a wall or a difference of more than 0.7 closes a way. No choice of Step or Ramp does, on these two tiles or on any others, and there is no other limit on a step. That is what this law adds. It also says that on an open way no floor is ever inside the player's space, at any place or during any lift. **That half follows from law 1 with one floor in each column:** nothing is above the highest floor, and during a lift the higher floor only touches the body's edge. It doesn't vouch for the game's own check for contact.
3. **Step size.** Where the body comes to a higher tile or leaves one, it goes straight up or down at once. Such a lift is never higher than 0.7 and a share of one more 0.7 (or of a tile's width, if that is less). The share is the body's width divided by the tile's, a quarter at the default sizes: 1,750 mm + 437.5 mm = **2,187.5 mm**. If neither tile has a ramp, a lift is exactly the difference between the two tiles.

All three hold for every painted map, tile size, body width and body height, with one condition: the body is narrower than a tile. The game refuses any other size, and [the examples](../examples.bend) show why it's needed.

**The highest lift is real.** It is higher than the player, who is 1,800 mm tall at the default sizes. It takes a full step of 0.7 onto a tile where ramps go on up around a corner, 0.7 each. The examples show it. By the laws the way is open then too, and no lift is ever higher.

**There is no other limit on a step.** The map's own step size, 250 mm by default, is saved but doesn't matter for walking, beside a ramp or not. PM1 has no such number.

## The ramp rule you would be agreeing to

The laws take this rule as given. The proof shows what follows from it, not that it's a good rule. The laws hold for any values of the numbers, so signing doesn't settle that 0.7 or one tile's width is right.

**Where a finish is painted between two tiles**, it decides:

- **Ramp** makes a ramp if the two are joined, at different heights, and the rise is at most one tile's width. At the default sizes 0.7 is 1,750 mm and a tile is 2,000 mm, so the width never stops a ramp. Otherwise the finish does nothing: between two level tiles, through a wall, or more than 0.7 apart.
- **Step** makes none.
- Ramps from paint may turn, meet and cross. Nothing takes them out.

**Where none is painted**, the older rule holds. The editor no longer sets the Smooth uphill choice that this rule needs. The Inspector's box of that name now paints finishes. The choice comes only from older maps, the sample maps and copies of their tiles, so on a newly painted map this rule never makes a ramp:

- **When a tile asks for a ramp.** Its own Smooth uphill is on, and exactly one of its four neighbors is a way up: joined and higher. A neighbor counts even if a finish is painted there. Neighbors that are level, lower, more than 0.7 higher or behind a wall don't count.
- **Two ways up mean that it doesn't ask**, even when one of them would be too steep for a ramp. The rise is at most one tile's width here too.
- **Crossing ramps.** If ramps are asked for both east to west and north to south at one tile, every ramp from this older rule that touches that tile is left out. A ramp that is left out still counts at its other end, so it can take out more ramps there. So does one that a finish is painted over. So painting over one of two crossing ramps doesn't bring the other one back.

**What the floor looks like:**

- A ramp runs straight from one tile's center to the next one's. Halfway, at the edge between the two tiles, it is halfway up. A side without a ramp stays level.
- Each tile is eight flat triangles, from its center to the middle of a side and on to a corner. On a flat tile and on a straight ramp they lie in line, so you don't see them.
- A corner is halfway between the lowest and the highest tile center that ramps join around it. Up to four tiles meet there. Only those that ramps lead to around that corner count, and each such group has its own height.

## Examples

All at the default sizes: 2,000 mm tiles, a 500 mm wide body, and 0.1 is 250 mm. [examples.bend](../examples.bend) checks each number.

**Height.** On the run in [ARCHITECTURE](../../../docs/ARCHITECTURE.md), with tiles at 0, 150 and 300 mm and ramps between them:

| Standing at the center of | Painted height | Highest floor under the body, and so the player's height |
| --- | --- | --- |
| the first tile | 0 mm | 18.75 mm, under the front edge on the ramp |
| the second | 150 mm | 168.75 mm, under the front edge |
| the third | 300 mm | 300 mm, the top of the ramp |

Where ramps turn: a tile at 0 has one ramp up to 400 mm in the east and one up to 800 mm in the south. The corner between them is at 400 mm, halfway between the lowest and the highest of the three tiles. The player at the center of the lowest one is at 100 mm, because the body reaches 250 mm toward that corner both ways.

**Open ways.** Three tiles in a row at 0, 0.1 and 0.5, with a ramp from the first to the second. The step of 0.4 from the second to the third is open in both directions, as it is without the ramp.

**Step size.**

| The way | The lift |
| --- | --- |
| From 0 onto 750 mm, no ramps | 750 mm |
| From 0 onto 250 mm, where a ramp goes up to 500 mm across the way | 281.25 mm: the body also touches the ramp |
| From 0 onto 0.7, where ramps go on up to 1.4 and 2.1 around the corner | 2,187.5 mm, the most there can be |
| The same without the last ramp | 1,968.75 mm |

All of them are open in both directions. The game does the same on maps like these.

## Exact statements

From [statements.bend](../statements.bend). `P` is [map.bend](../map.bend) and `M` is the model, [subject.bend](../subject.bend).

```python
def Exactly(a: Type, b: Type) -> Type:
  Pair(a -> b, b -> a)

# `fits` in every law: the body is narrower than a tile.

# 1. Height. The model's answer is the right one, and the only right one.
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

# 2. Open ways. The model finds a way open exactly when the two tiles are joined, whatever is
# painted anywhere. And on such a way no floor is ever in the way.
law joined_ways_are_open:
  for plan: P.Plan
  for s: P.Spot
  for ahead: P.Side
  for half: Nat
  for body: Nat
  for fits: AtMost(1n+body, half)
  for tall: Nat
  Pair(Exactly({M.open(plan, s, ahead, half, body, tall) == True{} : Bool}, {joined(plan, s, ahead) == True{} : Bool}),
    {joined(plan, s, ahead) == True{} : Bool} -> Clear(plan, s, ahead, half, body, tall))

# 3. Step size. The model's lifts are the right ones. None is higher than `Low` says, and with
# no ramp on either tile a lift is just the difference in height.
law lifts_are_low:
  for plan: P.Plan
  for s: P.Spot
  for ahead: P.Side
  for gone: Nat
  for half: Nat
  for body: Nat
  for fits: AtMost(1n+body, half)
  for lift: P.Lift
  Pair(Exactly({M.lift(plan, s, ahead, gone, half, body) == Some{lift} : Maybe<&2, P.Lift>},
      LiftAt(plan, s, ahead, gone, half, body, lift)),
    LiftAt(plan, s, ahead, gone, half, body, lift) ->
      Pair(Low(plan, half, body, lift),
        {on_ramp(plan, s) || on_ramp(plan, P.next(s, ahead)) == False{} : Bool} -> Plain(plan, s, ahead, half, lift)))
```

Here `Low` and `Plain` are:

```python
# The lift is at most `reach`, and a share of `reach` more, or of `steep` if that is less. The
# share is the body's width, `body + body`, over a tile's width, `half + half`. All of it is
# times a tile's width here, like every height.
def Low(plan: P.Plan, +half: Nat, +body: Nat, lift: P.Lift) -> Type:
  P.Plan{_, _, _, +reach, +steep} = plan
  P.Lift{low, high} = lift
  AtMost(high, (low + reach * (half + half) + Nat.min(reach, steep) * (body + body) : Nat))

# From the height of the lower tile to the height of the higher one.
def Plain(+plan: P.Plan, +s: P.Spot, +ahead: P.Side, +half: Nat, lift: P.Lift) -> Type:
  P.Lift{low, high} = lift
  +h = P.height(plan, s)
  +k = P.height(plan, P.next(s, ahead))
  Pair({low == (Nat.min(h, k) * (half + half) : Nat) : Nat}, {high == (Nat.max(h, k) * (half + half) : Nat) : Nat})
```

A signature would cover exactly these files:

| File | SHA-256 | Holds |
| --- | --- | --- |
| [statements.bend](../statements.bend) | `f49e08472f465ada92222cf85e8f60ffb4456754c7bb3c3dfc09b468b850410a` | The meaning, and the three laws |
| [map.bend](../map.bend) | `b6d32ac76931fa678cda25f3c27142c67cf4561f0213b9e432e6cf0b3b16c364` | What a painted map is |
| [subject.bend](../subject.bend) | `8fb4b197dd8f8980efa3f97ddda1f1015bfc5c979d18ed7775c5b0f7ac2a0574` | The model |
| HS1's [subject.bend](../../highest-support-162/subject.bend), unchanged | `ac5f12737b9bccb926316371473c5e73a73e3f3dcf99b69478c7e6f5d78ce353` | The part of the model that HS1 signed |
| Bend 2.0.41 `base.bend` | `bf00428ba6320fc92de5db11d2c2efd59ebbea8716b0ff8406b19e6f0a97676a` | Numbers and lists |

The checker itself, `bend` and `bendtt.lean`, is pinned in the [toolchain lock](../../toolchains/bend-2.0.41/README.md).

## What the words mean

These are the definitions in `statements.bend`, in order. They mention no straight pieces, no candidates and no lists of ramps.

- **Joined** (`joined`). Both tiles are painted, no wall is between them, and neither is more than `reach` higher than the other. In the game `reach` is 0.7. The map here has no openings, because the game walks through one as if nothing were there. If a step has an opening on one floor and a wall on the other, the wall counts.
- **Ramps from Smooth uphill** (`uphill`, `asks`, `wanted`, `crossed`, `smoothed`). The older rule above, looked up from the four sides of a tile. `steep` is the most a ramp can rise, one tile's width in the game.
- **Ramp** (`slopes`, `chosen`, `ramp`). The painted finish decides, or else the older rule does.
- **Painted floor** (`toward`, `leads_beside`, `leads_across`, `lowest`, `highest`, `triangle`, `floor`). The eight triangles above. `lowest` and `highest` look at the three other tiles around a corner and count each one that ramps lead to, one way around or the other.
- **Under the player** (`Near`, `Under`). Any place on any painted tile of the map that is inside the body's square or on its edge. The definition doesn't say that only two tiles can matter. The proof shows it.
- **Highest floor** (`Highest`). Some place under the player is that high, and no place under the player is higher.
- **Nowhere** (`there`, `Stands`). The player can be at the center of a painted tile, and anywhere from there to the center of a joined neighbor. Anywhere else the only right answer is `None`.
- **Lift** (`touches`, `HighestBeside`, `Lifted`, `LiftAt`). Only an edge of the body is on some tile: the player has just come to it, or is just leaving it. With that tile the highest floor under the player is at the upper height, and without it at the lower one. So the meaning pins both ends of a lift.
- **In the way** (`Within`, `Inside`, `Feet`, `InTheWay`, `Clear`). The feet are where the player stands, or anywhere on a lift. A floor is in the way if some place of it is inside the body's square, higher than the feet and lower than the top of the head. Only touching doesn't count, as in the game. `Clear` says that this never happens, at any place from one center to the other, both centers included.
- **How high a lift can be** (`on_ramp`, `Low`, `Plain`). `Low` is the third law's limit. Like every height here it is times a tile's width, so that nothing has to be divided: `reach` times a tile's width, and `reach` or `steep`, whichever is less, times the body's width. `Plain` is the plain difference between two tiles.

**Edges count for the height**, as in HS1. A body that only touches the edge of a floor is held up by it. So at the exact spot where it meets a step, the answer is already the upper floor.

**Whole units.** Everything is a natural number. That loses nothing for a painted map, by this argument, which isn't part of the proof:

- Only differences matter, so measure heights from the lowest tile, and count columns and rows from a corner outside the map. That leaves no negative numbers.
- The laws hold for every unit. Choose steps so small that half a tile, half the body and the place asked about are whole, and height units so small that the heights and limits are whole. All of these are fractions in the game, so such units exist.
- Then every triangle and the body's square meet in a flat shape whose corners are whole places: the edges of both run straight along the tiles, or diagonally from a tile's center. The highest and the lowest floor of a flat shape is at a corner, so nothing in between is higher or lower.
- An edge of the body meets an edge of a tile only at a whole step, so no lift falls in between.
- Half a tile is `half` steps, and the body reaches `body` steps to each side. Heights in the answers are times `half + half`, a whole tile, because a slope divides by that.

**Between lifts.** No law says that the height changes gradually where there is no lift. It does, by an argument that isn't part of the proof either: the eight triangles of a tile meet without gaps, so the highest point of that tile under the body changes gradually as the body moves, and a tile only comes under the body or leaves it where an edge of the body meets an edge of the tile.

## What the meaning and the model share

- **`map.bend`:** which tiles are painted, how high and with which choice, which walls and finishes there are, and which spot is next on a side. The laws take these as given. A mistake there would be in both, and the proof can miss it. It still passes, for example, if every wall is ignored. The examples and [the comparison with the game](../README.md#the-model-and-the-game) can catch it.
- **The numbers** `reach`, `steep`, `half`, `body` and `tall`. The laws hold for all of them. They don't say that the game uses 0.7.
- **Nothing else.** Joined tiles, ramps, corners, triangles, the body's square and lifts are written twice, in different ways. The model goes the way the Rust code does. It lists the ways up, makes a list of ramps, strikes out the crossing ones and puts the painted ones over them. It follows ramps around each corner. It turns the two tiles of a way into straight pieces under the body and takes the highest candidate, which is HS1's signed model. It compares the heights just before and just after a tile comes or goes. Then it moves the body along the way and looks for floor inside it. The proof shows that this gives what the meaning says.

The model's look for floor in the way differs from the game's in one thing. The game cuts the moving box exactly against each triangle. The model tries every whole place inside the box, at every whole step. With small enough steps that sees the same. But nothing is ever in the way on such a map, so the laws would hold even for a model that never looks. Only the example `model_looks`, this proof and a reader of the model catch that.

Both follow one rule for where ramps go. So the proof shows that the model carries out this rule, not that this is the right rule. That is for the owner to judge.

## What it leaves out

- **The Rust code.** This is about the Bend model. The normal test suite compares the game with the model's answers on [303 generated maps](../README.md#the-model-and-the-game), which is not a proof.
- **Stacked floors.** One floor in each column. The game's rules for telling floors above each other apart aren't here: it makes a ramp only where just one floor on each side can be meant.
- **Doors, custom surfaces and portals.**
- **Any map with one of those.** The laws are about whole maps, so a single door or stacked floor anywhere means that the map isn't one of these. No sample map with a ramp qualifies: Lantern Abbey and B2F Cistern have doors, and Culvert Crossing has one floor above another. Survey Annex and the small Cardinal map do qualify, but both are flat.
- **Headroom and roofs.** Law 2 only says that no painted floor of such a map gets in the way. Under a low roof or a floor above, a way can still be blocked, and a ramp can lift the body into it.
- **The thickness of walls beside the way.** In the game, a body that reaches into a wall beside it is blocked, and can't stand there. A wall on one side is enough. With 2,000 mm tiles and the default 200 mm walls, that is a body over 1,800 mm wide. The laws only ask whether a wall is between two tiles.
- **How a finish gets there.** The brush, Fill and the Inspector paint finishes, and moving a tile up or down keeps them. The laws start from the painted map.
- **How a walk looks.** They give the height and the lifts at each place on the way. A corner between tiles, or any place off the line between two centers, isn't covered, and neither is how Preview draws the floor or smooths a step.
- **Rounding.** The game hands out positions as floating-point numbers. The model is exact.
- **Changing the map.** The laws are about one map that stays as it is.

It builds on [HS1](../../highest-support-162/laws/HS1.md) and uses its proof. It doesn't change or replace it.
