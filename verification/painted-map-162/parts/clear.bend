import Base
import ../../highest-support-162/order.bend as O
import ../map.bend as P
import ../statements.bend as L
import ./facts.bend as F
import ./linear.bend as A
import ./algebra.bend as G
import ./numbers.bend as N
import ./logic.bend as B
import ./touch.bend as D

# Nothing is ever in the way of a player who stands on the highest floor. This follows from the
# statements alone. The model isn't used here.

# ---------------- What is inside the body is under it ----------------

def Strict(+a: Nat, +b: Nat, +body: Nat) -> Data:
  F.Both(F.Le(1n+a, Nat.add(b, body)), F.Le(1n+b, Nat.add(a, body)))

def strict(-a: Nat, -b: Nat, -body: Nat, within: L.Within(a, b, body)) -> Strict(a, b, body):
  (one, other) = within
  (F.yes(Nat.is_le(1n+a, Nat.add(b, body)), one), F.yes(Nat.is_le(1n+b, Nat.add(a, body)), other))

def near(+a: Nat, +b: Nat, +body: Nat, within: Strict(a, b, body)) -> L.Near(a, b, body):
  (+one, +other) = within
  (F.true(Nat.is_le(a, Nat.add(b, body)), A.le([b, body, a], [A.Hint{G.L{1n}, G.A{G.L{1n}, G.V{2n}}, G.A{G.V{0n}, G.V{1n}}}], G.V{2n}, G.A{G.V{0n}, G.V{1n}}, 0n, G.L{1n},
    (one, Unit{}), {==})), F.true(Nat.is_le(b, Nat.add(a, body)), A.le([a, body, b], [A.Hint{G.L{1n}, G.A{G.L{1n}, G.V{2n}}, G.A{G.V{0n}, G.V{1n}}}], G.V{2n},
    G.A{G.V{0n}, G.V{1n}}, 0n, G.L{1n}, (other, Unit{}), {==})))

# The facts about a place inside the body.
def In(+plan: P.Plan, +half: Nat, +body: Nat, +cx: Nat, +cz: Nat, +x: Nat, +z: Nat, +p: Nat, +q: Nat) -> Data:
  +w = Nat.add(half, half)
  F.Both(F.Yes(P.painted(plan, P.Spot{x, z})), F.Both(F.Le(p, w), F.Both(F.Le(q, w), F.Both(Strict(Nat.add(Nat.mul(x, w), p), cx, body), Strict(Nat.add(Nat.mul(z, w), q), cz, body)))))

def in_of(+plan: P.Plan, +half: Nat, -body: Nat, -cx: Nat, -cz: Nat, +x: Nat, +z: Nat, +p: Nat, +q: Nat, inside: L.Inside(plan, half, body, P.Spot{cx, cz}, P.Spot{x, z}, p, q)) ->
    In(plan, half, body, cx, cz, x, z, p, q):
  (painted, ((px, qz), (one, other))) = inside
  +w = Nat.add(half, half)
  (F.yes(P.painted(plan, P.Spot{x, z}), painted), (F.yes(Nat.is_le(p, w), px), (F.yes(Nat.is_le(q, w), qz),
    (strict(Nat.add(Nat.mul(x, w), p), cx, body, one), strict(Nat.add(Nat.mul(z, w), q), cz, body, other)))))

def under(+plan: P.Plan, +half: Nat, +body: Nat, +cx: Nat, +cz: Nat, +x: Nat, +z: Nat, +p: Nat, +q: Nat, in: In(plan, half, body, cx, cz, x, z, p, q)) ->
    L.Under(plan, half, body, P.Spot{cx, cz}, P.Spot{x, z}, p, q):
  (+painted, (+px, (+qz, (+one, +other)))) = in
  +w = Nat.add(half, half)
  (F.true(P.painted(plan, P.Spot{x, z}), painted), ((F.true(Nat.is_le(p, w), px), F.true(Nat.is_le(q, w), qz)), (near(Nat.add(Nat.mul(x, w), p), cx, body, one), near(Nat.add(Nat.mul(z, w), q), cz, body, other))))

# ---------------- A tile that the body only touches has no place inside it ----------------

def low_side(+c: Nat, +t: Nat, +w: Nat, +p: Nat, +body: Nat, e: F.Same(Nat.add(c, body), Nat.mul(t, w)), in: Strict(Nat.add(Nat.mul(t, w), p), c, body)) -> Empty:
  (+one, _) = in
  +e = e
  A.le([c, body, t, w, p], [A.Hint{G.L{1n}, G.A{G.V{0n}, G.V{1n}}, G.M{G.V{2n}, G.V{3n}}},
    A.Hint{G.L{1n}, G.A{G.L{1n}, G.A{G.M{G.V{2n}, G.V{3n}}, G.V{4n}}}, G.A{G.V{0n}, G.V{1n}}}], G.L{1n}, G.L{0n}, 0n, G.V{4n},
    (A.up(Nat.add(c, body), Nat.mul(t, w), e), (one, Unit{})), {==})

