import Base
import ../../highest-support-162/subject.bend as S
import ../../highest-support-162/order.bend as O
import ../../painted-map-162/map.bend as P
import ../../painted-map-162/subject.bend as M
import ../../painted-map-162/statements.bend as L
import ../../painted-map-162/proof.bend as Q
import ../../painted-map-162/parts/facts.bend as F
import ../../painted-map-162/parts/linear.bend as A
import ../../painted-map-162/parts/algebra.bend as G
import ../../painted-map-162/parts/under.bend as U
import ../../painted-map-162/parts/way.bend as V
import ../../painted-map-162/parts/walk.bend as K
import ../../painted-map-162/parts/tile.bend as I
import ../../painted-map-162/parts/top.bend as T
import ../../painted-map-162/parts/corner.bend as X
import ../../painted-map-162/parts/jump.bend as J
import ../../painted-map-162/parts/ledge.bend as D
import ../../painted-map-162/parts/rise.bend as R
import ../../painted-map-162/parts/room.bend as W
import ../statements.bend as Z
import ../../painted-map-162/parts/at.bend as Y
import ./bits.bend as B
import ./level.bend as H

# The heights of the feet in the statements are those from just before a place to just after it.

# ---------------- The highest floor ----------------

def value_higher(m: Maybe<&2, Nat>, n: Maybe<&2, Nat>) -> {H.value(S.higher(m, n)) == Nat.max(H.value(m), H.value(n)) : Nat}:
  match m n:
    case None{} None{}:
      {==}
    case None{} Some{y}:
      {==}
    case Some{0n} None{}:
      {==}
    case Some{1n+y} None{}:
      {==}
    case Some{y} Some{z}:
      {==}

def kept_low(b: Bool, +m: Maybe<&2, Nat>) -> F.Le(H.value(J.kept(b, m)), H.value(m)):
  match b:
    case True{}:
      A.refl(H.value(m))
    case False{}:
      F.yes(Nat.is_le(0n, H.value(m)), O.zero_le(H.value(m)))

# A tile that isn't there counts as height 0.
def kept_all(b: Bool, +m: Maybe<&2, Nat>, none: F.No(b) -> {m == None{} : Maybe<&2, Nat>}) -> F.Le(H.value(m), H.value(J.kept(b, m))):
  match b:
    case True{}:
      A.refl(H.value(m))
    case False{}:
      %Equal.sym(Maybe<&2, Nat>, m, None{}, none(Unit{})) : F.Le(H.value(_), 0n)
      Unit{}

# Just before or just after, only the tiles that count then.
def part_low(+a: Bool, +b: Bool, +m: Maybe<&2, Nat>, +n: Maybe<&2, Nat>) -> F.Le(H.value(J.early(a, b, m, n)), Nat.max(H.value(m), H.value(n))):
  +y = H.value(m)
  +z = H.value(n)
  +u = H.value(J.kept(a, m))
  +v = H.value(J.kept(b, n))
  %Equal.sym(Nat, H.value(S.higher(J.kept(a, m), J.kept(b, n))), Nat.max(u, v), value_higher(J.kept(a, m), J.kept(b, n))) : F.Le(_, Nat.max(y, z))
  X.high_both(Nat.max(y, z), u, v, A.trans(u, y, Nat.max(y, z), kept_low(a, m), T.left_max(y, z)), A.trans(v, z, Nat.max(y, z), kept_low(b, n), T.right_max(y, z)))

def part_one(+a: Bool, +b: Bool, +m: Maybe<&2, Nat>, +n: Maybe<&2, Nat>, none: F.No(a) -> {m == None{} : Maybe<&2, Nat>}) -> F.Le(H.value(m), H.value(J.early(a, b, m, n))):
  +u = H.value(J.kept(a, m))
  +v = H.value(J.kept(b, n))
  %Equal.sym(Nat, H.value(S.higher(J.kept(a, m), J.kept(b, n))), Nat.max(u, v), value_higher(J.kept(a, m), J.kept(b, n))) : F.Le(H.value(m), _)
  A.trans(H.value(m), u, Nat.max(u, v), kept_all(a, m, none), T.left_max(u, v))

