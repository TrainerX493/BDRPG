import Base
import ../../painted-map-162/map.bend as P
import ../../painted-map-162/statements.bend as L
import ../../painted-map-162/parts/facts.bend as F
import ../../painted-map-162/parts/linear.bend as A
import ../../painted-map-162/parts/algebra.bend as G
import ../../painted-map-162/parts/at.bend as Q
import ../../painted-map-162/parts/tile.bend as T
import ../../painted-map-162/parts/spot.bend as X
import ../../painted-map-162/parts/turn.bend as W
import ../../painted-map-162/parts/face.bend as C
import ../../painted-map-162/parts/corner.bend as K
import ../../painted-map-162/parts/cap.bend as H
import ../../painted-map-162/parts/under.bend as U
import ../../painted-map-162/parts/way.bend as V
import ../../painted-map-162/parts/edge.bend as E
import ../../painted-map-162/parts/room.bend as R
import ./bits.bend as B

# How high the floor can be near the edge between the two tiles: at most the height of the higher
# tile, and a share of how far ramps climb beside the way.

# ---------------- The four tiles around a corner ----------------

def picked(b: Bool, +x: Nat, +y: Nat, +top: Nat, xs: F.Le(x, top), ys: F.Le(y, top)) -> F.Le(Bool.pick(Nat, b, x, y), top):
  match b:
    case True{}:
      xs
    case False{}:
      ys

def own_low(+plan: P.Plan, +s: P.Spot, +a: P.Side, +b: P.Side) -> F.Le(P.height(plan, s), L.highest(plan, s, a, b)):
  +h = P.height(plan, s)
  K.most1(h, K.seen(L.leads_beside(plan, s, a, b), P.height(plan, P.next(s, a)), h), K.seen(L.leads_beside(plan, s, b, a), P.height(plan, P.next(s, b)), h), K.seen(L.leads_across(plan, s, a, b), P.height(plan, P.next(P.next(s, a), b)), h))

# Two ways to say which tiles count, the first one never more than the second.
def seen_low(b: Bool, c: Bool, +x: Nat, +h: Nat, +top: Nat, bc: F.Yes(b) -> F.Yes(c), one: F.Le(K.seen(c, x, h), top), own: F.Le(h, top)) -> F.Le(K.seen(b, x, h), top):
  match b c:
    case True{} True{}:
      one
    case True{} False{}:
      Empty.absurd(F.Le(x, top), bc(Unit{}))
    case False{} c:
      own

# A ramp straight to the side leads there.
def toward_low(+plan: P.Plan, +s: P.Spot, +a: P.Side, +b: P.Side) -> F.Le(L.toward(plan, s, a), L.highest(plan, s, a, b)):
  +h = P.height(plan, s)
  +x = P.height(plan, P.next(s, a))
  +top = L.highest(plan, s, a, b)
  +r = L.ramp(plan, s, a)
  +more = L.ramp(plan, s, b) && L.ramp(plan, P.next(s, b), a) && L.ramp(plan, P.next(P.next(s, b), a), P.opposite(b))
  seen_low(r, r || more, x, h, top, yes => B.or_left(r, more, yes),
    K.most2(h, K.seen(r || more, x, h), K.seen(L.leads_beside(plan, s, b, a), P.height(plan, P.next(s, b)), h), K.seen(L.leads_across(plan, s, a, b), P.height(plan, P.next(P.next(s, a), b)), h)),
    own_low(plan, s, a, b))

def or_swap(a: Bool, b: Bool, yes: F.Yes(a || b)) -> F.Yes(b || a):
  match a b:
    case True{} True{}:
      Unit{}
    case True{} False{}:
      Unit{}
    case False{} True{}:
      Unit{}
    case False{} False{}:
      yes

