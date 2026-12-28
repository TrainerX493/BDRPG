import Base
import ../../highest-support-162/subject.bend as S
import ../../highest-support-162/statements.bend as H
import ../../highest-support-162/order.bend as O
import ../subject.bend as M
import ../statements.bend as L
import ./at.bend as Q

# One tile on a straight way. `u` runs along the way from the tile's edge, and `v` across it.
# The tile starts at `start`. Its center is `h` high.
type Face is Data:
  Face{h: Nat, view: M.View}

def end(view: M.View, behind: Bool) -> Nat:
  match view behind:
    case M.View{back, _, _, _, _, _, _, _} True{}:
      back
    case M.View{_, front, _, _, _, _, _, _} False{}:
      front

def side(view: M.View, left: Bool) -> Nat:
  match view left:
    case M.View{_, _, left, _, _, _, _, _} True{}:
      left
    case M.View{_, _, _, right, _, _, _, _} False{}:
      right

def corner(view: M.View, behind: Bool, left: Bool) -> Nat:
  match view behind left:
    case M.View{_, _, _, _, bl, _, _, _} True{} True{}:
      bl
    case M.View{_, _, _, _, _, br, _, _} True{} False{}:
      br
    case M.View{_, _, _, _, _, _, fl, _} False{} True{}:
      fl
    case M.View{_, _, _, _, _, _, _, fr} False{} False{}:
      fr

# The quarter behind or ahead of the center and left or right of it.
def part(+view: M.View, +behind: Bool, +left: Bool, +half: Nat, +h: Nat, +a: Nat, +b: Nat) -> Nat:
  Q.quarter(half, h, end(view, behind), side(view, left), corner(view, behind, left), a, b)

def at(f: Face, +half: Nat, +u: Nat, +v: Nat) -> Nat:
  Face{+h, +view} = f
  part(view, Nat.is_le(u, half), Nat.is_le(v, half), half, h, L.off_center(half, u), L.off_center(half, v))

# `u` is on the tile and under the body, whose back edge is at `back`.
def Along(-start: Nat, -half: Nat, -body: Nat, -back: Nat, -u: Nat) -> Type:
  Pair(L.AtMost(u, Nat.add(half, half)),
    Pair(L.AtMost(back, Nat.add(start, u)), L.AtMost(Nat.add(start, u), Nat.add(back, Nat.add(body, body)))))

# The highest floor of this one tile under the body, or None when the body isn't on it.
def Top(-f: Face, -start: Nat, -half: Nat, -body: Nat, -back: Nat, m: Maybe<&2, Nat>) -> Type:
  match m:
    case None{}:
      @u: Nat -> @v: Nat -> Along(start, half, body, back, u) -> L.Near(v, half, body) -> Empty
    case Some{y}:
      Pair(
        Exists(Nat, u => Exists(Nat, v =>
          Pair(Pair(Along(start, half, body, back, u), L.Near(v, half, body)), {at(f, half, u, v) == y : Nat}))),
        @u: Nat -> @v: Nat -> Along(start, half, body, back, u) -> L.Near(v, half, body) -> L.AtMost(at(f, half, u, v), y))

# ---------------- From HS1's pieces to a tile ----------------

# Some piece is at least `y` high at `q`.
def Carried(pieces: List<&2, S.Patch>, -q: Nat, -y: Nat) -> Type:
  match pieces:
    case Nil{}:
      Empty
    case Con{r, rest}:
      Or(Pair(H.On(r, q), L.AtMost(y, H.surface(r, q))), Carried(rest, q, y))

# Some piece is exactly `y` high at `q`.
def Held(pieces: List<&2, S.Patch>, -q: Nat, -y: Nat) -> Type:
  match pieces:
    case Nil{}:
      Empty
    case Con{r, rest}:
      Or(Pair(H.On(r, q), {H.surface(r, q) == y : Nat}), Held(rest, q, y))

def carried_below(pieces: List<&2, S.Patch>, -back: Nat, -width: Nat, +y: Nat, +q: Nat, +z: Nat,
    carried: Carried(pieces, q, z), above: H.NothingAbove(pieces, back, width, y),
    after: L.AtMost(back, q), before: L.AtMost(q, Nat.add(back, width))) -> L.AtMost(z, y):
  match pieces:
    case Nil{}:
      Empty.absurd(L.AtMost(z, y), carried)
    case Con{+r, rest}:
      match carried:
        case Inl{(on, high)}:
          (bound, _) = above
          O.trans(z, H.surface(r, q), y, high, bound(q, (on, (after, before))))
        case Inr{later}:
          (_, more) = above
          carried_below(rest, back, width, y, q, z, later, more, after, before)

def carried_nowhere(pieces: List<&2, S.Patch>, -back: Nat, -width: Nat, +q: Nat, -z: Nat,
    carried: Carried(pieces, q, z), none: H.NoFloor(pieces, back, width),
    after: L.AtMost(back, q), before: L.AtMost(q, Nat.add(back, width))) -> Empty:
  match pieces:
    case Nil{}:
      carried
    case Con{r, rest}:
      match carried:
        case Inl{(on, _)}:
          (gone, _) = none
          gone(q, (on, (after, before)))
        case Inr{later}:
          (_, more) = none
          carried_nowhere(rest, back, width, q, z, later, more, after, before)

def HeldAt(-pieces: List<&2, S.Patch>, -back: Nat, -width: Nat, -y: Nat) -> Type:
  Exists(Nat, q => Pair(Held(pieces, q, y), Pair(L.AtMost(back, q), L.AtMost(q, Nat.add(back, width)))))

