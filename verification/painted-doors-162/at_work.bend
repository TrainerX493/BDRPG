import Base
import ../painted-map-162/map.bend as P
import ../painted-map-162/statements.bend as L
import ../painted-map-162/parts/facts.bend as F
import ../painted-map-162/parts/sides.bend as I
import ./map.bend as D
import ./subject.bend as M
import ./statements.bend as S
import ./proof.bend as Q
import ./any_ramps.bend as A

# The three laws at work. These aren't laws of their own. They use the laws as they are and don't
# look inside the model.

def Open(+plan: P.Plan, +doors: List<&2, D.Door>, +s: P.Spot, +ahead: P.Side, +size: D.Size) -> Type:
  {M.open(plan, doors, s, ahead, size) == True{} : Bool}

def Joined(+plan: P.Plan, +s: P.Spot, +ahead: P.Side) -> Type:
  {L.joined(plan, s, ahead) == True{} : Bool}

# ---------------- Whatever ramps are painted ----------------

def open_beside_any_ramps.on(+plan: P.Plan, +doors: List<&2, D.Door>, +s: P.Spot, +ahead: P.Side, +size: D.Size, slim: S.Slim(size), +joined: F.Yes(L.joined(plan, s, ahead)),
    passes: S.EachDoor(doors, s, ahead, door => S.Passes(plan, s, ahead, size, S.share(size, A.two_ramps(plan)), door))) -> Open(plan, doors, s, ahead, size):
  S.ramps_shut_no_door_with_a_share_to_spare(plan, doors, s, ahead, size, slim, F.true(L.joined(plan, s, ahead), joined), A.two_ramps(plan),
    A.climbs(plan, s, ahead, F.yes(P.inside(s, ahead), I.inside_of(plan, s, ahead, F.true(L.joined(plan, s, ahead), joined)))), passes)

# With a share of two of the highest ramps to spare in every door on it, the way between two
# joined tiles is open on any map.
def open_beside_any_ramps(+plan: P.Plan, +doors: List<&2, D.Door>, +s: P.Spot, +ahead: P.Side, +size: D.Size, slim: S.Slim(size), joined: Joined(plan, s, ahead),
    passes: S.EachDoor(doors, s, ahead, door => S.Passes(plan, s, ahead, size, S.share(size, A.two_ramps(plan)), door))) -> Open(plan, doors, s, ahead, size):
  open_beside_any_ramps.on(plan, doors, s, ahead, size, slim, F.yes(L.joined(plan, s, ahead), joined), passes)

# ---------------- Without ramps ----------------

def Rules(+plan: P.Plan, +doors: List<&2, D.Door>, +s: P.Spot, +ahead: P.Side, +size: D.Size) -> Type:
  Pair(Joined(plan, s, ahead), S.EachDoor(doors, s, ahead, door => S.Passes(plan, s, ahead, size, 0n, door)))

# The second law, from the rule to the open way.
def open_without_ramps(+plan: P.Plan, +doors: List<&2, D.Door>, +s: P.Spot, +ahead: P.Side, +size: D.Size, sound: S.Sound(size), tall: S.Tall(size),
    level: {L.on_ramp(plan, s) || L.on_ramp(plan, P.next(s, ahead)) == False{} : Bool}, joined: Joined(plan, s, ahead),
    passes: S.EachDoor(doors, s, ahead, door => S.Passes(plan, s, ahead, size, 0n, door))) -> Open(plan, doors, s, ahead, size):
  Pair.snd(Open(plan, doors, s, ahead, size) -> Rules(plan, doors, s, ahead, size), Rules(plan, doors, s, ahead, size) -> Open(plan, doors, s, ahead, size),
    S.plain_doors_are_open_by_size(plan, doors, s, ahead, size, sound, tall, level))((joined, passes))

# ---------------- At the default sizes ----------------

# The default player, doorway width and wall. One step is 50 mm. A height counts 25 mm, which is
# 0.01 on the map.
def Usual() -> D.Size:
  D.Size{20n, 5n, 72n, 12n, 2n}

# Any map with the default limits: 0.7 for a step between joined tiles, 0.8 for a ramp.
def usual(tiles: List<&2, P.Tile>, walls: List<&2, P.Line>, finishes: List<&2, P.Finish>) -> P.Plan:
  P.Plan{tiles, walls, finishes, 70n, 80n}

# A doorway of 2,250 mm stays open for the default player, whatever else is on the map.
def high_doorway(+tiles: List<&2, P.Tile>, +walls: List<&2, P.Line>, +finishes: List<&2, P.Finish>, +s: P.Spot, +ahead: P.Side, +at: P.Spot, +side: P.Side, +top: Nat,
    joined: Joined(usual(tiles, walls, finishes), s, ahead)) -> Open(usual(tiles, walls, finishes), [D.Door{at, side, 90n, top}], s, ahead, Usual()):
  open_beside_any_ramps(usual(tiles, walls, finishes), [D.Door{at, side, 90n, top}], s, ahead, Usual(), {==}, joined, (on => Inr{({==}, Inr{{==}})}, Unit{}))

# Between two tiles without a ramp, on any step, one of the player's own 1,800 mm is enough.
def plain_doorway(+tiles: List<&2, P.Tile>, +walls: List<&2, P.Line>, +finishes: List<&2, P.Finish>, +s: P.Spot, +ahead: P.Side, +at: P.Spot, +side: P.Side, +top: Nat,
    joined: Joined(usual(tiles, walls, finishes), s, ahead), level: {L.on_ramp(usual(tiles, walls, finishes), s) || L.on_ramp(usual(tiles, walls, finishes), P.next(s, ahead)) == False{} : Bool}) ->
    Open(usual(tiles, walls, finishes), [D.Door{at, side, 72n, top}], s, ahead, Usual()):
  open_without_ramps(usual(tiles, walls, finishes), [D.Door{at, side, 72n, top}], s, ahead, Usual(), ({==}, ({==}, {==})), {==}, level, joined, (on => Inr{({==}, Inr{{==}})}, Unit{}))
