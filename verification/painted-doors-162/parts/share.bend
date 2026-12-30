import Base
import ../../painted-map-162/map.bend as P
import ../../painted-map-162/statements.bend as L
import ../../painted-map-162/parts/facts.bend as F
import ../map.bend as W
import ../statements.bend as Z
import ./limit.bend as B
import ./doors.bend as D
import ./rules.bend as R
import ./zero.bend as O

# The third law, on tiles of any size.

def none(+plan: P.Plan, +doors: List<&2, W.Door>, +s: P.Spot, +ahead: P.Side, +size: W.Size, no: {False{} == True{} : Bool}) -> D.Open(plan, doors, s, ahead, size):
  Empty.absurd(D.Open(plan, doors, s, ahead, size), F.yes(False{}, no))

def ways(+plan: P.Plan, +doors: List<&2, W.Door>, +s: P.Spot, +ahead: P.Side, size: W.Size, slim: Z.Slim(size), joined: {L.joined(plan, s, ahead) == True{} : Bool}, +climb: Nat, climbs: Z.Climbs(plan, s, ahead, climb),
    each: Z.EachDoor(doors, s, ahead, door => Z.Passes(plan, s, ahead, size, Z.share(size, climb), door))) -> D.Open(plan, doors, s, ahead, size):
  match size:
    case W.Size{0n, 0n, +tall, +wide, +thick}:
      O.open(plan, doors, s, ahead, tall, wide, thick, F.yes(L.joined(plan, s, ahead), joined))
    case W.Size{0n, 1n+body, +tall, +wide, +thick}:
      +body = body
      none(plan, doors, s, ahead, W.Size{0n, 1n+body, tall, wide, thick}, slim)
    case W.Size{1n+half, +body, +tall, +wide, +thick}:
      +half = half
      R.slim_open(plan, doors, s, ahead, 1n+half, body, tall, wide, thick, B.zero(half), F.yes(Nat.is_le(Nat.add(Nat.add(body, body), thick), 1n+half), slim), F.yes(L.joined(plan, s, ahead), joined), climb, climbs, each)
