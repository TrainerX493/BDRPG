import Base
import ../../highest-support-162/subject.bend as S
import ../../highest-support-162/statements.bend as H
import ../../highest-support-162/order.bend as O
import ../subject.bend as M
import ../statements.bend as L
import ./facts.bend as F
import ./linear.bend as A
import ./algebra.bend as G
import ./numbers.bend as N
import ./at.bend as Q
import ./strip.bend as R
import ./tile.bend as T
import ./spot.bend as C
import ./fan.bend as X
import ./turn.bend as W
import ./plain.bend as E

# How far the floor lifts a body that is centered on its tile, and why a tile that goes straight
# across the way counts as one flat piece.

# ---------------- The highest of the eight points around the center ----------------

def left_max(+a: Nat, +b: Nat) -> F.Le(a, Nat.max(a, b)):
  F.yes(Nat.is_le(a, Nat.max(a, b)), O.le_max_l(a, b))

def right_max(+a: Nat, +b: Nat) -> F.Le(b, Nat.max(a, b)):
  F.yes(Nat.is_le(b, Nat.max(a, b)), O.le_max_r(a, b))

def refill(+x: Nat, +h: Nat, +m: Nat, +le: F.Le(Nat.sub(x, h), m)) -> F.Le(x, Nat.add(h, m)):
  A.le([h, m, x, Nat.sub(x, h)], [A.Hint{G.L{1n}, G.V{2n}, G.A{G.V{0n}, G.V{3n}}}, A.Hint{G.L{1n}, G.V{3n}, G.V{1n}}], G.V{2n}, G.A{G.V{0n}, G.V{1n}}, 0n, G.L{0n},
    (F.yes(Nat.is_le(x, Nat.add(h, Nat.sub(x, h))), N.refill(x, h)), (le, Unit{})), {==})

def via_left(+x: Nat, +a: Nat, +b: Nat, +xa: F.Le(x, a)) -> F.Le(x, Nat.max(a, b)):
  A.trans(x, a, Nat.max(a, b), xa, left_max(a, b))

def via_right(+x: Nat, +a: Nat, +b: Nat, +xb: F.Le(x, b)) -> F.Le(x, Nat.max(a, b)):
  A.trans(x, b, Nat.max(a, b), xb, right_max(a, b))

def rise(+view: M.View, +h: Nat, +behind: Bool) -> Nat:
  Nat.sub(T.end(view, behind), h)

def rise_beside(+view: M.View, +h: Nat, +left: Bool) -> Nat:
  Nat.sub(T.side(view, left), h)

def rise_corner(+view: M.View, +h: Nat, +behind: Bool, +left: Bool) -> Nat:
  Nat.sub(T.corner(view, behind, left), Nat.add(h, h))

def ends(+view: M.View, +h: Nat) -> Nat:
  Nat.max(rise(view, h, True{}), rise(view, h, False{}))

def sides(+view: M.View, +h: Nat) -> Nat:
  Nat.max(rise_beside(view, h, True{}), rise_beside(view, h, False{}))

def corners(+view: M.View, +h: Nat, +behind: Bool) -> Nat:
  Nat.max(rise_corner(view, h, behind, True{}), rise_corner(view, h, behind, False{}))

def tallest(+view: M.View, +h: Nat) -> Nat:
  Nat.max(Nat.max(ends(view, h), sides(view, h)), Nat.max(corners(view, h, True{}), corners(view, h, False{})))

def end_max(+view: M.View, +h: Nat, behind: Bool) -> F.Le(rise(view, h, behind), ends(view, h)):
  match behind:
    case True{}:
      left_max(rise(view, h, True{}), rise(view, h, False{}))
    case False{}:
      right_max(rise(view, h, True{}), rise(view, h, False{}))

def side_max(+view: M.View, +h: Nat, left: Bool) -> F.Le(rise_beside(view, h, left), sides(view, h)):
  match left:
    case True{}:
      left_max(rise_beside(view, h, True{}), rise_beside(view, h, False{}))
    case False{}:
      right_max(rise_beside(view, h, True{}), rise_beside(view, h, False{}))

def corner_max.on(+view: M.View, +h: Nat, +behind: Bool, left: Bool) -> F.Le(rise_corner(view, h, behind, left), corners(view, h, behind)):
  match left:
    case True{}:
      left_max(rise_corner(view, h, behind, True{}), rise_corner(view, h, behind, False{}))
    case False{}:
      right_max(rise_corner(view, h, behind, True{}), rise_corner(view, h, behind, False{}))

def corner_max(+view: M.View, +h: Nat, behind: Bool, +left: Bool) -> F.Le(rise_corner(view, h, behind, left), Nat.max(corners(view, h, True{}), corners(view, h, False{}))):
  match behind:
    case True{}:
      via_left(rise_corner(view, h, True{}, left), corners(view, h, True{}), corners(view, h, False{}), corner_max.on(view, h, True{}, left))
    case False{}:
      via_right(rise_corner(view, h, False{}, left), corners(view, h, True{}), corners(view, h, False{}), corner_max.on(view, h, False{}, left))

