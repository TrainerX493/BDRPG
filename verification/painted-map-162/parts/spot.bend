import Base
import ../../highest-support-162/order.bend as O
import ../subject.bend as M
import ../statements.bend as L
import ./facts.bend as F
import ./linear.bend as A
import ./algebra.bend as G
import ./numbers.bend as N
import ./at.bend as Q
import ./tile.bend as T

# A place on a tile, by its steps from the center line: `a` behind or ahead of the center, and
# `b` to the left or right of it.

def place(behind: Bool, +half: Nat, +a: Nat) -> Nat:
  match behind:
    case True{}:
      Nat.sub(half, a)
    case False{}:
      Nat.add(half, a)

def none_left(a: Nat, b: Nat, ab: F.Le(a, b)) -> F.Same(Nat.sub(a, b), 0n):
  match a b:
    case 0n _:
      Unit{}
    case 1n+p 0n:
      Empty.absurd(F.Same(1n+p, 0n), ab)
    case 1n+p 1n+q:
      none_left(p, q, ab)

# Nothing but the center line is on both sides of it.
def Like(-one: Bool, -other: Bool, -a: Nat) -> Data:
  F.One(F.Yes(Bool.not(Bool.xor(one, other))), F.Same(a, 0n))

def off_place(behind: Bool, +half: Nat, +a: Nat, +us: F.Le(a, half)) -> F.Same(L.off_center(half, place(behind, half, a)), a):
  match behind:
    case True{}:
      +m = Nat.sub(half, a)
      +less = A.le([half, m, a], [A.Hint{G.L{1n}, G.A{G.V{2n}, G.V{1n}}, G.V{0n}}], G.V{1n}, G.V{0n}, 0n, G.V{2n},
        (A.up(Nat.add(a, m), half, Q.gap(a, half, us)), Unit{}), {==})
      A.same([a, Nat.sub(half, m), Nat.sub(m, half), m, half], [A.Even{G.L{0n}, G.L{1n}, G.A{G.V{0n}, G.V{3n}}, G.V{4n}},
        A.Even{G.L{1n}, G.L{0n}, G.A{G.V{3n}, G.V{1n}}, G.V{4n}}, A.Even{G.L{1n}, G.L{0n}, G.V{2n}, G.L{0n}}], G.A{G.V{1n}, G.V{2n}}, G.V{0n}, 0n,
        (Q.gap(a, half, us), (Q.gap(m, half, less), (none_left(m, half, less), Unit{}))), {==})
    case False{}:
      +m = Nat.add(half, a)
      +more = A.le([half, a], Nil{}, G.V{0n}, G.A{G.V{0n}, G.V{1n}}, 0n, G.V{1n}, Unit{}, {==})
      A.same([a, Nat.sub(half, Nat.add(half, a)), Nat.sub(Nat.add(half, a), half), half],
        [A.Even{G.L{1n}, G.L{0n}, G.V{1n}, G.L{0n}}, A.Even{G.L{1n}, G.L{0n}, G.A{G.V{3n}, G.V{2n}}, G.A{G.V{3n}, G.V{0n}}}], G.A{G.V{1n}, G.V{2n}}, G.V{0n}, 0n,
        (none_left(half, m, more), (Q.gap(half, m, more), Unit{})), {==})

def alike(b: Bool, c: Bool, e: F.Yes(Bool.pick(Bool, c, b, Bool.not(b)))) -> F.Yes(Bool.not(Bool.xor(b, c))):
  match b c:
    case True{} True{}:
      e
    case True{} False{}:
      e
    case False{} True{}:
      e
    case False{} False{}:
      e

def side_place.no(+half: Nat, +a: Nat, c: F.One(F.Le(Nat.add(half, a), half), F.No(Nat.is_le(Nat.add(half, a), half)))) ->
    Like(Nat.is_le(Nat.add(half, a), half), False{}, a):
  match c:
    case Inl{e}:
      Inr{A.both(a, 0n, A.le([a, half], [A.Hint{G.L{1n}, G.A{G.V{1n}, G.V{0n}}, G.V{1n}}], G.V{0n}, G.L{0n}, 0n, G.L{0n}, (e, Unit{}), {==}),
        A.le([a], Nil{}, G.L{0n}, G.V{0n}, 0n, G.V{0n}, Unit{}, {==}))}
    case Inr{e}:
      Inl{alike(Nat.is_le(Nat.add(half, a), half), False{}, e)}