# It doesn't matter which of the two sides comes first.
def highest_swap(+plan: P.Plan, +s: P.Spot, +a: P.Side, +b: P.Side, +same: F.Same(P.height(plan, P.next(P.next(s, a), b)), P.height(plan, P.next(P.next(s, b), a)))) -> F.Le(L.highest(plan, s, a, b), L.highest(plan, s, b, a)):
  +h = P.height(plan, s)
  +x = P.height(plan, P.next(s, a))
  +y = P.height(plan, P.next(s, b))
  +f = P.height(plan, P.next(P.next(s, a), b))
  +e = P.height(plan, P.next(P.next(s, b), a))
  +ba = K.seen(L.leads_beside(plan, s, b, a), y, h)
  +ab = K.seen(L.leads_beside(plan, s, a, b), x, h)
  +far = K.seen(L.leads_across(plan, s, b, a), e, h)
  +top = L.highest(plan, s, b, a)
  +one = L.ramp(plan, s, a) && L.ramp(plan, P.next(s, a), b)
  +other = L.ramp(plan, s, b) && L.ramp(plan, P.next(s, b), a)
  K.most_all(top, h, ab, ba, K.seen(one || other, f, h), K.most1(h, ba, ab, far), K.most3(h, ba, ab, far), K.most2(h, ba, ab, far),
    seen_low(one || other, other || one, f, h, top, yes => or_swap(one, other, yes),
      {%A.equal(e, f, A.same([f, e], [A.Even{G.L{0n}, G.L{1n}, G.V{0n}, G.V{1n}}], G.V{1n}, G.V{0n}, 0n, (same, Unit{}), {==})) : F.Le(K.seen(other || one, _, h), top)
        K.most4(h, ba, ab, far) : F.Le(K.seen(other || one, f, h), top)}, K.most1(h, ba, ab, far)))

# ---------------- One tile, as the way sees it ----------------

def end_low(+plan: P.Plan, +n: P.Spot, +x_axis: Bool, +back: Bool, +top: Nat, +own: F.Le(P.height(plan, n), top), +next: F.Le(P.height(plan, P.next(n, H.way(x_axis, back))), top)) -> F.Le(T.end(C.seen(plan, n, x_axis), back), top):
  %H.end_is(plan, n, x_axis, back) : F.Le(_, top)
  picked(L.ramp(plan, n, H.way(x_axis, back)), P.height(plan, P.next(n, H.way(x_axis, back))), P.height(plan, n), top, next, own)

def side_is(+plan: P.Plan, +n: P.Spot, x_axis: Bool, left: Bool) -> {L.toward(plan, n, H.across(x_axis, left)) == T.side(C.seen(plan, n, x_axis), left) : Nat}:
  match x_axis left:
    case True{} True{}:
      {==}
    case True{} False{}:
      {==}
    case False{} True{}:
      {==}
    case False{} False{}:
      {==}

def side_low(+plan: P.Plan, +n: P.Spot, +x_axis: Bool, +back: Bool, +left: Bool, +top: Nat, +high: F.Le(L.highest(plan, n, H.across(x_axis, left), H.way(x_axis, back)), top)) -> F.Le(T.side(C.seen(plan, n, x_axis), left), top):
  +side = H.across(x_axis, left)
  %side_is(plan, n, x_axis, left) : F.Le(_, top)
  A.trans(L.toward(plan, n, side), L.highest(plan, n, side, H.way(x_axis, back)), top, toward_low(plan, n, side, H.way(x_axis, back)), high)

def twice_low(+plan: P.Plan, +n: P.Spot, +a: P.Side, +b: P.Side, +low: Nat, +top: Nat, +own: F.Le(P.height(plan, n), low), +high: F.Le(L.highest(plan, n, a, b), top)) -> F.Le(C.twice(plan, n, a, b), Nat.add(low, top)):
  +h = P.height(plan, n)
  +l = L.lowest(plan, n, a, b)
  A.add_both(l, low, L.highest(plan, n, a, b), top, A.trans(l, h, low,
    K.least1(h, K.seen(L.leads_beside(plan, n, a, b), P.height(plan, P.next(n, a)), h), K.seen(L.leads_beside(plan, n, b, a), P.height(plan, P.next(n, b)), h), K.seen(L.leads_across(plan, n, a, b), P.height(plan, P.next(P.next(n, a), b)), h)), own), high)

def pick_not(x_axis: Bool, +x: Nat, +y: Nat, +top: Nat, xs: F.Le(x, top), ys: F.Le(y, top)) -> F.Le(Bool.pick(Nat, Bool.not(x_axis), x, y), top):
  match x_axis:
    case True{}:
      ys
    case False{}:
      xs

