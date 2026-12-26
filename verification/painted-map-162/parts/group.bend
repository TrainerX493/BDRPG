import Base
import ../map.bend as P
import ../statements.bend as L
import ./facts.bend as F
import ./linear.bend as A
import ./algebra.bend as G
import ./corner.bend as K
import ./top.bend as T
import ./jump.bend as J
import ./near.bend as D
import ./fan.bend as X

# How high the corner of a tile can be, for the tiles that ramps lead to around it.

# Twice the height of the corner: the lowest and the highest of the four together.
def Sum(+k: Nat, +p: Nat, +q: Nat, +f: Nat) -> Nat:
  Nat.add(K.least(k, p, q, f), K.most(k, p, q, f))

def sum_le(+k: Nat, +p: Nat, +q: Nat, +f: Nat, +y: Nat, +x: Nat, +low: F.Le(K.least(k, p, q, f), y), +kx: F.Le(k, x), +px: F.Le(p, x), +qx: F.Le(q, x), +fx: F.Le(f, x)) ->
    F.Le(Sum(k, p, q, f), Nat.add(y, x)):
  +c = Sum(k, p, q, f)
  +a = K.least(k, p, q, f)
  +b = K.most(k, p, q, f)
  A.le([y, x, a, b], [A.Hint{G.L{1n}, G.V{2n}, G.V{0n}}, A.Hint{G.L{1n}, G.V{3n}, G.V{1n}}], G.A{G.V{2n}, G.V{3n}}, G.A{G.V{0n}, G.V{1n}}, 0n, G.L{0n},
    (low, (K.most_all(x, k, p, q, f, kx, px, qx, fx), Unit{})), {==})

# The two sides of a corner come in one order or the other.
def Two(+k: Nat, +p: Nat, +q: Nat, +f: Nat, +top: Nat) -> Data:
  F.Both(F.Le(Sum(k, p, q, f), top), F.Le(Sum(k, q, p, f), top))

def by_own(+k: Nat, +p: Nat, +q: Nat, +f: Nat, +x: Nat, +kx: F.Le(k, x), +px: F.Le(p, x), +qx: F.Le(q, x), +fx: F.Le(f, x)) -> Two(k, p, q, f, Nat.add(k, x)):
  (sum_le(k, p, q, f, k, x, K.least1(k, p, q, f), kx, px, qx, fx), sum_le(k, q, p, f, k, x, K.least1(k, q, p, f), kx, qx, px, fx))

def by_other(+k: Nat, +p: Nat, +q: Nat, +f: Nat, +x: Nat, +kx: F.Le(k, x), +px: F.Le(p, x), +qx: F.Le(q, x), +fx: F.Le(f, x)) -> Two(k, p, q, f, Nat.add(p, x)):
  (sum_le(k, p, q, f, p, x, K.least2(k, p, q, f), kx, px, qx, fx), sum_le(k, q, p, f, p, x, K.least3(k, q, p, f), kx, qx, px, fx))

def two_up(+k: Nat, +p: Nat, +q: Nat, +f: Nat, +y: Nat, +z: Nat, two: Two(k, p, q, f, y), +yz: F.Le(y, z)) -> Two(k, p, q, f, z):
  (+one, +other) = two
  (A.trans(Sum(k, p, q, f), y, z, one, yz), A.trans(Sum(k, q, p, f), y, z, other, yz))