def held_later(-r: S.Patch, -rest: List<&2, S.Patch>, -back: Nat, -width: Nat, -y: Nat, at: HeldAt(rest, back, width, y)) ->
    HeldAt(r <> rest, back, width, y):
  (q, (more, under)) = at
  (q, (Inr{more}, under))

def held(pieces: List<&2, S.Patch>, -back: Nat, -width: Nat, -y: Nat, reached: H.Reached(pieces, back, width, y)) ->
    HeldAt(pieces, back, width, y):
  match pieces:
    case Nil{}:
      Empty.absurd(HeldAt(Nil{}, back, width, y), reached)
    case Con{r, rest}:
      match reached:
        case Inl{(q, ((on, under), e))}:
          (q, (Inl{(on, e)}, under))
        case Inr{later}:
          held_later(r, rest, back, width, y, held(rest, back, width, y, later))

def Reach(-f: Face, -start: Nat, -half: Nat, -body: Nat, -back: Nat, -y: Nat) -> Type:
  Exists(Nat, u => Exists(Nat, v =>
    Pair(Pair(Along(start, half, body, back, u), L.Near(v, half, body)), {at(f, half, u, v) == y : Nat})))

# A place on the tile for a place on a piece.
def Place(-f: Face, -start: Nat, -half: Nat, -body: Nat, -q: Nat, -y: Nat) -> Type:
  Exists(Nat, u => Exists(Nat, v =>
    Pair(Pair({Nat.add(start, u) == q : Nat}, L.AtMost(u, Nat.add(half, half))),
      Pair(L.Near(v, half, body), {at(f, half, u, v) == y : Nat}))))

# The pieces have the shape of the tile: every place on the tile is under some piece, and
# every place on a piece is a place on the tile, somewhere across the body.
def Shape(-f: Face, -pieces: List<&2, S.Patch>, -start: Nat, -half: Nat, -body: Nat) -> Type:
  Pair(
    @u: Nat -> @v: Nat -> L.AtMost(u, Nat.add(half, half)) -> L.Near(v, half, body) ->
      Carried(pieces, Nat.add(start, u), at(f, half, u, v)),
    @q: Nat -> @-y: Nat -> Held(pieces, q, y) -> Place(f, start, half, body, q, y))

def reach.on(-f: Face, -start: Nat, -half: Nat, -body: Nat, -back: Nat, -y: Nat, -q: Nat,
    place: Place(f, start, half, body, q, y),
    under: Pair(L.AtMost(back, q), L.AtMost(q, Nat.add(back, Nat.add(body, body))))) -> Reach(f, start, half, body, back, y):
  (u, (v, ((e, on), (near, high)))) = place
  (u, (v, (((on, %Equal.sym(Nat, Nat.add(start, u), q, e) : Pair(L.AtMost(back, _), L.AtMost(_, Nat.add(back, Nat.add(body, body)))); under), near), high)))

def reach(-f: Face, -pieces: List<&2, S.Patch>, -start: Nat, -half: Nat, -body: Nat, -back: Nat, -y: Nat,
    at: HeldAt(pieces, back, Nat.add(body, body), y),
    places: @q: Nat -> @-y: Nat -> Held(pieces, q, y) -> Place(f, start, half, body, q, y)) ->
    Reach(f, start, half, body, back, y):
  (+q, (some, under)) = at
  reach.on(f, start, half, body, back, y, q, places(q, y, some), under)

def nowhere(+f: Face, +pieces: List<&2, S.Patch>, +start: Nat, +half: Nat, +body: Nat, +back: Nat, +u: Nat, +v: Nat,
    along: Along(start, half, body, back, u), near: L.Near(v, half, body),
    over: L.AtMost(u, Nat.add(half, half)) -> L.Near(v, half, body) -> Carried(pieces, Nat.add(start, u), at(f, half, u, v)),
    none: H.NoFloor(pieces, back, Nat.add(body, body))) -> Empty:
  (on, (after, before)) = along
  carried_nowhere(pieces, back, Nat.add(body, body), Nat.add(start, u), at(f, half, u, v), over(on, near), none, after, before)

def below(+f: Face, +pieces: List<&2, S.Patch>, +start: Nat, +half: Nat, +body: Nat, +back: Nat, +y: Nat, +u: Nat, +v: Nat,
    along: Along(start, half, body, back, u), near: L.Near(v, half, body),
    over: L.AtMost(u, Nat.add(half, half)) -> L.Near(v, half, body) -> Carried(pieces, Nat.add(start, u), at(f, half, u, v)),
    above: H.NothingAbove(pieces, back, Nat.add(body, body), y)) -> L.AtMost(at(f, half, u, v), y):
  (on, (after, before)) = along
  carried_below(pieces, back, Nat.add(body, body), y, Nat.add(start, u), at(f, half, u, v), over(on, near), above, after, before)

def top_of(+f: Face, +pieces: List<&2, S.Patch>, +start: Nat, +half: Nat, +body: Nat, +back: Nat,
    m: Maybe<&2, Nat>, shape: Shape(f, pieces, start, half, body),
    highest: H.Highest(pieces, back, Nat.add(body, body), m)) -> Top(f, start, half, body, back, m):
  match m:
    case None{}:
      (over, _) = shape
      +u => +v => along => near => nowhere(f, pieces, start, half, body, back, u, v, along, near, over(u, v), highest)
    case Some{+y}:
      (over, places) = shape
      (reached, above) = highest
      (reach(f, pieces, start, half, body, back, y, held(pieces, back, Nat.add(body, body), y, reached), places),
        +u => +v => along => near => below(f, pieces, start, half, body, back, y, u, v, along, near, over(u, v), above))