def part_two(+a: Bool, +b: Bool, +m: Maybe<&2, Nat>, +n: Maybe<&2, Nat>, none: F.No(b) -> {n == None{} : Maybe<&2, Nat>}) -> F.Le(H.value(n), H.value(J.early(a, b, m, n))):
  +u = H.value(J.kept(a, m))
  +v = H.value(J.kept(b, n))
  %Equal.sym(Nat, H.value(S.higher(J.kept(a, m), J.kept(b, n))), Nat.max(u, v), value_higher(J.kept(a, m), J.kept(b, n))) : F.Le(H.value(n), _)
  A.trans(H.value(n), v, Nat.max(u, v), kept_all(b, n, none), T.right_max(u, v))

# Both together are the highest of all.
def whole(+a: Bool, +b: Bool, +a2: Bool, +b2: Bool, +m: Maybe<&2, Nat>, +n: Maybe<&2, Nat>, none: F.No(a) -> {m == None{} : Maybe<&2, Nat>}, none2: F.No(b2) -> {n == None{} : Maybe<&2, Nat>}) ->
    {H.value(S.higher(m, n)) == Nat.max(H.value(J.early(a, b, m, n)), H.value(J.early(a2, b2, m, n))) : Nat}:
  +y = H.value(m)
  +z = H.value(n)
  +p = H.value(J.early(a, b, m, n))
  +q = H.value(J.early(a2, b2, m, n))
  %Equal.sym(Nat, H.value(S.higher(m, n)), Nat.max(y, z), value_higher(m, n)) : {_ == Nat.max(p, q) : Nat}
  A.equal(Nat.max(y, z), Nat.max(p, q), A.both(Nat.max(y, z), Nat.max(p, q),
    X.high_both(Nat.max(p, q), y, z, A.trans(y, p, Nat.max(p, q), part_one(a, b, m, n, none), T.left_max(p, q)), A.trans(z, q, Nat.max(p, q), part_two(a2, b2, m, n, none2), T.right_max(p, q))),
    X.high_both(Nat.max(y, z), p, q, part_low(a, b, m, n), part_low(a2, b2, m, n))))

# ---------------- A tile that isn't under the body ----------------

def no_top(m: Maybe<&2, Nat>, +plan: P.Plan, +x_axis: Bool, +second: Bool, +a: Nat, +b: Nat, +half: Nat, +body: Nat, +g: Nat, tops: V.Tops(plan, x_axis, second, a, b, half, body, Nat.add(half, g), m),
    never: @u: Nat -> I.Along(U.start(second, half), half, body, Nat.sub(Nat.add(half, g), body), u) -> Empty) -> {m == None{} : Maybe<&2, Nat>}:
  match m:
    case None{}:
      {==}
    case Some{y}:
      ((u, (_, ((along, _), _))), _) = tops
      Empty.absurd({Some{y} == None{} : Maybe<&2, Nat>}, never(u, along))

def tops(+plan: P.Plan, +x_axis: Bool, +second: Bool, +a: Nat, +b: Nat, +half: Nat, +body: Nat, +g: Nat, +fits: F.Le(1n+body, half)) -> V.Tops(plan, x_axis, second, a, b, half, body, Nat.add(half, g), W.top(plan, x_axis, second, a, b, half, body, g)):
  V.tops(plan, x_axis, second, a, b, half, body, Nat.add(half, g), V.narrow(half, body, F.true(Nat.is_le(1n+body, half), fits)))

def back_gap(+half: Nat, +body: Nat, +g: Nat, +fits: F.Le(1n+body, half)) -> F.Same(Nat.add(body, Nat.sub(Nat.add(half, g), body)), Nat.add(half, g)):
  Y.gap(body, Nat.add(half, g), A.le([half, g, body], [A.Hint{G.L{1n}, G.A{G.L{1n}, G.V{2n}}, G.V{0n}}], G.V{2n}, G.A{G.V{0n}, G.V{1n}}, 0n, G.A{G.L{1n}, G.V{1n}},
    (fits, Unit{}), {==}))