# Both this tile and the other one are among the four.
def with_both.on(+k: Nat, +h: Nat, +q: Nat, +f: Nat, +d: Nat, +qx: F.Le(q, Nat.add(Nat.max(h, k), d)), +fx: F.Le(f, Nat.add(Nat.max(h, k), d)), c: F.One(F.Le(h, k), F.No(Nat.is_le(h, k)))) ->
    Two(k, h, q, f, Nat.add(Nat.add(h, k), d)):
  match c:
    case Inl{+hk}:
      +t = Nat.max(h, k)
      +x = Nat.add(t, d)
      +e = J.max_is(h, k, hk)
      two_up(k, h, q, f, Nat.add(h, x), Nat.add(Nat.add(h, k), d),
        by_other(k, h, q, f, x, A.le([t, d, k], [A.Hint{G.L{1n}, G.V{2n}, G.V{0n}}], G.V{2n}, G.A{G.V{0n}, G.V{1n}}, 0n, G.V{1n}, (T.right_max(h, k), Unit{}), {==}),
          A.le([t, d, h], [A.Hint{G.L{1n}, G.V{2n}, G.V{0n}}], G.V{2n}, G.A{G.V{0n}, G.V{1n}}, 0n, G.V{1n}, (T.left_max(h, k), Unit{}), {==}), qx, fx),
        A.le([h, k, d, t], [A.Hint{G.L{1n}, G.V{3n}, G.V{1n}}], G.A{G.V{0n}, G.A{G.V{3n}, G.V{2n}}}, G.A{G.A{G.V{0n}, G.V{1n}}, G.V{2n}}, 0n, G.L{0n},
          (A.up(t, k, e), Unit{}), {==}))
    case Inr{+no}:
      +t = Nat.max(h, k)
      +x = Nat.add(t, d)
      +e = J.max_other(k, h, X.later(h, k, no))
      two_up(k, h, q, f, Nat.add(k, x), Nat.add(Nat.add(h, k), d),
        by_own(k, h, q, f, x, A.le([t, d, k], [A.Hint{G.L{1n}, G.V{2n}, G.V{0n}}], G.V{2n}, G.A{G.V{0n}, G.V{1n}}, 0n, G.V{1n}, (T.right_max(h, k), Unit{}), {==}),
          A.le([t, d, h], [A.Hint{G.L{1n}, G.V{2n}, G.V{0n}}], G.V{2n}, G.A{G.V{0n}, G.V{1n}}, 0n, G.V{1n}, (T.left_max(h, k), Unit{}), {==}), qx, fx),
        A.le([h, k, d, t], [A.Hint{G.L{1n}, G.V{3n}, G.V{0n}}], G.A{G.V{1n}, G.A{G.V{3n}, G.V{2n}}}, G.A{G.A{G.V{0n}, G.V{1n}}, G.V{2n}}, 0n, G.L{0n},
          (A.up(t, h, e), Unit{}), {==}))

def with_both(+k: Nat, +h: Nat, +q: Nat, +f: Nat, +d: Nat, +qx: F.Le(q, Nat.add(Nat.max(h, k), d)), +fx: F.Le(f, Nat.add(Nat.max(h, k), d))) -> Two(k, h, q, f, Nat.add(Nat.add(h, k), d)):
  with_both.on(k, h, q, f, d, qx, fx, F.order(h, k))

# ---------------- Which of them ramps lead to ----------------

def If(r: Bool, a: Data) -> Data:
  match r:
    case True{}:
      a
    case False{}:
      Unit

def if_yes(r: Bool, -a: Data, f: F.Yes(r) -> a) -> If(r, a):
  match r:
    case True{}:
      f(Unit{})
    case False{}:
      Unit{}

def corner(+k: Nat, +p: Nat, +q: Nat, +f: Nat, +bp: Bool, +bq: Bool, +bf: Bool) -> Nat:
  Nat.add(K.low(k, p, q, f, bp, bq, bf), K.high(k, p, q, f, bp, bq, bf))

def Under(+one: Nat, +other: Nat, +top: Nat) -> Data:
  F.Both(F.Le(one, top), F.Le(other, top))

# `k` is this tile's height and `h` that of the next one, `r1` says that a ramp joins them,
# and `one` and `other` are twice the height of the corner, for the two orders of its sides.
def Capped(r1: Bool, +k: Nat, +h: Nat, +m: Nat, +one: Nat, +other: Nat) -> Data:
  match r1:
    case True{}:
      Under(one, other, Nat.add(Nat.add(h, k), Nat.add(m, m)))
    case False{}:
      F.One(Under(one, other, Nat.add(Nat.add(k, k), Nat.add(m, m))), Under(one, other, Nat.add(Nat.add(h, k), m)))

def Ruled(+k: Nat, +h: Nat, +q: Nat, +f: Nat, +m: Nat, +r1: Bool, +r2: Bool, +r3: Bool, +r4: Bool, +r5: Bool, +r6: Bool) -> Data:
  Capped(r1, k, h, m, corner(k, h, q, f, r1 || (r2 && r3 && r4), r2 || (r1 && r5 && r6), (r1 && r5) || (r2 && r3)),
    corner(k, q, h, f, r2 || (r1 && r5 && r6), r1 || (r2 && r3 && r4), (r2 && r3) || (r1 && r5)))