def corner_low(+plan: P.Plan, +n: P.Spot, +x_axis: Bool, +back: Bool, +left: Bool, +low: Nat, +top: Nat, +own: F.Le(P.height(plan, n), low), +high: F.Le(L.highest(plan, n, H.across(x_axis, left), H.way(x_axis, back)), top)) ->
    F.Le(T.corner(C.seen(plan, n, x_axis), back, left), Nat.add(low, top)):
  +side = H.across(x_axis, left)
  +way = H.way(x_axis, back)
  %H.corner_is(plan, n, x_axis, back, left) : F.Le(_, Nat.add(low, top))
  pick_not(x_axis, H.other_way(plan, n, x_axis, back, left), H.one_way(plan, n, x_axis, back, left), Nat.add(low, top), twice_low(plan, n, side, way, low, top, own, high),
    twice_low(plan, n, way, side, low, top, own, A.trans(L.highest(plan, n, way, side), L.highest(plan, n, side, way), top,
      highest_swap(plan, n, way, side, A.is_same(P.height(plan, P.next(P.next(n, way), side)), P.height(plan, P.next(P.next(n, side), way)),
        Equal.sym(Nat, P.height(plan, P.next(P.next(n, side), way)), P.height(plan, P.next(P.next(n, way), side)), Equal.cong(P.Spot, Nat, t => P.height(plan, t), P.next(P.next(n, side), way), P.next(P.next(n, way), side), H.commute(n, x_axis, back, left))))), high)))

# ---------------- A place on it ----------------

# No place is higher than `top` and `climb` more for each step from the middle of the way.
def triangle_low(+half: Nat, +h: Nat, +side: Nat, +corner: Nat, +u: Nat, +v: Nat, +top: Nat, +climb: Nat, +more: Nat, +hs: F.Le(h, top), +ss: F.Le(side, Nat.add(top, more)), +cs: F.Le(corner, Nat.add(top, Nat.add(top, climb))), +vu: F.Le(v, u), +us: F.Le(u, half)) ->
    F.Le(Q.triangle(half, h, side, corner, u, v), Nat.add(Nat.add(Nat.mul(top, Nat.add(half, half)), Nat.mul(more, Nat.sub(u, v))), Nat.mul(climb, v))):
  +w = Nat.sub(Nat.add(half, half), Nat.add(u, v))
  +g = Nat.sub(u, v)
  +gap = Q.gap(Nat.add(u, v), Nat.add(half, half), A.le([half, u, v], [A.Hint{G.L{1n}, G.V{2n}, G.V{1n}}, A.Hint{G.L{2n}, G.V{1n}, G.V{0n}}], G.A{G.V{1n}, G.V{2n}},
    G.A{G.V{0n}, G.V{0n}}, 0n, G.L{0n}, (vu, (us, Unit{})), {==}))
  +gap2 = Q.gap(v, u, vu)
  +t = Nat.add(half, half)
  A.le([top, t, more, g, climb, v, h, w, side, corner, u], [A.Hint{G.V{7n}, G.V{6n}, G.V{0n}}, A.Hint{G.V{3n}, G.V{8n}, G.A{G.V{0n}, G.V{2n}}},
    A.Hint{G.V{5n}, G.V{9n}, G.A{G.V{0n}, G.A{G.V{0n}, G.V{4n}}}}, A.Hint{G.V{0n}, G.A{G.A{G.V{10n}, G.V{5n}}, G.V{7n}}, G.V{1n}},
    A.Hint{G.V{0n}, G.A{G.V{5n}, G.V{3n}}, G.V{10n}}], G.A{G.A{G.M{G.V{6n}, G.V{7n}}, G.M{G.V{8n}, G.V{3n}}}, G.M{G.V{9n}, G.V{5n}}},
    G.A{G.A{G.M{G.V{0n}, G.V{1n}}, G.M{G.V{2n}, G.V{3n}}}, G.M{G.V{4n}, G.V{5n}}}, 0n, G.L{0n},
    (hs, (ss, (cs, (A.up(Nat.add(Nat.add(u, v), w), t, gap), (A.up(Nat.add(v, g), u, gap2), Unit{}))))), {==})