def left_first(+half: Nat, +body: Nat, +g: Nat, +fits: F.Le(1n+body, half), +no: F.No(Nat.is_le(g, Nat.add(half, body))), +u: Nat, along: I.Along(0n, half, body, Nat.sub(Nat.add(half, g), body), u)) -> Empty:
  (on, (from, _)) = along
  +back = Nat.sub(Nat.add(half, g), body)
  A.le([body, back, half, g, u], [A.Hint{G.L{1n}, G.A{G.V{2n}, G.V{3n}}, G.A{G.V{0n}, G.V{1n}}}, A.Hint{G.L{1n}, G.V{4n}, G.A{G.V{2n}, G.V{2n}}},
    A.Hint{G.L{1n}, G.V{1n}, G.V{4n}}, A.Hint{G.L{1n}, G.A{G.L{1n}, G.A{G.V{2n}, G.V{0n}}}, G.V{3n}}], G.L{1n}, G.L{0n}, 0n, G.L{0n},
    (A.down(Nat.add(body, back), Nat.add(half, g), back_gap(half, body, g, fits)), (F.yes(Nat.is_le(u, Nat.add(half, half)), on),
    (F.yes(Nat.is_le(back, u), from), (B.more(g, Nat.add(half, body), no), Unit{})))), {==})

def before_second(+half: Nat, +body: Nat, +g: Nat, +fits: F.Le(1n+body, half), +no: F.No(Nat.is_le(half, Nat.add(g, body))), +u: Nat, along: I.Along(Nat.add(half, half), half, body, Nat.sub(Nat.add(half, g), body), u)) -> Empty:
  (_, (_, to)) = along
  +back = Nat.sub(Nat.add(half, g), body)
  A.le([body, back, half, g, u], [A.Hint{G.L{1n}, G.A{G.V{0n}, G.V{1n}}, G.A{G.V{2n}, G.V{3n}}},
    A.Hint{G.L{1n}, G.A{G.A{G.V{2n}, G.V{2n}}, G.V{4n}}, G.A{G.V{1n}, G.A{G.V{0n}, G.V{0n}}}}, A.Hint{G.L{1n}, G.A{G.L{1n}, G.A{G.V{3n}, G.V{0n}}}, G.V{2n}}], G.L{1n},
    G.L{0n}, 0n, G.V{4n}, (A.up(Nat.add(body, back), Nat.add(half, g), back_gap(half, body, g, fits)),
    (F.yes(Nat.is_le(Nat.add(Nat.add(half, half), u), Nat.add(back, Nat.add(body, body))), to), (B.more(half, Nat.add(g, body), no), Unit{}))), {==})

# ---------------- So the higher of the two is the highest floor ----------------

def both(+plan: P.Plan, +x_axis: Bool, +a: Nat, +b: Nat, +half: Nat, +body: Nat, +g: Nat) -> Maybe<&2, Nat>:
  S.higher(W.top(plan, x_axis, False{}, a, b, half, body, g), W.top(plan, x_axis, True{}, a, b, half, body, g))

def high(+plan: P.Plan, +x_axis: Bool, +a: Nat, +b: Nat, +half: Nat, +body: Nat, +g: Nat) -> Nat:
  Nat.max(H.before(plan, x_axis, a, b, half, body, g), H.after(plan, x_axis, a, b, half, body, g))

def low(+plan: P.Plan, +x_axis: Bool, +a: Nat, +b: Nat, +half: Nat, +body: Nat, +g: Nat) -> Nat:
  Nat.min(H.before(plan, x_axis, a, b, half, body, g), H.after(plan, x_axis, a, b, half, body, g))