def own_side(+k: Nat, +q: Nat, +f: Nat, +m: Nat, +qk: F.Le(q, Nat.add(k, m)), +fq: F.Le(f, Nat.add(k, Nat.add(m, m)))) -> Two(k, k, q, f, Nat.add(Nat.add(k, k), Nat.add(m, m))):
  +x = Nat.add(k, Nat.add(m, m))
  two_up(k, k, q, f, Nat.add(k, x), Nat.add(Nat.add(k, k), Nat.add(m, m)),
    by_own(k, k, q, f, x, A.le([k, m], Nil{}, G.V{0n}, G.A{G.V{0n}, G.A{G.V{1n}, G.V{1n}}}, 0n, G.M{G.L{2n}, G.V{1n}}, Unit{}, {==}),
      A.le([k, m], Nil{}, G.V{0n}, G.A{G.V{0n}, G.A{G.V{1n}, G.V{1n}}}, 0n, G.M{G.L{2n}, G.V{1n}}, Unit{}, {==}),
      A.le([k, m, q], [A.Hint{G.L{1n}, G.V{2n}, G.A{G.V{0n}, G.V{1n}}}], G.V{2n}, G.A{G.V{0n}, G.A{G.V{1n}, G.V{1n}}}, 0n, G.V{1n}, (qk, Unit{}), {==}), fq),
      A.le([k, m], Nil{}, G.A{G.V{0n}, G.A{G.V{0n}, G.A{G.V{1n}, G.V{1n}}}}, G.A{G.A{G.V{0n}, G.V{0n}}, G.A{G.V{1n}, G.V{1n}}}, 0n, G.L{0n}, Unit{}, {==}))

# Without a ramp between them.
def apart(+k: Nat, +h: Nat, +q: Nat, +f: Nat, +m: Nat, r2: Bool, r3: Bool, r4: Bool, +r5: Bool, +r6: Bool,
    +i2: If(r2, D.Within(k, q, m)), +i3: If(r3, D.Within(q, f, m)), +i4: If(r2, If(r4, D.Within(f, h, m)))) -> Ruled(k, h, q, f, m, False{}, r2, r3, r4, r5, r6):
  match r2 r3 r4:
    case False{} r3 r4:
      Inl{own_side(k, k, k, m, A.le([k, m], Nil{}, G.V{0n}, G.A{G.V{0n}, G.V{1n}}, 0n, G.V{1n}, Unit{}, {==}),
        A.le([k, m], Nil{}, G.V{0n}, G.A{G.V{0n}, G.A{G.V{1n}, G.V{1n}}}, 0n, G.M{G.L{2n}, G.V{1n}}, Unit{}, {==}))}
    case True{} False{} r4:
      (_, +qk) = i2
      Inl{own_side(k, q, k, m, qk, A.le([k, m], Nil{}, G.V{0n}, G.A{G.V{0n}, G.A{G.V{1n}, G.V{1n}}}, 0n, G.M{G.L{2n}, G.V{1n}}, Unit{}, {==}))}
    case True{} True{} False{}:
      (_, +qk) = i2
      (_, +fq) = i3
      Inl{own_side(k, q, f, m, qk, A.le([k, m, f, q], [A.Hint{G.L{1n}, G.V{3n}, G.A{G.V{0n}, G.V{1n}}}, A.Hint{G.L{1n}, G.V{2n}, G.A{G.V{3n}, G.V{1n}}}], G.V{2n},
        G.A{G.V{0n}, G.A{G.V{1n}, G.V{1n}}}, 0n, G.L{0n}, (qk, (fq, Unit{})), {==}))}
    case True{} True{} True{}:
      (_, +qk) = i2
      (+fh, _) = i4
      +t = Nat.max(h, k)
      Inr{with_both(k, h, q, f, m, A.le([t, m, q, k], [A.Hint{G.L{1n}, G.V{2n}, G.A{G.V{3n}, G.V{1n}}}, A.Hint{G.L{1n}, G.V{3n}, G.V{0n}}], G.V{2n},
        G.A{G.V{0n}, G.V{1n}}, 0n, G.L{0n}, (qk, (T.right_max(h, k), Unit{})), {==}), A.le([t, m, f, h],
        [A.Hint{G.L{1n}, G.V{2n}, G.A{G.V{3n}, G.V{1n}}}, A.Hint{G.L{1n}, G.V{3n}, G.V{0n}}], G.V{2n}, G.A{G.V{0n}, G.V{1n}}, 0n, G.L{0n},
        (fh, (T.left_max(h, k), Unit{})), {==}))}