def quarter_out(+half: Nat, +h: Nat, +end: Nat, +side: Nat, +corner: Nat, +a: Nat, +b: Nat, +top: Nat, +climb: Nat, +hs: F.Le(h, top), +es: F.Le(end, top), +cs: F.Le(corner, Nat.add(top, Nat.add(top, climb))), +as: F.Le(a, half), +ba: F.Le(b, a)) ->
    F.Le(Q.quarter(half, h, end, side, corner, a, b), Nat.add(Nat.mul(top, Nat.add(half, half)), Nat.mul(climb, b))):
  +y = Q.quarter(half, h, end, side, corner, a, b)
  +one = Q.triangle(half, h, end, corner, a, b)
  +g = Nat.sub(a, b)
  A.le([top, half, climb, b, y, one, g], [A.Hint{G.L{1n}, G.V{4n}, G.V{5n}}, A.Hint{G.L{1n}, G.V{5n},
    G.A{G.A{G.M{G.V{0n}, G.A{G.V{1n}, G.V{1n}}}, G.M{G.L{0n}, G.V{6n}}}, G.M{G.V{2n}, G.V{3n}}}}], G.V{4n},
    G.A{G.M{G.V{0n}, G.A{G.V{1n}, G.V{1n}}}, G.M{G.V{2n}, G.V{3n}}}, 0n, G.L{0n}, (A.up(y, one,
    Q.pick_yes(Nat.is_le(b, a), one, Q.triangle(half, h, side, corner, b, a), ba)), (triangle_low(half, h, end, corner, a, b, top, climb, 0n, hs,
    A.le([top, end], [A.Hint{G.L{1n}, G.V{1n}, G.V{0n}}], G.V{1n}, G.A{G.V{0n}, G.L{0n}}, 0n, G.L{0n}, (es, Unit{}), {==}), cs, ba, as), Unit{})), {==})

def quarter_beside(+half: Nat, +h: Nat, +end: Nat, +side: Nat, +corner: Nat, +a: Nat, +b: Nat, +top: Nat, +climb: Nat, +hs: F.Le(h, top), +ss: F.Le(side, Nat.add(top, climb)), +cs: F.Le(corner, Nat.add(top, Nat.add(top, climb))), +bs: F.Le(b, half), +no: F.No(Nat.is_le(b, a))) ->
    F.Le(Q.quarter(half, h, end, side, corner, a, b), Nat.add(Nat.mul(top, Nat.add(half, half)), Nat.mul(climb, b))):
  +y = Q.quarter(half, h, end, side, corner, a, b)
  +other = Q.triangle(half, h, side, corner, b, a)
  +g = Nat.sub(b, a)
  +less = B.more(b, a, no)
  +ab = A.le([b, a], [A.Hint{G.L{1n}, G.A{G.L{1n}, G.V{1n}}, G.V{0n}}], G.V{1n}, G.V{0n}, 0n, G.L{1n}, (less, Unit{}), {==})
  +gap = Q.gap(a, b, ab)
  A.le([top, half, climb, b, y, other, a, g], [A.Hint{G.L{1n}, G.V{4n}, G.V{5n}}, A.Hint{G.V{2n}, G.A{G.V{6n}, G.V{7n}}, G.V{3n}},
    A.Hint{G.L{1n}, G.V{5n}, G.A{G.A{G.M{G.V{0n}, G.A{G.V{1n}, G.V{1n}}}, G.M{G.V{2n}, G.V{7n}}}, G.M{G.V{2n}, G.V{6n}}}}], G.V{4n},
    G.A{G.M{G.V{0n}, G.A{G.V{1n}, G.V{1n}}}, G.M{G.V{2n}, G.V{3n}}}, 0n, G.L{0n}, (A.up(y, other,
    Q.pick_no(Nat.is_le(b, a), Q.triangle(half, h, end, corner, a, b), other, no)), (A.up(Nat.add(a, g), b, gap),
    (triangle_low(half, h, side, corner, b, a, top, climb, climb, hs, ss, cs, ab, bs), Unit{}))), {==})