def tallest_is(view: M.View, +h: Nat) -> {M.highest(h, view) == tallest(view, h) : Nat}:
  match view:
    case M.View{_, _, _, _, _, _, _, _}:
      {==}

def end_low(+view: M.View, +h: Nat, +behind: Bool) -> F.Le(T.end(view, behind), Nat.add(h, tallest(view, h))):
  +m = tallest(view, h)
  +one = Nat.max(ends(view, h), sides(view, h))
  +other = Nat.max(corners(view, h, True{}), corners(view, h, False{}))
  refill(T.end(view, behind), h, m, via_left(rise(view, h, behind), one, other, via_left(rise(view, h, behind), ends(view, h), sides(view, h), end_max(view, h, behind))))

def side_low(+view: M.View, +h: Nat, +left: Bool) -> F.Le(T.side(view, left), Nat.add(h, tallest(view, h))):
  +m = tallest(view, h)
  +one = Nat.max(ends(view, h), sides(view, h))
  +other = Nat.max(corners(view, h, True{}), corners(view, h, False{}))
  refill(T.side(view, left), h, m, via_left(rise_beside(view, h, left), one, other, via_right(rise_beside(view, h, left), ends(view, h), sides(view, h), side_max(view, h, left))))

def corner_low(+view: M.View, +h: Nat, +behind: Bool, +left: Bool) -> F.Le(T.corner(view, behind, left), Nat.add(Nat.add(h, h), tallest(view, h))):
  +m = tallest(view, h)
  +one = Nat.max(ends(view, h), sides(view, h))
  +other = Nat.max(corners(view, h, True{}), corners(view, h, False{}))
  refill(T.corner(view, behind, left), Nat.add(h, h), m, via_right(rise_corner(view, h, behind, left), one, other, corner_max(view, h, behind, left)))

# One of the eight points is that high.
def Which(+view: M.View, +h: Nat, +m: Nat) -> Data:
  F.One(F.Some(Bool, behind => F.Same(m, rise(view, h, behind))),
    F.One(F.Some(Bool, left => F.Same(m, rise_beside(view, h, left))),
      F.Some(Bool, behind => F.Some(Bool, left => F.Same(m, rise_corner(view, h, behind, left))))))

def same_trans(+a: Nat, +b: Nat, +c: Nat, +ab: F.Same(a, b), +bc: F.Same(b, c)) -> F.Same(a, c):
  A.same([c, a, b], [A.Even{G.L{1n}, G.L{0n}, G.V{1n}, G.V{2n}}, A.Even{G.L{1n}, G.L{0n}, G.V{2n}, G.V{0n}}], G.V{1n}, G.V{0n}, 0n, (ab, (bc, Unit{})), {==})

def pick.on(-goal: Type, +a: Nat, +b: Nat, +m: Nat, +e: F.Same(m, Nat.max(a, b)), f: F.Same(m, a) -> goal, g: F.Same(m, b) -> goal, c: Or({Nat.max(a, b) == a : Nat}, {Nat.max(a, b) == b : Nat})) -> goal:
  match c:
    case Inl{one}:
      f(same_trans(m, Nat.max(a, b), a, e, A.is_same(Nat.max(a, b), a, one)))
    case Inr{one}:
      g(same_trans(m, Nat.max(a, b), b, e, A.is_same(Nat.max(a, b), b, one)))

def pick(-goal: Type, +a: Nat, +b: Nat, +m: Nat, +e: F.Same(m, Nat.max(a, b)), f: F.Same(m, a) -> goal, g: F.Same(m, b) -> goal) -> goal:
  pick.on(goal, a, b, m, e, f, g, O.max_pick(a, b))

def which(+view: M.View, +h: Nat) -> Which(view, h, tallest(view, h)):
  +m = tallest(view, h)
  pick(Which(view, h, m), Nat.max(ends(view, h), sides(view, h)), Nat.max(corners(view, h, True{}), corners(view, h, False{})), m, R.same_self(m),
    +e => pick(Which(view, h, m), ends(view, h), sides(view, h), m, e,
      +e => pick(Which(view, h, m), rise(view, h, True{}), rise(view, h, False{}), m, e, one => Inl{(True{}, one)}, one => Inl{(False{}, one)}),
      +e => pick(Which(view, h, m), rise_beside(view, h, True{}), rise_beside(view, h, False{}), m, e, one => Inr{Inl{(True{}, one)}}, one => Inr{Inl{(False{}, one)}})),
    +e => pick(Which(view, h, m), corners(view, h, True{}), corners(view, h, False{}), m, e,
      +e => pick(Which(view, h, m), rise_corner(view, h, True{}, True{}), rise_corner(view, h, True{}, False{}), m, e, one => Inr{Inr{(True{}, (True{}, one))}}, one => Inr{Inr{(True{}, (False{}, one))}}),
      +e => pick(Which(view, h, m), rise_corner(view, h, False{}, True{}), rise_corner(view, h, False{}, False{}), m, e, one => Inr{Inr{(False{}, (True{}, one))}}, one => Inr{Inr{(False{}, (False{}, one))}})))
