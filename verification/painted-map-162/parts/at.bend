import Base
import ../subject.bend as M
import ../statements.bend as L
import ./facts.bend as F
import ./linear.bend as A
import ./algebra.bend as G
import ./numbers.bend as N

# The painted floor of one tile, seen along a way: `u` steps from its back edge and `v` steps
# from its left edge.

def fact(+a: Nat, +b: Nat, le: L.AtMost(a, b)) -> F.Le(a, b):
  F.yes(Nat.is_le(a, b), le)

def gap(+a: Nat, +b: Nat, le: F.Le(a, b)) -> F.Same(Nat.add(a, Nat.sub(b, a)), b):
  A.is_same(Nat.add(a, Nat.sub(b, a)), b, N.gap(a, b, F.true(Nat.is_le(a, b), le)))

# The triangle in the statements, with `corner` for twice the height of the corner.
def triangle(+half: Nat, +h: Nat, +side: Nat, +corner: Nat, +u: Nat, +v: Nat) -> Nat:
  Nat.add(Nat.add(Nat.mul(h, Nat.sub(Nat.add(half, half), Nat.add(u, v))), Nat.mul(side, Nat.sub(u, v))), Nat.mul(corner, v))

# The same without anything taken away.
def triangle_is(+half: Nat, +h: Nat, +side: Nat, +corner: Nat, +u: Nat, +v: Nat, +vu: F.Le(v, u), +us: F.Le(u, half)) ->
    F.Same(Nat.add(triangle(half, h, side, corner, u, v), Nat.add(Nat.mul(h, Nat.add(u, v)), Nat.mul(side, v))),
      Nat.add(Nat.add(Nat.mul(h, Nat.add(half, half)), Nat.mul(side, u)), Nat.mul(corner, v))):
  +w = Nat.add(half, half)
  +t = Nat.sub(w, Nat.add(u, v))
  +g = Nat.sub(u, v)
  +room = A.le([half, u, v], [A.Hint{G.L{1n}, G.V{2n}, G.V{1n}}, A.Hint{G.L{2n}, G.V{1n}, G.V{0n}}], G.A{G.V{1n}, G.V{2n}}, G.A{G.V{0n}, G.V{0n}}, 0n, G.L{0n},
    (vu, (us, Unit{})), {==})
  A.same([h, half, side, u, corner, v, t, g], [A.Even{G.V{0n}, G.L{0n}, G.A{G.A{G.V{3n}, G.V{5n}}, G.V{6n}}, G.A{G.V{1n}, G.V{1n}}},
    A.Even{G.V{2n}, G.L{0n}, G.A{G.V{5n}, G.V{7n}}, G.V{3n}}], G.A{G.A{G.A{G.M{G.V{0n}, G.V{6n}}, G.M{G.V{2n}, G.V{7n}}}, G.M{G.V{4n}, G.V{5n}}},
    G.A{G.M{G.V{0n}, G.A{G.V{3n}, G.V{5n}}}, G.M{G.V{2n}, G.V{5n}}}}, G.A{G.A{G.M{G.V{0n}, G.A{G.V{1n}, G.V{1n}}}, G.M{G.V{2n}, G.V{3n}}}, G.M{G.V{4n}, G.V{5n}}}, 0n,
    (gap(Nat.add(u, v), Nat.add(half, half), room), (gap(v, u, vu), Unit{})), {==})

def pick_yes(b: Bool, +x: Nat, +y: Nat, yes: F.Yes(b)) -> F.Same(Bool.pick(Nat, b, x, y), x):
  match b:
    case True{}:
      A.is_same(x, x, {==})
    case False{}:
      Empty.absurd(F.Same(y, x), yes)

def pick_no(b: Bool, +x: Nat, +y: Nat, no: F.No(b)) -> F.Same(Bool.pick(Nat, b, x, y), y):
  match b:
    case True{}:
      Empty.absurd(F.Same(x, y), no)
    case False{}:
      A.is_same(y, y, {==})

# A quarter of a tile: `a` steps from the center toward `end` and `b` toward `beside`.
def quarter(+half: Nat, +h: Nat, +end: Nat, +beside: Nat, +corner: Nat, +a: Nat, +b: Nat) -> Nat:
  Bool.pick(Nat, Nat.is_le(b, a), triangle(half, h, end, corner, a, b), triangle(half, h, beside, corner, b, a))

def under(+b: Nat, +a: Nat, no: F.No(Nat.is_le(b, a))) -> F.Le(1n+a, b):
  A.less(b, a, no)

def Out(+half: Nat, +h: Nat, +end: Nat, +beside: Nat, +corner: Nat, +a: Nat, +b: Nat) -> Data:
  F.Same(Nat.add(quarter(half, h, end, beside, corner, a, b), Nat.add(Nat.mul(h, Nat.add(a, b)), Nat.mul(end, b))),
    Nat.add(Nat.add(Nat.mul(h, Nat.add(half, half)), Nat.mul(end, a)), Nat.mul(corner, b)))