def quarter_low(+half: Nat, +h: Nat, +end: Nat, +side: Nat, +corner: Nat, +a: Nat, +b: Nat, +top: Nat, +climb: Nat, +hs: F.Le(h, top), +es: F.Le(end, top), +ss: F.Le(side, Nat.add(top, climb)), +cs: F.Le(corner, Nat.add(top, Nat.add(top, climb))), +as: F.Le(a, half), +bs: F.Le(b, half)) ->
    F.Le(Q.quarter(half, h, end, side, corner, a, b), Nat.add(Nat.mul(top, Nat.add(half, half)), Nat.mul(climb, b))):
  F.by(F.Yes(Nat.is_le(b, a)), F.No(Nat.is_le(b, a)), F.Le(Q.quarter(half, h, end, side, corner, a, b), Nat.add(Nat.mul(top, Nat.add(half, half)), Nat.mul(climb, b))), F.either(Nat.is_le(b, a)),
    +ba => quarter_out(half, h, end, side, corner, a, b, top, climb, hs, es, cs, as, ba),
    +no => quarter_beside(half, h, end, side, corner, a, b, top, climb, hs, ss, cs, bs, no))

# ---------------- The part of a tile under a slim body ----------------

# The body is in the frame at `g`.
def Within(+half: Nat, +body: Nat, +thick: Nat, +g: Nat) -> Data:
  F.Both(F.Le(half, Nat.add(g, Nat.add(body, thick))), F.Le(g, Nat.add(half, Nat.add(body, thick))))

def Half(+second: Bool, +half: Nat, +u: Nat) -> Data:
  F.Some(Nat, c => F.Both(F.Le(c, half), F.Same(X.place(second, half, c), u)))

# Every place under it is on the half of its tile that is next to the edge.
def near_half(second: Bool, +half: Nat, +body: Nat, +thick: Nat, +g: Nat, +u: Nat, +fits: F.Le(1n+body, half), +slim: F.Le(Nat.add(Nat.add(body, body), thick), half), within: Within(half, body, thick, g), +on: F.Le(u, Nat.add(half, half)),
    +from: F.Le(Nat.sub(Nat.add(half, g), body), Nat.add(U.start(second, half), u)), +to: F.Le(Nat.add(U.start(second, half), u), Nat.add(Nat.sub(Nat.add(half, g), body), Nat.add(body, body)))) -> Half(second, half, u):
  match second:
    case True{}:
      (_, +low) = within
      +back = Nat.sub(Nat.add(half, g), body)
      +gap = Q.gap(body, Nat.add(half, g), A.le([half, g, body], [A.Hint{G.L{1n}, G.A{G.L{1n}, G.V{2n}}, G.V{0n}}], G.V{2n}, G.A{G.V{0n}, G.V{1n}}, 0n,
        G.A{G.L{1n}, G.V{1n}}, (fits, Unit{}), {==}))
      +c = Nat.sub(half, u)
      +rest = Q.gap(u, half, A.le([half, u, back, body, g, thick], [A.Hint{G.L{1n}, G.A{G.A{G.V{0n}, G.V{0n}}, G.V{1n}}, G.A{G.V{2n}, G.A{G.V{3n}, G.V{3n}}}},
        A.Hint{G.L{1n}, G.A{G.V{3n}, G.V{2n}}, G.A{G.V{0n}, G.V{4n}}}, A.Hint{G.L{1n}, G.V{4n}, G.A{G.V{0n}, G.A{G.V{3n}, G.V{5n}}}},
        A.Hint{G.L{1n}, G.A{G.A{G.V{3n}, G.V{3n}}, G.V{5n}}, G.V{0n}}], G.V{1n}, G.V{0n}, 0n, G.L{0n},
        (to, (A.up(Nat.add(body, back), Nat.add(half, g), gap), (low, (slim, Unit{})))), {==}))
      +d = Nat.sub(half, c)
      +rest2 = Q.gap(c, half, A.le([half, c, u], [A.Hint{G.L{1n}, G.A{G.V{2n}, G.V{1n}}, G.V{0n}}], G.V{1n}, G.V{0n}, 0n, G.V{2n},
        (A.up(Nat.add(u, c), half, rest), Unit{}), {==}))
      (c, (A.le([half, c, u], [A.Hint{G.L{1n}, G.A{G.V{2n}, G.V{1n}}, G.V{0n}}], G.V{1n}, G.V{0n}, 0n, G.V{2n}, (A.up(Nat.add(u, c), half, rest), Unit{}), {==}),
        A.same([u, d, c, half], [A.Even{G.L{0n}, G.L{1n}, G.A{G.V{0n}, G.V{2n}}, G.V{3n}}, A.Even{G.L{1n}, G.L{0n}, G.A{G.V{2n}, G.V{1n}}, G.V{3n}}], G.V{1n}, G.V{0n},
        0n, (rest, (rest2, Unit{})), {==})))
    case False{}:
      (+low, _) = within
      +back = Nat.sub(Nat.add(half, g), body)
      +gap = Q.gap(body, Nat.add(half, g), A.le([half, g, body], [A.Hint{G.L{1n}, G.A{G.L{1n}, G.V{2n}}, G.V{0n}}], G.V{2n}, G.A{G.V{0n}, G.V{1n}}, 0n,
        G.A{G.L{1n}, G.V{1n}}, (fits, Unit{}), {==}))
      +c = Nat.sub(u, half)
      +rest = Q.gap(half, u, A.le([u, half, back, body, g, thick], [A.Hint{G.L{1n}, G.V{2n}, G.A{G.L{0n}, G.V{0n}}},
        A.Hint{G.L{1n}, G.A{G.V{1n}, G.V{4n}}, G.A{G.V{3n}, G.V{2n}}}, A.Hint{G.L{1n}, G.V{1n}, G.A{G.V{4n}, G.A{G.V{3n}, G.V{5n}}}},
        A.Hint{G.L{1n}, G.A{G.A{G.V{3n}, G.V{3n}}, G.V{5n}}, G.V{1n}}], G.V{1n}, G.V{0n}, 0n, G.L{0n},
        (from, (A.down(Nat.add(body, back), Nat.add(half, g), gap), (low, (slim, Unit{})))), {==}))
      (c, (A.le([half, c, u], [A.Hint{G.L{1n}, G.A{G.V{0n}, G.V{1n}}, G.V{2n}}, A.Hint{G.L{1n}, G.V{2n}, G.A{G.V{0n}, G.V{0n}}}], G.V{1n}, G.V{0n}, 0n, G.L{0n},
        (A.up(Nat.add(half, c), u, rest), (on, Unit{})), {==}), rest))

