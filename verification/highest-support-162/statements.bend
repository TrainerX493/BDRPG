import Base
import ./subject.bend as S

def AtMost(a: Nat, b: Nat) -> Type:
  {Nat.is_le(a, b) == True{} : Bool}

# The authored surface height at place `q`, meaningful where `On` holds.
def surface(patch: S.Patch, q: Nat) -> Nat:
  match patch:
    case S.Rising{low, _, foot, slope}:
      Nat.add(foot, Nat.mul(Nat.sub(q, low), slope))
    case S.Falling{low, length, foot, slope}:
      Nat.add(foot, Nat.mul(Nat.sub(Nat.add(low, length), q), slope))

# `q` is a place on this piece of floor, both ends included.
def On(patch: S.Patch, +q: Nat) -> Type:
  match patch:
    case S.Rising{+low, length, _, _}:
      Pair(AtMost(low, q), AtMost(q, Nat.add(low, length)))
    case S.Falling{+low, length, _, _}:
      Pair(AtMost(low, q), AtMost(q, Nat.add(low, length)))

# `q` is a place on this piece and under the body, both edges included.
def UnderBody(-patch: S.Patch, -back: Nat, -width: Nat, -q: Nat) -> Type:
  Pair(On(patch, q), Pair(AtMost(back, q), AtMost(q, Nat.add(back, width))))

# No floor at all under the body.
def NoFloor(patches: List<&2, S.Patch>, -back: Nat, -width: Nat) -> Type:
  match patches:
    case Nil{}:
      Unit
    case Con{patch, rest}:
      Pair(@q: Nat -> UnderBody(patch, back, width, q) -> Empty,
        NoFloor(rest, back, width))

# No place of any piece under the body is above `y`.
def NothingAbove(patches: List<&2, S.Patch>, -back: Nat, -width: Nat, -y: Nat) -> Type:
  match patches:
    case Nil{}:
      Unit
    case Con{patch, rest}:
      Pair(@q: Nat -> UnderBody(patch, back, width, q) -> AtMost(surface(patch, q), y),
        NothingAbove(rest, back, width, y))

# Some place of some piece under the body is exactly at `y`.
def Reached(patches: List<&2, S.Patch>, -back: Nat, -width: Nat, -y: Nat) -> Type:
  match patches:
    case Nil{}:
      Empty
    case Con{patch, rest}:
      Or(Exists(Nat, q => Pair(UnderBody(patch, back, width, q), {surface(patch, q) == y : Nat})),
        Reached(rest, back, width, y))

# `base` is the highest floor under the body, or None when there is no floor there.
def Highest(patches: List<&2, S.Patch>, -back: Nat, -width: Nat, base: Maybe<&2, Nat>) -> Type:
  match base:
    case None{}:
      NoFloor(patches, back, width)
    case Some{y}:
      Pair(Reached(patches, back, width, y), NothingAbove(patches, back, width, y))

# For every list of floor pieces, every place and every body width.
law body_rests_on_highest_floor:
  for patches: List<&2, S.Patch>
  for back: Nat
  for width: Nat
  Highest(patches, back, width, S.body_base(patches, back, width))

# The meaning above leaves no choice: two answers that satisfy it are the same answer.
law highest_floor_is_unique:
  for patches: List<&2, S.Patch>
  for back: Nat
  for width: Nat
  for a: Maybe<&2, Nat>
  for b: Maybe<&2, Nat>
  for first: Highest(patches, back, width, a)
  for second: Highest(patches, back, width, b)
  {a == b : Maybe<&2, Nat>}