def Beside(+half: Nat, +h: Nat, +end: Nat, +beside: Nat, +corner: Nat, +a: Nat, +b: Nat) -> Data:
  F.Same(Nat.add(quarter(half, h, end, beside, corner, a, b), Nat.add(Nat.mul(h, Nat.add(b, a)), Nat.mul(beside, a))),
    Nat.add(Nat.add(Nat.mul(h, Nat.add(half, half)), Nat.mul(beside, b)), Nat.mul(corner, a)))

def out(+half: Nat, +h: Nat, +end: Nat, +beside: Nat, +corner: Nat, +a: Nat, +b: Nat, +ba: F.Le(b, a), +us: F.Le(a, half)) ->
    Out(half, h, end, beside, corner, a, b):
  +y = quarter(half, h, end, beside, corner, a, b)
  +one = triangle(half, h, end, corner, a, b)
  A.same([h, half, end, a, corner, b, y, one], [A.Even{G.L{1n}, G.L{0n}, G.V{6n}, G.V{7n}},
    A.Even{G.L{1n}, G.L{0n}, G.A{G.V{7n}, G.A{G.M{G.V{0n}, G.A{G.V{3n}, G.V{5n}}}, G.M{G.V{2n}, G.V{5n}}}},
    G.A{G.A{G.M{G.V{0n}, G.A{G.V{1n}, G.V{1n}}}, G.M{G.V{2n}, G.V{3n}}}, G.M{G.V{4n}, G.V{5n}}}}],
    G.A{G.V{6n}, G.A{G.M{G.V{0n}, G.A{G.V{3n}, G.V{5n}}}, G.M{G.V{2n}, G.V{5n}}}}, G.A{G.A{G.M{G.V{0n}, G.A{G.V{1n}, G.V{1n}}}, G.M{G.V{2n}, G.V{3n}}},
    G.M{G.V{4n}, G.V{5n}}}, 0n, (pick_yes(Nat.is_le(b, a), one, triangle(half, h, beside, corner, b, a), ba), (triangle_is(half, h, end, corner, a, b, ba, us), Unit{})),
    {==})

def beside(+half: Nat, +h: Nat, +end: Nat, +beside: Nat, +corner: Nat, +a: Nat, +b: Nat, +ab: F.Le(a, b), +us: F.Le(b, half)) ->
    Beside(half, h, end, beside, corner, a, b):
  +y = quarter(half, h, end, beside, corner, a, b)
  +one = triangle(half, h, end, corner, a, b)
  +other = triangle(half, h, beside, corner, b, a)
  F.by(F.Yes(Nat.is_le(b, a)), F.No(Nat.is_le(b, a)), Beside(half, h, end, beside, corner, a, b), F.either(Nat.is_le(b, a)),
    +ba => A.same([h, half, beside, b, corner, a, y, one, end], [A.Even{G.L{1n}, G.L{0n}, G.V{6n}, G.V{7n}}, A.Even{G.A{G.V{2n}, G.V{8n}}, G.V{4n}, G.V{5n}, G.V{3n}},
      A.Even{G.L{1n}, G.L{0n}, G.A{G.V{7n}, G.A{G.M{G.V{0n}, G.A{G.V{5n}, G.V{3n}}}, G.M{G.V{8n}, G.V{3n}}}},
      G.A{G.A{G.M{G.V{0n}, G.A{G.V{1n}, G.V{1n}}}, G.M{G.V{8n}, G.V{5n}}}, G.M{G.V{4n}, G.V{3n}}}}],
      G.A{G.V{6n}, G.A{G.M{G.V{0n}, G.A{G.V{3n}, G.V{5n}}}, G.M{G.V{2n}, G.V{5n}}}}, G.A{G.A{G.M{G.V{0n}, G.A{G.V{1n}, G.V{1n}}}, G.M{G.V{2n}, G.V{3n}}},
      G.M{G.V{4n}, G.V{5n}}}, 0n, (pick_yes(Nat.is_le(b, a), one, other, ba), (A.both(a, b, ab, ba),
      (triangle_is(half, h, end, corner, a, b, ba, A.trans(a, b, half, ab, us)), Unit{}))), {==}),
    +no => A.same([h, half, beside, b, corner, a, y, other], [A.Even{G.L{1n}, G.L{0n}, G.V{6n}, G.V{7n}},
      A.Even{G.L{1n}, G.L{0n}, G.A{G.V{7n}, G.A{G.M{G.V{0n}, G.A{G.V{3n}, G.V{5n}}}, G.M{G.V{2n}, G.V{5n}}}},
      G.A{G.A{G.M{G.V{0n}, G.A{G.V{1n}, G.V{1n}}}, G.M{G.V{2n}, G.V{3n}}}, G.M{G.V{4n}, G.V{5n}}}}],
      G.A{G.V{6n}, G.A{G.M{G.V{0n}, G.A{G.V{3n}, G.V{5n}}}, G.M{G.V{2n}, G.V{5n}}}}, G.A{G.A{G.M{G.V{0n}, G.A{G.V{1n}, G.V{1n}}}, G.M{G.V{2n}, G.V{3n}}},
      G.M{G.V{4n}, G.V{5n}}}, 0n, (pick_no(Nat.is_le(b, a), one, other, no), (triangle_is(half, h, beside, corner, b, a, ab, us), Unit{})), {==}))