def high_is(+plan: P.Plan, +x_axis: Bool, +a: Nat, +b: Nat, +half: Nat, +body: Nat, +g: Nat, +fits: F.Le(1n+body, half)) -> {H.value(both(plan, x_axis, a, b, half, body, g)) == high(plan, x_axis, a, b, half, body, g) : Nat}:
  +xs = H.one(plan, x_axis, a, b, half, body)
  +ys = H.two(plan, x_axis, a, b, half, body)
  +back = Nat.sub(Nat.add(half, g), body)
  +width = Nat.add(back, Nat.add(body, body))
  +far = Nat.add(half, body)
  +front = Nat.add(g, body)
  +y = W.top(plan, x_axis, False{}, a, b, half, body, g)
  +z = W.top(plan, x_axis, True{}, a, b, half, body, g)
  %Equal.sym(Maybe<&2, Nat>, M.before(xs, ys, half, body, g), J.early(Nat.is_le(g, far), Nat.is_lt(half, front), y, z), R.scan_both(Nat.is_le(g, far), Nat.is_lt(half, front), xs, ys, back, width)) :
    {H.value(S.higher(y, z)) == Nat.max(H.value(_), H.after(plan, x_axis, a, b, half, body, g)) : Nat}
  %Equal.sym(Maybe<&2, Nat>, M.after(xs, ys, half, body, g), J.early(Nat.is_lt(g, far), Nat.is_le(half, front), y, z), R.scan_both(Nat.is_lt(g, far), Nat.is_le(half, front), xs, ys, back, width)) :
    {H.value(S.higher(y, z)) == Nat.max(H.value(J.early(Nat.is_le(g, far), Nat.is_lt(half, front), y, z)), H.value(_)) : Nat}
  whole(Nat.is_le(g, far), Nat.is_lt(half, front), Nat.is_lt(g, far), Nat.is_le(half, front), y, z,
    +no => no_top(y, plan, x_axis, False{}, a, b, half, body, g, tops(plan, x_axis, False{}, a, b, half, body, g, fits), +u => along => left_first(half, body, g, fits, no, u, along)),
    +no => no_top(z, plan, x_axis, True{}, a, b, half, body, g, tops(plan, x_axis, True{}, a, b, half, body, g, fits), +u => along => before_second(half, body, g, fits, no, u, along)))

def highest_value(+plan: P.Plan, +half: Nat, +body: Nat, +c: P.Spot, m: Maybe<&2, Nat>, found: K.Is(plan, half, body, c, m)) -> L.Highest(plan, half, body, c, H.value(m)):
  match m:
    case Some{+y}:
      found
    case None{}:
      Empty.absurd(L.Highest(plan, half, body, c, 0n), found)

def highest_at(+plan: P.Plan, +x_axis: Bool, +a: Nat, +b: Nat, +half: Nat, +body: Nat, +g: Nat, +on: F.Le(g, Nat.add(half, half)), +fits: F.Le(1n+body, half), paints: D.Paints(plan, x_axis, a, b)) ->
    L.Highest(plan, half, body, D.Center(x_axis, a, b, half, g), high(plan, x_axis, a, b, half, body, g)):
  (+one, +two) = paints
  +c = D.Center(x_axis, a, b, half, g)
  +m = Nat.add(half, g)
  +back = Nat.sub(m, body)
  +narrow = Nat.is_le(1n+body, half)
  +thin = A.le([half, body], [A.Hint{G.L{1n}, G.A{G.L{1n}, G.V{1n}}, G.V{0n}}], G.V{1n}, G.V{0n}, 0n, G.L{1n}, (fits, Unit{}), {==})
  %high_is(plan, x_axis, a, b, half, body, g, fits) : L.Highest(plan, half, body, c, _)
  highest_value(plan, half, body, c, both(plan, x_axis, a, b, half, body, g),
    %V.scan_append(H.one(plan, x_axis, a, b, half, body), H.two(plan, x_axis, a, b, half, body), back, Nat.add(back, Nat.add(body, body))) : K.Is(plan, half, body, c, _)
    K.way(plan, x_axis, a, b, half, body, m, F.true(P.painted(plan, V.tile_spot(x_axis, False{}, a, b)), one), F.true(P.painted(plan, V.tile_spot(x_axis, True{}, a, b)), two),
      K.room_at(half, body, g, F.true(Nat.is_le(g, Nat.add(half, half)), on), (F.true(narrow, fits), F.true(narrow, fits))), (F.true(Nat.is_le(body, half), thin), F.true(Nat.is_le(body, half), thin))))