def side_place(behind: Bool, +half: Nat, +a: Nat, +us: F.Le(a, half)) -> Like(Nat.is_le(place(behind, half, a), half), behind, a):
  match behind:
    case True{}:
      +m = Nat.sub(half, a)
      Inl{alike(Nat.is_le(m, half), True{}, A.le([half, m, a], [A.Hint{G.L{1n}, G.A{G.V{2n}, G.V{1n}}, G.V{0n}}], G.V{1n}, G.V{0n}, 0n, G.V{2n},
        (A.up(Nat.add(a, m), half, Q.gap(a, half, us)), Unit{}), {==}))}
    case False{}:
      side_place.no(half, a, F.either(Nat.is_le(Nat.add(half, a), half)))

# On the center line it doesn't matter which side is asked about.

def no_a(+half: Nat, +h: Nat, +e1: Nat, +e2: Nat, +s: Nat, +c1: Nat, +c2: Nat, +a: Nat, +b: Nat, +zero: F.Same(a, 0n), +us: F.Le(b, half)) ->
    F.Same(Q.quarter(half, h, e1, s, c1, a, b), Q.quarter(half, h, e2, s, c2, a, b)):
  +ab = A.le([b, a], [A.Hint{G.L{1n}, G.V{1n}, G.L{0n}}], G.V{1n}, G.V{0n}, 0n, G.V{0n}, (A.up(a, 0n, zero), Unit{}), {==})
  +x = Q.quarter(half, h, e1, s, c1, a, b)
  +y = Q.quarter(half, h, e2, s, c2, a, b)
  A.same([y, x, a, h, b, s, half, c1, c2], [A.Even{G.V{7n}, G.V{8n}, G.V{2n}, G.L{0n}},
    A.Even{G.L{1n}, G.L{0n}, G.A{G.V{1n}, G.A{G.M{G.V{3n}, G.A{G.V{4n}, G.V{2n}}}, G.M{G.V{5n}, G.V{2n}}}},
    G.A{G.A{G.M{G.V{3n}, G.A{G.V{6n}, G.V{6n}}}, G.M{G.V{5n}, G.V{4n}}}, G.M{G.V{7n}, G.V{2n}}}},
    A.Even{G.L{0n}, G.L{1n}, G.A{G.V{0n}, G.A{G.M{G.V{3n}, G.A{G.V{4n}, G.V{2n}}}, G.M{G.V{5n}, G.V{2n}}}},
    G.A{G.A{G.M{G.V{3n}, G.A{G.V{6n}, G.V{6n}}}, G.M{G.V{5n}, G.V{4n}}}, G.M{G.V{8n}, G.V{2n}}}}], G.V{1n}, G.V{0n}, 0n,
    (zero, (Q.beside(half, h, e1, s, c1, a, b, ab, us), (Q.beside(half, h, e2, s, c2, a, b, ab, us), Unit{}))), {==})

def no_b(+half: Nat, +h: Nat, +e: Nat, +s1: Nat, +s2: Nat, +c1: Nat, +c2: Nat, +a: Nat, +b: Nat, +zero: F.Same(b, 0n), +us: F.Le(a, half)) ->
    F.Same(Q.quarter(half, h, e, s1, c1, a, b), Q.quarter(half, h, e, s2, c2, a, b)):
  +ba = A.le([a, b], [A.Hint{G.L{1n}, G.V{1n}, G.L{0n}}], G.V{1n}, G.V{0n}, 0n, G.V{0n}, (A.up(b, 0n, zero), Unit{}), {==})
  +x = Q.quarter(half, h, e, s1, c1, a, b)
  +y = Q.quarter(half, h, e, s2, c2, a, b)
  A.same([y, x, b, h, a, e, half, c1, c2], [A.Even{G.V{7n}, G.V{8n}, G.V{2n}, G.L{0n}},
    A.Even{G.L{1n}, G.L{0n}, G.A{G.V{1n}, G.A{G.M{G.V{3n}, G.A{G.V{4n}, G.V{2n}}}, G.M{G.V{5n}, G.V{2n}}}},
    G.A{G.A{G.M{G.V{3n}, G.A{G.V{6n}, G.V{6n}}}, G.M{G.V{5n}, G.V{4n}}}, G.M{G.V{7n}, G.V{2n}}}},
    A.Even{G.L{0n}, G.L{1n}, G.A{G.V{0n}, G.A{G.M{G.V{3n}, G.A{G.V{4n}, G.V{2n}}}, G.M{G.V{5n}, G.V{2n}}}},
    G.A{G.A{G.M{G.V{3n}, G.A{G.V{6n}, G.V{6n}}}, G.M{G.V{5n}, G.V{4n}}}, G.M{G.V{8n}, G.V{2n}}}}], G.V{1n}, G.V{0n}, 0n,
    (zero, (Q.out(half, h, e, s1, c1, a, b, ba, us), (Q.out(half, h, e, s2, c2, a, b, ba, us), Unit{}))), {==})