def high_side(+c: Nat, +t: Nat, +w: Nat, +p: Nat, +body: Nat, +e: F.Same(c, Nat.add(Nat.add(Nat.mul(t, w), w), body)), +pw: F.Le(p, w), in: Strict(Nat.add(Nat.mul(t, w), p), c, body)) -> Empty:
  (_, +other) = in
  A.le([c, t, w, body, p], [A.Hint{G.L{1n}, G.A{G.A{G.M{G.V{1n}, G.V{2n}}, G.V{2n}}, G.V{3n}}, G.V{0n}},
    A.Hint{G.L{1n}, G.A{G.L{1n}, G.V{0n}}, G.A{G.A{G.M{G.V{1n}, G.V{2n}}, G.V{4n}}, G.V{3n}}}, A.Hint{G.L{1n}, G.V{4n}, G.V{2n}}], G.L{1n}, G.L{0n}, 0n, G.L{0n},
    (A.down(c, Nat.add(Nat.add(Nat.mul(t, w), w), body), e), (other, (pw, Unit{}))), {==})

def not_touched.on(+half: Nat, +body: Nat, +cx: Nat, +cz: Nat, +x: Nat, +z: Nat, +p: Nat, +q: Nat, +px: F.Le(p, Nat.add(half, half)), +qz: F.Le(q, Nat.add(half, half)),
    some: D.One(Nat.is_eq(Nat.add(cx, body), Nat.mul(x, Nat.add(half, half))), Nat.is_eq(cx, Nat.add(Nat.add(Nat.mul(x, Nat.add(half, half)), Nat.add(half, half)), body)),
      Nat.is_eq(Nat.add(cz, body), Nat.mul(z, Nat.add(half, half))), Nat.is_eq(cz, Nat.add(Nat.add(Nat.mul(z, Nat.add(half, half)), Nat.add(half, half)), body))),
    +one: Strict(Nat.add(Nat.mul(x, Nat.add(half, half)), p), cx, body), +other: Strict(Nat.add(Nat.mul(z, Nat.add(half, half)), q), cz, body)) -> Empty:
  match some:
    case Inl{e}:
      low_side(cx, x, Nat.add(half, half), p, body, F.yes(Nat.is_eq(Nat.add(cx, body), Nat.mul(x, Nat.add(half, half))), e), one)
    case Inr{Inl{e}}:
      high_side(cx, x, Nat.add(half, half), p, body, F.yes(Nat.is_eq(cx, Nat.add(Nat.add(Nat.mul(x, Nat.add(half, half)), Nat.add(half, half)), body)), e), px, one)
    case Inr{Inr{Inl{e}}}:
      low_side(cz, z, Nat.add(half, half), q, body, F.yes(Nat.is_eq(Nat.add(cz, body), Nat.mul(z, Nat.add(half, half))), e), other)
    case Inr{Inr{Inr{e}}}:
      high_side(cz, z, Nat.add(half, half), q, body, F.yes(Nat.is_eq(cz, Nat.add(Nat.add(Nat.mul(z, Nat.add(half, half)), Nat.add(half, half)), body)), e), qz, other)

def not_touched(+plan: P.Plan, +half: Nat, +body: Nat, +cx: Nat, +cz: Nat, +x: Nat, +z: Nat, +p: Nat, +q: Nat, in: In(plan, half, body, cx, cz, x, z, p, q),
    touch: B.Yes(L.touches(half, body, P.Spot{cx, cz}, P.Spot{x, z}))) -> Empty:
  (_, (+px, (+qz, (+one, +other)))) = in
  +w = Nat.add(half, half)
  not_touched.on(half, body, cx, cz, x, z, p, q, px, qz, D.one_of(Nat.is_eq(Nat.add(cx, body), Nat.mul(x, w)), Nat.is_eq(cx, Nat.add(Nat.add(Nat.mul(x, w), w), body)),
    Nat.is_eq(Nat.add(cz, body), Nat.mul(z, w)), Nat.is_eq(cz, Nat.add(Nat.add(Nat.mul(z, w), w), body)), touch), one, other)

# ---------------- So it isn't above the feet ----------------

def too_high(+y: Nat, +f: Nat, +above: F.Le(1n+y, f), below: L.AtMost(f, y)) -> Empty:
  +less = F.yes(Nat.is_le(f, y), below)
  A.le([y, f], [A.Hint{G.L{1n}, G.A{G.L{1n}, G.V{0n}}, G.V{1n}}, A.Hint{G.L{1n}, G.V{1n}, G.V{0n}}], G.L{1n}, G.L{0n}, 0n, G.L{0n}, (above, (less, Unit{})), {==})