# ---------------- The highest floor of each tile ----------------

def limit(+half: Nat, +body: Nat, +top: Nat, +climb: Nat) -> Nat:
  Nat.add(Nat.mul(top, Nat.add(half, half)), Nat.mul(climb, body))

# On this tile, ramps lead up around the end of the edge on the left and on the right to at most `top` and `climb`.
def Up(+plan: P.Plan, +x_axis: Bool, +second: Bool, +a: Nat, +b: Nat, +top: Nat, +climb: Nat) -> Data:
  +n = V.tile_spot(x_axis, second, a, b)
  F.Both(F.Le(L.highest(plan, n, H.across(x_axis, True{}), H.way(x_axis, second)), Nat.add(top, climb)), F.Le(L.highest(plan, n, H.across(x_axis, False{}), H.way(x_axis, second)), Nat.add(top, climb)))

def up_at(+plan: P.Plan, +x_axis: Bool, +second: Bool, +a: Nat, +b: Nat, +top: Nat, +climb: Nat, left: Bool, up: Up(plan, x_axis, second, a, b, top, climb)) ->
    F.Le(L.highest(plan, V.tile_spot(x_axis, second, a, b), H.across(x_axis, left), H.way(x_axis, second)), Nat.add(top, climb)):
  match left:
    case True{}:
      (one, _) = up
      one
    case False{}:
      (_, other) = up
      other