def kept(+h: Nat, +k: Nat, +m: Nat) -> F.Le(k, Nat.add(Nat.max(h, k), Nat.add(m, m))):
  +t = Nat.max(h, k)
  A.le([t, m, k], [A.Hint{G.L{1n}, G.V{2n}, G.V{0n}}], G.V{2n}, G.A{G.V{0n}, G.A{G.V{1n}, G.V{1n}}}, 0n, G.M{G.L{2n}, G.V{1n}}, (T.right_max(h, k), Unit{}), {==})

def near1(+h: Nat, +k: Nat, +q: Nat, +m: Nat, +qk: F.Le(q, Nat.add(k, m))) -> F.Le(q, Nat.add(Nat.max(h, k), Nat.add(m, m))):
  +t = Nat.max(h, k)
  A.le([t, m, q, k], [A.Hint{G.L{1n}, G.V{3n}, G.V{0n}}, A.Hint{G.L{1n}, G.V{2n}, G.A{G.V{3n}, G.V{1n}}}], G.V{2n}, G.A{G.V{0n}, G.A{G.V{1n}, G.V{1n}}}, 0n, G.V{1n},
    (T.right_max(h, k), (qk, Unit{})), {==})

def near2(+h: Nat, +k: Nat, +q: Nat, +f: Nat, +m: Nat, +qk: F.Le(q, Nat.add(k, m)), +fq: F.Le(f, Nat.add(q, m))) -> F.Le(f, Nat.add(Nat.max(h, k), Nat.add(m, m))):
  +t = Nat.max(h, k)
  A.le([t, m, f, k, q], [A.Hint{G.L{1n}, G.V{3n}, G.V{0n}}, A.Hint{G.L{1n}, G.V{4n}, G.A{G.V{3n}, G.V{1n}}}, A.Hint{G.L{1n}, G.V{2n}, G.A{G.V{4n}, G.V{1n}}}], G.V{2n},
    G.A{G.V{0n}, G.A{G.V{1n}, G.V{1n}}}, 0n, G.L{0n}, (T.right_max(h, k), (qk, (fq, Unit{}))), {==})

def far1(+h: Nat, +k: Nat, +f: Nat, +m: Nat, +fh: F.Le(f, Nat.add(h, m))) -> F.Le(f, Nat.add(Nat.max(h, k), Nat.add(m, m))):
  +t = Nat.max(h, k)
  A.le([t, m, f, h], [A.Hint{G.L{1n}, G.V{3n}, G.V{0n}}, A.Hint{G.L{1n}, G.V{2n}, G.A{G.V{3n}, G.V{1n}}}], G.V{2n}, G.A{G.V{0n}, G.A{G.V{1n}, G.V{1n}}}, 0n, G.V{1n},
    (T.left_max(h, k), (fh, Unit{})), {==})

def far2(+h: Nat, +k: Nat, +f: Nat, +q: Nat, +m: Nat, +fh: F.Le(f, Nat.add(h, m)), +qf: F.Le(q, Nat.add(f, m))) -> F.Le(q, Nat.add(Nat.max(h, k), Nat.add(m, m))):
  +t = Nat.max(h, k)
  A.le([t, m, q, h, f], [A.Hint{G.L{1n}, G.V{3n}, G.V{0n}}, A.Hint{G.L{1n}, G.V{4n}, G.A{G.V{3n}, G.V{1n}}}, A.Hint{G.L{1n}, G.V{2n}, G.A{G.V{4n}, G.V{1n}}}], G.V{2n},
    G.A{G.V{0n}, G.A{G.V{1n}, G.V{1n}}}, 0n, G.L{0n}, (T.left_max(h, k), (fh, (qf, Unit{}))), {==})

