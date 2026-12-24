import Base
import ./subject.bend as S
import ./statements.bend as L
import ./order.bend as O
import ./pieces.bend as P
import ./cases.bend as C

def nothing_above_none(patches: List<&2, S.Patch>, -back: Nat, -width: Nat, -y: Nat,
    none: L.NoFloor(patches, back, width)) -> L.NothingAbove(patches, back, width, y):
  match patches:
    case Nil{}:
      Unit{}
    case Con{patch, rest}:
      (gone, more) = none
      (+q => under => Empty.absurd(L.AtMost(L.surface(patch, q), y), gone(q, under)),
        nothing_above_none(rest, back, width, y, more))

def twice(-b: Bool, p: {b == True{} : Bool}) -> Pair({b == True{} : Bool}, {b == True{} : Bool}):
  %Equal.sym(Bool, b, True{}, p) : Pair({_ == True{} : Bool}, {_ == True{} : Bool})
  ({==}, {==})

# A bound still holds for anything higher.
def raise_all(patches: List<&2, S.Patch>, -back: Nat, -width: Nat, +y: Nat, +z: Nat,
    yz: Pair(L.AtMost(y, z), L.AtMost(y, z)),
    above: L.NothingAbove(patches, back, width, y)) -> L.NothingAbove(patches, back, width, z):
  match patches:
    case Nil{}:
      Unit{}
    case Con{+patch, rest}:
      (here, later) = yz
      (bound, more) = above
      (+q => under => O.trans(L.surface(patch, q), y, z, bound(q, under), here),
        raise_all(rest, back, width, y, z, twice(Nat.is_le(y, z), later), more))

def Head(-patch: S.Patch, -back: Nat, -width: Nat, -y: Nat) -> Type:
  Exists(Nat, q => Pair(L.UnderBody(patch, back, width, q), {L.surface(patch, q) == y : Nat}))

# The higher of the two heights is reached where that height was reached.
def reach_max(-patch: S.Patch, -rest: List<&2, S.Patch>, -back: Nat, -width: Nat,
    -m: Nat, -y: Nat, -z: Nat, pick: Or({m == y : Nat}, {m == z : Nat}),
    head: Head(patch, back, width, y), tail: L.Reached(rest, back, width, z)) ->
    L.Reached(patch <> rest, back, width, m):
  match pick:
    case Inl{e}:
      %Equal.sym(Nat, m, y, e) : L.Reached(patch <> rest, back, width, _)
      Inl{head}
    case Inr{e}:
      %Equal.sym(Nat, m, z, e) : L.Reached(patch <> rest, back, width, _)
      Inr{tail}

def add_piece(+patch: S.Patch, +rest: List<&2, S.Patch>, -back: Nat, -width: Nat,
    a: Maybe<&2, Nat>, b: Maybe<&2, Nat>,
    head: P.Fits(patch, back, width, a), tail: L.Highest(rest, back, width, b)) ->
    L.Highest(patch <> rest, back, width, S.higher(a, b)):
  match a b:
    case None{} None{}:
      (head, tail)
    case None{} Some{+z}:
      (reached, above) = tail
      (Inr{reached},
        (+q => under => Empty.absurd(L.AtMost(L.surface(patch, q), z), head(q, under)), above))
    case Some{+y} None{}:
      (reached, bound) = head
      (Inl{reached}, (bound, nothing_above_none(rest, back, width, y, tail)))
    case Some{+y} Some{+z}:
      (here, bound) = head
      (there, above) = tail
      +top = Nat.max(y, z)
      (reach_max(patch, rest, back, width, top, y, z, O.max_pick(y, z), here, there),
        (+q => under => O.trans(L.surface(patch, q), y, top, bound(q, under), O.le_max_l(y, z)),
          raise_all(rest, back, width, z, top, twice(Nat.is_le(z, top), O.le_max_r(y, z)), above)))

def scan_fits(patches: List<&2, S.Patch>, +back: Nat, +width: Nat) ->
    L.Highest(patches, back, width, S.scan(patches, back, Nat.add(back, width))):
  match patches:
    case Nil{}:
      Unit{}
    case Con{+patch, +rest}:
      +front = Nat.add(back, width)
      add_piece(patch, rest, back, width, S.one(patch, back, front), S.scan(rest, back, front),
        C.one_fits(patch, back, width), scan_fits(rest, back, width))

def L.body_rests_on_highest_floor(patches, back, width):
  scan_fits(patches, back, width)

# Where one height is reached, no lower bound can claim to be above everything.
def reached_under(patches: List<&2, S.Patch>, -back: Nat, -width: Nat, +y: Nat, +z: Nat,
    reached: L.Reached(patches, back, width, y), above: L.NothingAbove(patches, back, width, z)) ->
    L.AtMost(y, z):
  match patches:
    case Nil{}:
      Empty.absurd(L.AtMost(y, z), reached)
    case Con{+patch, rest}:
      match reached:
        case Inl{(q, (under, e))}:
          (bound, _) = above
          %e : L.AtMost(_, z)
          bound(q, under)
        case Inr{later}:
          (_, more) = above
          reached_under(rest, back, width, y, z, later, more)

def reached_nowhere(patches: List<&2, S.Patch>, -back: Nat, -width: Nat, -y: Nat,
    reached: L.Reached(patches, back, width, y), none: L.NoFloor(patches, back, width)) -> Empty:
  match patches:
    case Nil{}:
      reached
    case Con{patch, rest}:
      match reached:
        case Inl{(q, (under, _))}:
          (gone, _) = none
          gone(q, under)
        case Inr{later}:
          (_, more) = none
          reached_nowhere(rest, back, width, y, later, more)

def unique(+patches: List<&2, S.Patch>, -back: Nat, -width: Nat,
    a: Maybe<&2, Nat>, b: Maybe<&2, Nat>,
    first: L.Highest(patches, back, width, a), second: L.Highest(patches, back, width, b)) ->
    {a == b : Maybe<&2, Nat>}:
  match a b:
    case None{} None{}:
      {==}
    case None{} Some{y}:
      (reached, _) = second
      Empty.absurd({None{} == Some{y} : Maybe<&2, Nat>},
        reached_nowhere(patches, back, width, y, reached, first))
    case Some{y} None{}:
      (reached, _) = first
      Empty.absurd({Some{y} == None{} : Maybe<&2, Nat>},
        reached_nowhere(patches, back, width, y, reached, second))
    case Some{+y} Some{+z}:
      (here, below) = first
      (there, above) = second
      Equal.cong(Nat, Maybe<&2, Nat>, x => Some{x}, y, z,
        O.antisym(y, z, reached_under(patches, back, width, y, z, here, above),
          reached_under(patches, back, width, z, y, there, below)))

def L.highest_floor_is_unique(patches, back, width, a, b, first, second):
  unique(patches, back, width, a, b, first, second)