# ---------------- The feet ----------------

def heights_is(+plan: P.Plan, +x_axis: Bool, +a: Nat, +b: Nat, +half: Nat, +body: Nat, +g: Nat, +on: F.Le(g, Nat.add(half, half)), +fits: F.Le(1n+body, half)) ->
    {R.OnWay(plan, x_axis, a, b, half, body, g) == M.real(Some{P.Lift{low(plan, x_axis, a, b, half, body, g), high(plan, x_axis, a, b, half, body, g)}}) : Maybe<&2, P.Lift>}:
  Equal.cong(Maybe<&2, P.Lift>, Maybe<&2, P.Lift>, h => M.real(h), M.heights_at(H.one(plan, x_axis, a, b, half, body), H.two(plan, x_axis, a, b, half, body), half, body, g),
    Some{P.Lift{low(plan, x_axis, a, b, half, body, g), high(plan, x_axis, a, b, half, body, g)}}, H.passed_is(plan, x_axis, a, b, half, body, False{}, g, fits, on))

def Between(+plan: P.Plan, +x_axis: Bool, +a: Nat, +b: Nat, +half: Nat, +body: Nat, +g: Nat, +y: Nat) -> Data:
  F.Both(F.Le(low(plan, x_axis, a, b, half, body, g), y), F.Le(y, high(plan, x_axis, a, b, half, body, g)))

def low_high(+y: Nat, +z: Nat) -> F.Le(Nat.min(y, z), Nat.max(y, z)):
  A.trans(Nat.min(y, z), y, Nat.max(y, z), X.low_left(y, z), T.left_max(y, z))

def lifted_low(+x: Nat, +y: Nat, +low: Nat, +high: Nat, +z: Nat, rise: J.rise(x, y, low, high), +up: F.Le(low, z), +down: F.Le(z, high)) -> F.Both(F.Le(x, z), F.Le(z, y)):
  (+one, (+two, _)) = rise
  (A.le([z, x, low], [A.Hint{G.L{1n}, G.V{1n}, G.V{2n}}, A.Hint{G.L{1n}, G.V{2n}, G.V{0n}}], G.V{1n}, G.V{0n}, 0n, G.L{0n}, (A.up(x, low, one), (up, Unit{})), {==}),
    A.le([y, z, high], [A.Hint{G.L{1n}, G.V{2n}, G.V{0n}}, A.Hint{G.L{1n}, G.V{1n}, G.V{2n}}], G.V{1n}, G.V{0n}, 0n, G.L{0n}, (A.down(y, high, two), (down, Unit{})),
    {==}))

def feet_between(+plan: P.Plan, +x_axis: Bool, +a: Nat, +b: Nat, +half: Nat, +body: Nat, +g: Nat, +y: Nat, +on: F.Le(g, Nat.add(half, half)), +fits: F.Le(1n+body, half), +paints: D.Paints(plan, x_axis, a, b),
    feet: Z.Feet(plan, half, body, D.Center(x_axis, a, b, half, g), y)) -> Between(plan, x_axis, a, b, half, body, g, y):
  match feet:
    case Inl{highest}:
      +c = D.Center(x_axis, a, b, half, g)
      +h = high(plan, x_axis, a, b, half, body, g)
      +l = low(plan, x_axis, a, b, half, body, g)
      +same = A.is_same(y, h, Q.only_height(plan, half, body, c, y, h, highest, highest_at(plan, x_axis, a, b, half, body, g, on, fits, paints)))
      +lh = low_high(H.before(plan, x_axis, a, b, half, body, g), H.after(plan, x_axis, a, b, half, body, g))
      (A.le([y, l, h], [A.Hint{G.L{1n}, G.V{2n}, G.V{0n}}, A.Hint{G.L{1n}, G.V{1n}, G.V{2n}}], G.V{1n}, G.V{0n}, 0n, G.L{0n}, (A.down(y, h, same), (lh, Unit{})), {==}),
        A.up(y, h, same))
    case Inr{lifted}:
      (+from, (+to, (lift, (up, down)))) = lifted
      +h = high(plan, x_axis, a, b, half, body, g)
      +l = low(plan, x_axis, a, b, half, body, g)
      lifted_low(l, h, from, to, y,
        J.lifted(l, h, from, to,
          %heights_is(plan, x_axis, a, b, half, body, g, on, fits) : {_ == Some{P.Lift{from, to}} : Maybe<&2, P.Lift>}
          R.ledge_says(plan, x_axis, a, b, half, body, g, from, to, fits, D.ends(plan, x_axis, a, b, half, body, g, from, to, on, fits, paints, lift))),
        F.yes(Nat.is_le(from, y), up), F.yes(Nat.is_le(y, to), down))