def like_a(+view: M.View, one: Bool, other: Bool, +left: Bool, +half: Nat, +h: Nat, +a: Nat, +b: Nat, like: Like(one, other, a), +us: F.Le(b, half)) ->
    F.Same(T.part(view, one, left, half, h, a, b), T.part(view, other, left, half, h, a, b)):
  match one other like:
    case True{} True{} _:
      A.is_same(T.part(view, True{}, left, half, h, a, b), T.part(view, True{}, left, half, h, a, b), {==})
    case False{} False{} _:
      A.is_same(T.part(view, False{}, left, half, h, a, b), T.part(view, False{}, left, half, h, a, b), {==})
    case True{} False{} Inl{no}:
      Empty.absurd(F.Same(T.part(view, True{}, left, half, h, a, b), T.part(view, False{}, left, half, h, a, b)), no)
    case False{} True{} Inl{no}:
      Empty.absurd(F.Same(T.part(view, False{}, left, half, h, a, b), T.part(view, True{}, left, half, h, a, b)), no)
    case True{} False{} Inr{zero}:
      no_a(half, h, T.end(view, True{}), T.end(view, False{}), T.side(view, left), T.corner(view, True{}, left), T.corner(view, False{}, left), a, b, zero, us)
    case False{} True{} Inr{zero}:
      no_a(half, h, T.end(view, False{}), T.end(view, True{}), T.side(view, left), T.corner(view, False{}, left), T.corner(view, True{}, left), a, b, zero, us)

def like_b(+view: M.View, one: Bool, other: Bool, +behind: Bool, +half: Nat, +h: Nat, +a: Nat, +b: Nat, like: Like(one, other, b), +us: F.Le(a, half)) ->
    F.Same(T.part(view, behind, one, half, h, a, b), T.part(view, behind, other, half, h, a, b)):
  match one other like:
    case True{} True{} _:
      A.is_same(T.part(view, behind, True{}, half, h, a, b), T.part(view, behind, True{}, half, h, a, b), {==})
    case False{} False{} _:
      A.is_same(T.part(view, behind, False{}, half, h, a, b), T.part(view, behind, False{}, half, h, a, b), {==})
    case True{} False{} Inl{no}:
      Empty.absurd(F.Same(T.part(view, behind, True{}, half, h, a, b), T.part(view, behind, False{}, half, h, a, b)), no)
    case False{} True{} Inl{no}:
      Empty.absurd(F.Same(T.part(view, behind, False{}, half, h, a, b), T.part(view, behind, True{}, half, h, a, b)), no)
    case True{} False{} Inr{zero}:
      no_b(half, h, T.end(view, behind), T.side(view, True{}), T.side(view, False{}), T.corner(view, behind, True{}), T.corner(view, behind, False{}), a, b, zero, us)
    case False{} True{} Inr{zero}:
      no_b(half, h, T.end(view, behind), T.side(view, False{}), T.side(view, True{}), T.corner(view, behind, False{}), T.corner(view, behind, True{}), a, b, zero, us)

# The floor there, by its steps from the center.
def at_place(+view: M.View, +behind: Bool, +left: Bool, +half: Nat, +h: Nat, +a: Nat, +b: Nat, +as: F.Le(a, half), +bs: F.Le(b, half)) ->
    F.Same(T.at(T.Face{h, view}, half, place(behind, half, a), place(left, half, b)), T.part(view, behind, left, half, h, a, b)):
  +u = place(behind, half, a)
  +v = place(left, half, b)
  +one = Nat.is_le(u, half)
  +other = Nat.is_le(v, half)
  %Equal.sym(Nat, L.off_center(half, u), a, A.equal(L.off_center(half, u), a, off_place(behind, half, a, as))) : F.Same(T.part(view, one, other, half, h, _, L.off_center(half, v)), T.part(view, behind, left, half, h, a, b))
  %Equal.sym(Nat, L.off_center(half, v), b, A.equal(L.off_center(half, v), b, off_place(left, half, b, bs))) : F.Same(T.part(view, one, other, half, h, a, _), T.part(view, behind, left, half, h, a, b))
  A.same([T.part(view, behind, left, half, h, a, b), T.part(view, one, other, half, h, a, b), T.part(view, behind, other, half, h, a, b)],
    [A.Even{G.L{1n}, G.L{0n}, G.V{1n}, G.V{2n}}, A.Even{G.L{1n}, G.L{0n}, G.V{2n}, G.V{0n}}], G.V{1n}, G.V{0n}, 0n,
    (like_a(view, one, behind, other, half, h, a, b, side_place(behind, half, a, as), bs),
    (like_b(view, other, left, behind, half, h, a, b, side_place(left, half, b, bs), as), Unit{})), {==})