def on_lift.or(+plan: P.Plan, +half: Nat, +body: Nat, +cx: Nat, +cz: Nat, +x: Nat, +z: Nat, +p: Nat, +q: Nat, +y: Nat, +low: Nat, +t: P.Spot, +in: In(plan, half, body, cx, cz, x, z, p, q),
    +above: F.Le(1n+y, L.floor(plan, P.Spot{x, z}, half, p, q)), +ly: F.Le(low, y), c: Or(B.Yes(P.same_spot(P.Spot{x, z}, t)), B.No(P.same_spot(P.Spot{x, z}, t))),
    touch: B.Yes(L.touches(half, body, P.Spot{cx, cz}, t)),
    beside: @u: P.Spot -> @p: Nat -> @q: Nat -> B.No(P.same_spot(u, t)) -> L.Under(plan, half, body, P.Spot{cx, cz}, u, p, q) -> L.AtMost(L.floor(plan, u, half, p, q), low)) -> Empty:
  match c:
    case Inl{yes}:
      not_touched(plan, half, body, cx, cz, x, z, p, q, in,
        %Equal.sym(P.Spot, P.Spot{x, z}, t, B.same_spot(P.Spot{x, z}, t, yes)) : B.Yes(L.touches(half, body, P.Spot{cx, cz}, _))
          touch)
    case Inr{no}:
      +f = L.floor(plan, P.Spot{x, z}, half, p, q)
      too_high(y, f, above, O.trans(f, low, y, beside(P.Spot{x, z}, p, q, no, under(plan, half, body, cx, cz, x, z, p, q, in)), F.true(Nat.is_le(low, y), ly)))

def on_lift(+plan: P.Plan, +half: Nat, +body: Nat, +cx: Nat, +cz: Nat, +x: Nat, +z: Nat, +p: Nat, +q: Nat, +y: Nat, +low: Nat, +high: Nat, +in: In(plan, half, body, cx, cz, x, z, p, q),
    +above: F.Le(1n+y, L.floor(plan, P.Spot{x, z}, half, p, q)), +ly: F.Le(low, y), lifted: L.Lifted(plan, half, body, P.Spot{cx, cz}, low, high)) -> Empty:
  (+t, (touch, (_, ((_, beside), _)))) = lifted
  on_lift.or(plan, half, body, cx, cz, x, z, p, q, y, low, t, in, above, ly, B.either(P.same_spot(P.Spot{x, z}, t)), touch, beside)

def blocked(+plan: P.Plan, +half: Nat, +body: Nat, +cx: Nat, +cz: Nat, +x: Nat, +z: Nat, +p: Nat, +q: Nat, +y: Nat, +in: In(plan, half, body, cx, cz, x, z, p, q),
    +above: F.Le(1n+y, L.floor(plan, P.Spot{x, z}, half, p, q)), feet: L.Feet(plan, half, body, P.Spot{cx, cz}, y)) -> Empty:
  match feet:
    case Inl{(_, all)}:
      too_high(y, L.floor(plan, P.Spot{x, z}, half, p, q), above, all(P.Spot{x, z}, p, q, under(plan, half, body, cx, cz, x, z, p, q, in)))
    case Inr{(+low, (+high, (lifted, (ly, _))))}:
      on_lift(plan, half, body, cx, cz, x, z, p, q, y, low, high, in, above, F.yes(Nat.is_le(low, y), ly), lifted)

def not_in_way.at(+plan: P.Plan, +half: Nat, +body: Nat, +tall: Nat, +cx: Nat, +cz: Nat, +y: Nat, t: P.Spot, +p: Nat, +q: Nat, inside: L.Inside(plan, half, body, P.Spot{cx, cz}, t, p, q),
    above: L.AtMost(1n+y, L.floor(plan, t, half, p, q)), feet: L.Feet(plan, half, body, P.Spot{cx, cz}, y)) -> Empty:
  match t:
    case P.Spot{+x, +z}:
      blocked(plan, half, body, cx, cz, x, z, p, q, y, in_of(plan, half, body, cx, cz, x, z, p, q, inside), F.yes(Nat.is_le(1n+y, L.floor(plan, P.Spot{x, z}, half, p, q)), above), feet)

def not_in_way(+plan: P.Plan, +half: Nat, +body: Nat, +tall: Nat, c: P.Spot, +y: Nat, feet: L.Feet(plan, half, body, c, y), way: L.InTheWay(plan, half, body, tall, c, y)) -> Empty:
  match c:
    case P.Spot{+cx, +cz}:
      (+t, (+p, (+q, (inside, (above, _))))) = way
      not_in_way.at(plan, half, body, tall, cx, cz, y, t, p, q, inside, above, feet)

def clear(+plan: P.Plan, +s: P.Spot, +ahead: P.Side, +half: Nat, +body: Nat, +tall: Nat) -> L.Clear(plan, s, ahead, half, body, tall):
  +gone => _ => +y => feet => way => not_in_way(plan, half, body, tall, L.center(s, half, P.Walking{ahead, gone}), y, feet, way)