def between_feet.on(+plan: P.Plan, +x_axis: Bool, +a: Nat, +b: Nat, +half: Nat, +body: Nat, +g: Nat, +y: Nat, +on: F.Le(g, Nat.add(half, half)), +fits: F.Le(1n+body, half), +paints: D.Paints(plan, x_axis, a, b),
    +up: F.Le(low(plan, x_axis, a, b, half, body, g), y), +down: F.Le(y, high(plan, x_axis, a, b, half, body, g)),
    c: F.One(F.Le(high(plan, x_axis, a, b, half, body, g), low(plan, x_axis, a, b, half, body, g)), F.No(Nat.is_le(high(plan, x_axis, a, b, half, body, g), low(plan, x_axis, a, b, half, body, g))))) ->
    Z.Feet(plan, half, body, D.Center(x_axis, a, b, half, g), y):
  match c:
    case Inl{+level}:
      +h = high(plan, x_axis, a, b, half, body, g)
      +l = low(plan, x_axis, a, b, half, body, g)
      Inl{%A.equal(h, y, A.both(h, y, A.le([y, h, l], [A.Hint{G.L{1n}, G.V{1n}, G.V{2n}}, A.Hint{G.L{1n}, G.V{2n}, G.V{0n}}], G.V{1n}, G.V{0n}, 0n, G.L{0n},
        (level, (up, Unit{})), {==}), down)) : L.Highest(plan, half, body, D.Center(x_axis, a, b, half, g), _)
        highest_at(plan, x_axis, a, b, half, body, g, on, fits, paints)}
    case Inr{+no}:
      +h = high(plan, x_axis, a, b, half, body, g)
      +l = low(plan, x_axis, a, b, half, body, g)
      Inr{(l, (h, (R.ledge_lifted(plan, x_axis, a, b, half, body, g, l, h, on, fits, paints, R.says_ledge(plan, x_axis, a, b, half, body, g, l, h, fits,
        %Equal.sym(Maybe<&2, P.Lift>, R.OnWay(plan, x_axis, a, b, half, body, g), M.real(Some{P.Lift{l, h}}), heights_is(plan, x_axis, a, b, half, body, g, on, fits)) : {_ == Some{P.Lift{l, h}} : Maybe<&2, P.Lift>}
        J.lifts(l, h, B.more(h, l, no)))), (F.true(Nat.is_le(l, y), up), F.true(Nat.is_le(y, h), down)))))}

def between_feet(+plan: P.Plan, +x_axis: Bool, +a: Nat, +b: Nat, +half: Nat, +body: Nat, +g: Nat, +y: Nat, +on: F.Le(g, Nat.add(half, half)), +fits: F.Le(1n+body, half), +paints: D.Paints(plan, x_axis, a, b),
    between: Between(plan, x_axis, a, b, half, body, g, y)) -> Z.Feet(plan, half, body, D.Center(x_axis, a, b, half, g), y):
  (+up, +down) = between
  between_feet.on(plan, x_axis, a, b, half, body, g, y, on, fits, paints, up, down, F.order(high(plan, x_axis, a, b, half, body, g), low(plan, x_axis, a, b, half, body, g)))