# With a ramp between them.
def joined(+k: Nat, +h: Nat, +q: Nat, +f: Nat, +m: Nat, r2: Bool, r3: Bool, +r4: Bool, r5: Bool, r6: Bool,
    +i2: If(r2, D.Within(k, q, m)), +i3: If(r3, D.Within(q, f, m)), +i5: If(r5, D.Within(h, f, m)), +i6: If(r6, D.Within(f, q, m))) -> Ruled(k, h, q, f, m, True{}, r2, r3, r4, r5, r6):
  match r2 r3 r5 r6:
    case False{} r3 False{} r6:
      with_both(k, h, k, k, Nat.add(m, m), kept(h, k, m), kept(h, k, m))
    case False{} r3 True{} False{}:
      (_, +fh) = i5
      with_both(k, h, k, f, Nat.add(m, m), kept(h, k, m), far1(h, k, f, m, fh))
    case False{} r3 True{} True{}:
      (_, +fh) = i5
      (_, +qf) = i6
      with_both(k, h, q, f, Nat.add(m, m), far2(h, k, f, q, m, fh, qf), far1(h, k, f, m, fh))
    case True{} False{} False{} r6:
      (_, +qk) = i2
      with_both(k, h, q, k, Nat.add(m, m), near1(h, k, q, m, qk), kept(h, k, m))
    case True{} True{} False{} r6:
      (_, +qk) = i2
      (_, +fq) = i3
      with_both(k, h, q, f, Nat.add(m, m), near1(h, k, q, m, qk), near2(h, k, q, f, m, qk, fq))
    case True{} False{} True{} r6:
      (_, +qk) = i2
      (_, +fh) = i5
      with_both(k, h, q, f, Nat.add(m, m), near1(h, k, q, m, qk), far1(h, k, f, m, fh))
    case True{} True{} True{} r6:
      (_, +qk) = i2
      (_, +fh) = i5
      with_both(k, h, q, f, Nat.add(m, m), near1(h, k, q, m, qk), far1(h, k, f, m, fh))

def ruled(+k: Nat, +h: Nat, +q: Nat, +f: Nat, +m: Nat, r1: Bool, +r2: Bool, +r3: Bool, +r4: Bool, +r5: Bool, +r6: Bool,
    +i2: If(r2, D.Within(k, q, m)), +i3: If(r3, D.Within(q, f, m)), +i4: If(r2, If(r4, D.Within(f, h, m))), +i5: If(r5, D.Within(h, f, m)), +i6: If(r1, If(r6, D.Within(f, q, m)))) -> Ruled(k, h, q, f, m, r1, r2, r3, r4, r5, r6):
  match r1:
    case True{}:
      joined(k, h, q, f, m, r2, r3, r4, r5, r6, i2, i3, i5, i6)
    case False{}:
      apart(k, h, q, f, m, r2, r3, r4, r5, r6, i2, i3, i4)

# ---------------- One corner ----------------

# The same for one of the two orders.
def Cap(r1: Bool, +k: Nat, +h: Nat, +m: Nat, +c: Nat) -> Data:
  match r1:
    case True{}:
      F.Le(c, Nat.add(Nat.add(h, k), Nat.add(m, m)))
    case False{}:
      F.One(F.Le(c, Nat.add(Nat.add(k, k), Nat.add(m, m))), F.Le(c, Nat.add(Nat.add(h, k), m)))

def one_of(+one: Nat, +other: Nat, +top: Nat, second: Bool, both: Under(one, other, top)) -> F.Le(Bool.pick(Nat, second, other, one), top):
  match second:
    case True{}:
      (_, a) = both
      a
    case False{}:
      (a, _) = both
      a

def one_cap(r1: Bool, +k: Nat, +h: Nat, +m: Nat, +one: Nat, +other: Nat, second: Bool, both: Capped(r1, k, h, m, one, other)) -> Cap(r1, k, h, m, Bool.pick(Nat, second, other, one)):
  match r1:
    case True{}:
      one_of(one, other, Nat.add(Nat.add(h, k), Nat.add(m, m)), second, both)
    case False{}:
      match both:
        case Inl{a}:
          Inl{one_of(one, other, Nat.add(Nat.add(k, k), Nat.add(m, m)), second, a)}
        case Inr{a}:
          Inr{one_of(one, other, Nat.add(Nat.add(h, k), m), second, a)}