def place_low(+plan: P.Plan, +x_axis: Bool, +second: Bool, +a: Nat, +b: Nat, +half: Nat, +body: Nat, +top: Nat, +climb: Nat, +u: Nat, +v: Nat, +y: Nat, +thin: F.Le(body, half), +own: F.Le(E.tall(plan, x_axis, second, a, b), top), +next: F.Le(E.tall(plan, x_axis, Bool.not(second), a, b), top),
    +up: Up(plan, x_axis, second, a, b, top, climb), one: Half(second, half, u), other: W.Steps(half, body, v), +same: F.Same(T.at(C.face(plan, V.tile_spot(x_axis, second, a, b), x_axis), half, u, v), y)) -> F.Le(y, limit(half, body, top, climb)):
  (+c, (+cs, +pu)) = one
  (+left, (+e, (+es, +pv))) = other
  +n = V.tile_spot(x_axis, second, a, b)
  +view = C.seen(plan, n, x_axis)
  +h = P.height(plan, n)
  +w = Nat.add(half, half)
  +high = up_at(plan, x_axis, second, a, b, top, climb, left, up)
  +end = {%Equal.sym(P.Spot, P.next(n, H.way(x_axis, second)), V.tile_spot(x_axis, Bool.not(second), a, b), E.next_is(x_axis, second, a, b)) : F.Le(P.height(plan, _), top)
      next : F.Le(P.height(plan, P.next(n, H.way(x_axis, second))), top)}
  +q = T.part(view, second, left, half, h, c, e)
  +z = T.at(T.Face{h, view}, half, u, v)
  +zq = {%A.equal(X.place(second, half, c), u, pu) : F.Same(T.at(T.Face{h, view}, half, _, v), q)
      %A.equal(X.place(left, half, e), v, pv) : F.Same(T.at(T.Face{h, view}, half, X.place(second, half, c), _), q)
      X.at_place(view, second, left, half, h, c, e, cs, A.trans(e, body, half, es, thin)) : F.Same(z, q)}
  A.le([top, half, climb, body, y, z, q, e], [A.Hint{G.L{1n}, G.V{4n}, G.V{5n}}, A.Hint{G.L{1n}, G.V{5n}, G.V{6n}},
    A.Hint{G.L{1n}, G.V{6n}, G.A{G.M{G.V{0n}, G.A{G.V{1n}, G.V{1n}}}, G.M{G.V{2n}, G.V{7n}}}}, A.Hint{G.V{2n}, G.V{7n}, G.V{3n}}], G.V{4n},
    G.A{G.M{G.V{0n}, G.A{G.V{1n}, G.V{1n}}}, G.M{G.V{2n}, G.V{3n}}}, 0n, G.L{0n}, (A.down(z, y, same),
    (A.up(z, q, zq), (quarter_low(half, h, T.end(view, second), T.side(view, left), T.corner(view, second, left), c, e, top, climb, own,
    end_low(plan, n, x_axis, second, top, own, end), side_low(plan, n, x_axis, second, left, Nat.add(top, climb), high),
    corner_low(plan, n, x_axis, second, left, top, Nat.add(top, climb), own, high), cs, A.trans(e, body, half, es, thin)), (es, Unit{})))), {==})

def climb_below(m: Maybe<&2, Nat>, +plan: P.Plan, +x_axis: Bool, +second: Bool, +a: Nat, +b: Nat, +half: Nat, +body: Nat, +thick: Nat, +g: Nat, +top: Nat, +climb: Nat, +fits: F.Le(1n+body, half), +slim: F.Le(Nat.add(Nat.add(body, body), thick), half), +within: Within(half, body, thick, g),
    +own: F.Le(E.tall(plan, x_axis, second, a, b), top), +next: F.Le(E.tall(plan, x_axis, Bool.not(second), a, b), top), +up: Up(plan, x_axis, second, a, b, top, climb), tops: V.Tops(plan, x_axis, second, a, b, half, body, Nat.add(half, g), m)) ->
    R.Below(m, limit(half, body, top, climb)):
  match m:
    case None{}:
      Unit{}
    case Some{+y}:
      ((+u, (+v, (((on, (from, to)), near), same))), _) = tops
      +back = Nat.sub(Nat.add(half, g), body)
      +w = Nat.add(U.start(second, half), u)
      place_low(plan, x_axis, second, a, b, half, body, top, climb, u, v, y, A.le([half, body], [A.Hint{G.L{1n}, G.A{G.L{1n}, G.V{1n}}, G.V{0n}}], G.V{1n}, G.V{0n}, 0n,
        G.L{1n}, (fits, Unit{}), {==}), own, next, up,
        near_half(second, half, body, thick, g, u, fits, slim, within, F.yes(Nat.is_le(u, Nat.add(half, half)), on), F.yes(Nat.is_le(back, w), from), F.yes(Nat.is_le(w, Nat.add(back, Nat.add(body, body))), to)),
        W.steps_near(half, body, v, near), A.is_same(T.at(C.face(plan, V.tile_spot(x_axis, second, a, b), x_axis), half, u, v), y, same))
