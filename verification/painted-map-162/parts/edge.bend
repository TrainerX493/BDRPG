import Base
import ../../highest-support-162/order.bend as O
import ../map.bend as P
import ../subject.bend as M
import ../statements.bend as L
import ./facts.bend as F
import ./linear.bend as A
import ./algebra.bend as G
import ./numbers.bend as N
import ./logic.bend as B
import ./at.bend as Q
import ./strip.bend as R
import ./tile.bend as T
import ./spot.bend as X
import ./turn.bend as W
import ./face.bend as C
import ./under.bend as U
import ./way.bend as V
import ./corner.bend as K
import ./near.bend as D
import ./group.bend as I
import ./cap.bend as H
import ./touch.bend as J
import ./ledge.bend as E

# The heights at the edge between two tiles of a way, and how far apart they can be.

# ---------------- The two tiles ----------------

def tile(+x_axis: Bool, +second: Bool, +a: Nat, +b: Nat) -> P.Spot:
  V.tile_spot(x_axis, second, a, b)

def next_is(x_axis: Bool, second: Bool, +a: Nat, +b: Nat) -> {P.next(tile(x_axis, second, a, b), H.way(x_axis, second)) == tile(x_axis, Bool.not(second), a, b) : P.Spot}:
  match x_axis second:
    case True{} True{}:
      B.spot_eq(Nat.sub(a, 0n), b, a, b, O.sub_zero(a), {==})
    case True{} False{}:
      {==}
    case False{} True{}:
      B.spot_eq(b, Nat.sub(a, 0n), b, a, {==}, O.sub_zero(a))
    case False{} False{}:
      {==}

def inside(x_axis: Bool, second: Bool, +a: Nat, +b: Nat) -> F.Yes(P.inside(tile(x_axis, second, a, b), H.way(x_axis, second))):
  match x_axis second:
    case True{} True{}:
      Unit{}
    case True{} False{}:
      Unit{}
    case False{} True{}:
      Unit{}
    case False{} False{}:
      Unit{}

def other_way(x_axis: Bool, second: Bool) -> {P.opposite(H.way(x_axis, second)) == H.way(x_axis, Bool.not(second)) : P.Side}:
  match x_axis second:
    case True{} True{}:
      {==}
    case True{} False{}:
      {==}
    case False{} True{}:
      {==}
    case False{} False{}:
      {==}

def sloped(+plan: P.Plan, +x_axis: Bool, +second: Bool, +a: Nat, +b: Nat) -> Bool:
  L.ramp(plan, tile(x_axis, second, a, b), H.way(x_axis, second))

# The other tile agrees that there is a ramp between them.
def sloped_back(+plan: P.Plan, +x_axis: Bool, +second: Bool, +a: Nat, +b: Nat) -> {sloped(plan, x_axis, Bool.not(second), a, b) == sloped(plan, x_axis, second, a, b) : Bool}:
  +n = tile(x_axis, second, a, b)
  +w = H.way(x_axis, second)
  %next_is(x_axis, second, a, b) : {L.ramp(plan, _, H.way(x_axis, Bool.not(second))) == L.ramp(plan, n, w) : Bool}
  %other_way(x_axis, second) : {L.ramp(plan, P.next(n, w), _) == L.ramp(plan, n, w) : Bool}
  D.ramp_back(plan, n, w, inside(x_axis, second, a, b))

def tall(+plan: P.Plan, +x_axis: Bool, +second: Bool, +a: Nat, +b: Nat) -> Nat:
  P.height(plan, tile(x_axis, second, a, b))

# ---------------- The height at the edge ----------------

# The edge of this tile that the other one touches, from this tile's own back edge.
def edge(+second: Bool, +half: Nat) -> Nat:
  X.place(second, half, half)

def edge_at(+view: M.View, +second: Bool, +left: Bool, +half: Nat, +h: Nat, +b: Nat, +bs: F.Le(b, half)) ->
    F.Same(Nat.add(T.at(T.Face{h, view}, half, edge(second, half), X.place(left, half, b)), Nat.add(Nat.mul(h, Nat.add(half, b)), Nat.mul(T.end(view, second), b))),
      Nat.add(Nat.add(Nat.mul(h, Nat.add(half, half)), Nat.mul(T.end(view, second), half)), Nat.mul(T.corner(view, second, left), b))):
  +y = T.at(T.Face{h, view}, half, edge(second, half), X.place(left, half, b))
  +end = T.end(view, second)
  +side = T.side(view, left)
  +corner = T.corner(view, second, left)
  +z = Q.quarter(half, h, end, side, corner, half, b)
  A.same([h, half, end, corner, b, y, z], [A.Even{G.L{1n}, G.L{0n}, G.V{5n}, G.V{6n}}, A.Even{G.L{1n}, G.L{0n},
    G.A{G.V{6n}, G.A{G.M{G.V{0n}, G.A{G.V{1n}, G.V{4n}}}, G.M{G.V{2n}, G.V{4n}}}}, G.A{G.A{G.M{G.V{0n}, G.A{G.V{1n}, G.V{1n}}}, G.M{G.V{2n}, G.V{1n}}},
    G.M{G.V{3n}, G.V{4n}}}}], G.A{G.V{5n}, G.A{G.M{G.V{0n}, G.A{G.V{1n}, G.V{4n}}}, G.M{G.V{2n}, G.V{4n}}}},
    G.A{G.A{G.M{G.V{0n}, G.A{G.V{1n}, G.V{1n}}}, G.M{G.V{2n}, G.V{1n}}}, G.M{G.V{3n}, G.V{4n}}}, 0n,
    (X.at_place(view, second, left, half, h, half, b, A.refl(half), bs), (Q.out(half, h, end, side, corner, half, b, bs, A.refl(half)), Unit{})), {==})

# Where the body only touches a tile, the only places of that tile under it are at that edge.
def only_edge(second: Bool, +half: Nat, +body: Nat, +g: Nat, +u: Nat, +at: F.Same(g, J.meet(second, half, body)), +fits: F.Le(1n+body, half),
    +on: F.Le(u, Nat.add(half, half)), +from: F.Le(Nat.sub(Nat.add(half, g), body), Nat.add(U.start(second, half), u)),
    +to: F.Le(Nat.add(U.start(second, half), u), Nat.add(Nat.sub(Nat.add(half, g), body), Nat.add(body, body)))) -> F.Same(u, edge(second, half)):
  match second:
    case True{}:
      +le = A.le([half, body], [A.Hint{G.L{1n}, G.A{G.L{1n}, G.V{1n}}, G.V{0n}}], G.V{1n}, G.V{0n}, 0n, G.L{1n}, (fits, Unit{}), {==})
      +le2 = A.le([half, g, body], [A.Hint{G.L{1n}, G.A{G.L{1n}, G.V{2n}}, G.V{0n}}], G.V{2n}, G.A{G.V{0n}, G.V{1n}}, 0n, G.A{G.L{1n}, G.V{1n}}, (fits, Unit{}), {==})
      +e = Nat.sub(half, half)
      +rest = Nat.sub(half, body)
      +back = Nat.sub(Nat.add(half, g), body)
      +gap = Q.gap(body, half, le)
      +gap2 = Q.gap(body, Nat.add(half, g), le2)
      +none = X.none_left(half, half, A.refl(half))
      +zero = A.le([u, half, back, body, g, rest], [A.Hint{G.L{1n}, G.A{G.A{G.V{1n}, G.V{1n}}, G.V{0n}}, G.A{G.V{2n}, G.A{G.V{3n}, G.V{3n}}}},
        A.Hint{G.L{1n}, G.A{G.V{3n}, G.V{2n}}, G.A{G.V{1n}, G.V{4n}}}, A.Hint{G.L{1n}, G.V{4n}, G.V{5n}}, A.Hint{G.L{1n}, G.A{G.V{3n}, G.V{5n}}, G.V{1n}}], G.V{0n},
        G.L{0n}, 0n, G.L{0n}, (to, (A.up(Nat.add(body, back), Nat.add(half, g), gap2), (A.up(g, rest, at), (A.up(Nat.add(body, rest), half, gap), Unit{})))), {==})
      A.both(u, e, A.le([e, u], [A.Hint{G.L{1n}, G.V{1n}, G.L{0n}}], G.V{1n}, G.V{0n}, 0n, G.V{0n}, (zero, Unit{}), {==}),
        A.le([u, e], [A.Hint{G.L{1n}, G.V{1n}, G.L{0n}}], G.V{1n}, G.V{0n}, 0n, G.V{0n}, (A.up(e, 0n, none), Unit{}), {==}))
    case False{}:
      +le2 = A.le([half, g, body], [A.Hint{G.L{1n}, G.A{G.L{1n}, G.V{2n}}, G.V{0n}}], G.V{2n}, G.A{G.V{0n}, G.V{1n}}, 0n, G.A{G.L{1n}, G.V{1n}}, (fits, Unit{}), {==})
      +back = Nat.sub(Nat.add(half, g), body)
      +gap2 = Q.gap(body, Nat.add(half, g), le2)
      A.both(u, Nat.add(half, half), on, A.le([u, half, back, body, g], [A.Hint{G.L{1n}, G.V{2n}, G.A{G.L{0n}, G.V{0n}}},
        A.Hint{G.L{1n}, G.A{G.V{1n}, G.V{4n}}, G.A{G.V{3n}, G.V{2n}}}, A.Hint{G.L{1n}, G.A{G.V{1n}, G.V{3n}}, G.V{4n}}], G.A{G.V{1n}, G.V{1n}}, G.V{0n}, 0n, G.L{0n},
        (from, (A.down(Nat.add(body, back), Nat.add(half, g), gap2), (A.down(g, Nat.add(half, body), at), Unit{}))), {==}))

def Peak(+plan: P.Plan, +x_axis: Bool, +second: Bool, +a: Nat, +b: Nat, +half: Nat, +body: Nat, +high: Nat) -> Data:
  F.Some(Bool, left => F.Some(Nat, c => F.Both(F.Le(c, body), F.Same(T.at(C.face(plan, tile(x_axis, second, a, b), x_axis), half, edge(second, half), X.place(left, half, c)), high))))

def peak.at(+plan: P.Plan, +x_axis: Bool, +second: Bool, +a: Nat, +b: Nat, +half: Nat, +body: Nat, +high: Nat, +u: Nat, +v: Nat,
    +same: F.Same(u, edge(second, half)), steps: W.Steps(half, body, v), +top: F.Same(T.at(C.face(plan, tile(x_axis, second, a, b), x_axis), half, u, v), high)) -> Peak(plan, x_axis, second, a, b, half, body, high):
  (+left, (+c, (+cs, +place))) = steps
  (left, (c, (cs,
    %A.equal(u, edge(second, half), same) : F.Same(T.at(C.face(plan, tile(x_axis, second, a, b), x_axis), half, _, X.place(left, half, c)), high)
    %Equal.sym(Nat, X.place(left, half, c), v, A.equal(X.place(left, half, c), v, place)) : F.Same(T.at(C.face(plan, tile(x_axis, second, a, b), x_axis), half, u, _), high)
      top)))

def peak.on(+plan: P.Plan, +x_axis: Bool, +second: Bool, +a: Nat, +b: Nat, +half: Nat, +body: Nat, +g: Nat, +high: Nat, +at: F.Same(g, J.meet(second, half, body)), +fits: F.Le(1n+body, half),
    tops: V.Tops(plan, x_axis, second, a, b, half, body, Nat.add(half, g), Some{high})) -> Peak(plan, x_axis, second, a, b, half, body, high):
  ((+u, (+v, (((on, (from, to)), near), same))), _) = tops
  +back = Nat.sub(Nat.add(half, g), body)
  +w = Nat.add(U.start(second, half), u)
  peak.at(plan, x_axis, second, a, b, half, body, high, u, v,
    only_edge(second, half, body, g, u, at, fits, F.yes(Nat.is_le(u, Nat.add(half, half)), on), F.yes(Nat.is_le(back, w), from), F.yes(Nat.is_le(w, Nat.add(back, Nat.add(body, body))), to)),
    W.steps_near(half, body, v, near), A.is_same(T.at(C.face(plan, tile(x_axis, second, a, b), x_axis), half, u, v), high, same))

# The highest floor of a tile that the body only touches is at that edge, near its middle.
def peak(+plan: P.Plan, +x_axis: Bool, +second: Bool, +a: Nat, +b: Nat, +half: Nat, +body: Nat, +g: Nat, +high: Nat, +at: F.Same(g, J.meet(second, half, body)), +fits: F.Le(1n+body, half),
    +top: E.Top(plan, x_axis, second, a, b, half, body, g, high)) -> Peak(plan, x_axis, second, a, b, half, body, high):
  peak.on(plan, x_axis, second, a, b, half, body, g, high, at, fits, E.tops(plan, x_axis, second, a, b, half, body, g, high, fits, top))

# ---------------- The other tile's side of the edge ----------------

def OnEdge(+start: Nat, +half: Nat, +body: Nat, +back: Nat, +u: Nat) -> Data:
  F.Both(F.Le(u, Nat.add(half, half)), F.Both(F.Le(back, Nat.add(start, u)), F.Le(Nat.add(start, u), Nat.add(back, Nat.add(body, body)))))

def on_edge(second: Bool, +half: Nat, +body: Nat, +g: Nat, +at: F.Same(g, J.meet(second, half, body)), +fits: F.Le(1n+body, half)) ->
    OnEdge(U.start(Bool.not(second), half), half, body, Nat.sub(Nat.add(half, g), body), edge(Bool.not(second), half)):
  match second:
    case True{}:
      +rest = Nat.sub(half, body)
      +back = Nat.sub(Nat.add(half, g), body)
      +gap = Q.gap(body, half, A.le([half, body], [A.Hint{G.L{1n}, G.A{G.L{1n}, G.V{1n}}, G.V{0n}}], G.V{1n}, G.V{0n}, 0n, G.L{1n}, (fits, Unit{}), {==}))
      +gap2 = Q.gap(body, Nat.add(half, g), A.le([half, g, body], [A.Hint{G.L{1n}, G.A{G.L{1n}, G.V{2n}}, G.V{0n}}], G.V{2n}, G.A{G.V{0n}, G.V{1n}}, 0n,
        G.A{G.L{1n}, G.V{1n}}, (fits, Unit{}), {==}))
      (A.refl(Nat.add(half, half)), (A.le([half, back, body, g, rest], [A.Hint{G.L{1n}, G.A{G.V{2n}, G.V{1n}}, G.A{G.V{0n}, G.V{3n}}}, A.Hint{G.L{1n}, G.V{3n}, G.V{4n}},
        A.Hint{G.L{1n}, G.A{G.V{2n}, G.V{4n}}, G.V{0n}}], G.V{1n}, G.A{G.L{0n}, G.A{G.V{0n}, G.V{0n}}}, 0n, G.M{G.L{2n}, G.V{2n}},
        (A.up(Nat.add(body, back), Nat.add(half, g), gap2), (A.up(g, rest, at), (A.up(Nat.add(body, rest), half, gap), Unit{}))), {==}),
        A.le([back, body, half, g, rest], [A.Hint{G.L{1n}, G.A{G.V{2n}, G.V{3n}}, G.A{G.V{1n}, G.V{0n}}}, A.Hint{G.L{1n}, G.V{4n}, G.V{3n}},
          A.Hint{G.L{1n}, G.V{2n}, G.A{G.V{1n}, G.V{4n}}}], G.A{G.L{0n}, G.A{G.V{2n}, G.V{2n}}}, G.A{G.V{0n}, G.A{G.V{1n}, G.V{1n}}}, 0n, G.L{0n},
          (A.down(Nat.add(body, back), Nat.add(half, g), gap2), (A.down(g, rest, at), (A.down(Nat.add(body, rest), half, gap), Unit{}))), {==})))
    case False{}:
      +e = Nat.sub(half, half)
      +none = X.none_left(half, half, A.refl(half))
      +back = Nat.sub(Nat.add(half, g), body)
      +gap2 = Q.gap(body, Nat.add(half, g), A.le([half, g, body], [A.Hint{G.L{1n}, G.A{G.L{1n}, G.V{2n}}, G.V{0n}}], G.V{2n}, G.A{G.V{0n}, G.V{1n}}, 0n,
        G.A{G.L{1n}, G.V{1n}}, (fits, Unit{}), {==}))
      (A.le([half, e], [A.Hint{G.L{1n}, G.V{1n}, G.L{0n}}], G.V{1n}, G.A{G.V{0n}, G.V{0n}}, 0n, G.M{G.L{2n}, G.V{0n}}, (A.up(e, 0n, none), Unit{}), {==}),
        (A.le([half, e, back, body, g], [A.Hint{G.L{1n}, G.A{G.V{3n}, G.V{2n}}, G.A{G.V{0n}, G.V{4n}}}, A.Hint{G.L{1n}, G.V{4n}, G.A{G.V{0n}, G.V{3n}}}], G.V{2n},
        G.A{G.A{G.V{0n}, G.V{0n}}, G.V{1n}}, 0n, G.V{1n}, (A.up(Nat.add(body, back), Nat.add(half, g), gap2), (A.up(g, Nat.add(half, body), at), Unit{})), {==}),
        A.le([back, body, half, e, g], [A.Hint{G.L{1n}, G.A{G.V{2n}, G.V{4n}}, G.A{G.V{1n}, G.V{0n}}}, A.Hint{G.L{1n}, G.A{G.V{2n}, G.V{1n}}, G.V{4n}},
          A.Hint{G.L{1n}, G.V{3n}, G.L{0n}}], G.A{G.A{G.V{2n}, G.V{2n}}, G.V{3n}}, G.A{G.V{0n}, G.A{G.V{1n}, G.V{1n}}}, 0n, G.M{G.L{2n}, G.V{1n}},
          (A.down(Nat.add(body, back), Nat.add(half, g), gap2), (A.down(g, Nat.add(half, body), at), (A.up(e, 0n, none), Unit{}))), {==})))

def middle(+plan: P.Plan, +x_axis: Bool, +second: Bool, +a: Nat, +b: Nat, +half: Nat) -> Nat:
  T.at(C.face(plan, tile(x_axis, second, a, b), x_axis), half, edge(second, half), X.place(False{}, half, 0n))

def floor_low.on(+plan: P.Plan, +x_axis: Bool, +second: Bool, +a: Nat, +b: Nat, +half: Nat, +body: Nat, +g: Nat, +low: Nat, on: OnEdge(U.start(second, half), half, body, Nat.sub(Nat.add(half, g), body), edge(second, half)),
    tops: V.Tops(plan, x_axis, second, a, b, half, body, Nat.add(half, g), Some{low})) -> F.Le(middle(plan, x_axis, second, a, b, half), low):
  (+on, (+from, +to)) = on
  (_, over) = tops
  +back = Nat.sub(Nat.add(half, g), body)
  +e = edge(second, half)
  +v = Nat.add(half, 0n)
  F.yes(Nat.is_le(middle(plan, x_axis, second, a, b, half), low), over(e, v,
    (F.true(Nat.is_le(e, Nat.add(half, half)), on), (F.true(Nat.is_le(back, Nat.add(U.start(second, half), e)), from), F.true(Nat.is_le(Nat.add(U.start(second, half), e), Nat.add(back, Nat.add(body, body))), to))),
    (F.true(Nat.is_le(v, Nat.add(half, body)), A.le([half, body], Nil{}, G.A{G.V{0n}, G.L{0n}}, G.A{G.V{0n}, G.V{1n}}, 0n, G.V{1n}, Unit{}, {==})),
      F.true(Nat.is_le(half, Nat.add(v, body)), A.le([half, body], Nil{}, G.V{0n}, G.A{G.A{G.V{0n}, G.L{0n}}, G.V{1n}}, 0n, G.V{1n}, Unit{}, {==})))))

# Where the body only touches a tile, the middle of the other tile's side of that edge is under it.
def floor_low(+plan: P.Plan, +x_axis: Bool, +second: Bool, +a: Nat, +b: Nat, +half: Nat, +body: Nat, +g: Nat, +low: Nat, +at: F.Same(g, J.meet(second, half, body)), +fits: F.Le(1n+body, half),
    +top: E.Top(plan, x_axis, Bool.not(second), a, b, half, body, g, low)) -> F.Le(middle(plan, x_axis, Bool.not(second), a, b, half), low):
  floor_low.on(plan, x_axis, Bool.not(second), a, b, half, body, g, low, on_edge(second, half, body, g, at, fits),
    E.tops(plan, x_axis, Bool.not(second), a, b, half, body, g, low, fits, top))

# ---------------- How high the lift can be ----------------

def heads(r: Bool, +h: Nat, +k: Nat) -> Nat:
  Bool.pick(Nat, r, h, k)

def end_of(+plan: P.Plan, +x_axis: Bool, +second: Bool, +a: Nat, +b: Nat) ->
    {heads(sloped(plan, x_axis, second, a, b), tall(plan, x_axis, Bool.not(second), a, b), tall(plan, x_axis, second, a, b)) == T.end(C.seen(plan, tile(x_axis, second, a, b), x_axis), second) : Nat}:
  +n = tile(x_axis, second, a, b)
  %H.end_is(plan, n, x_axis, second) : {heads(sloped(plan, x_axis, second, a, b), tall(plan, x_axis, Bool.not(second), a, b), tall(plan, x_axis, second, a, b)) == _ : Nat}
  %next_is(x_axis, second, a, b) : {heads(sloped(plan, x_axis, second, a, b), P.height(plan, _), tall(plan, x_axis, second, a, b)) == L.toward(plan, n, H.way(x_axis, second)) : Nat}
  {==}

def cap_of(+plan: P.Plan, +x_axis: Bool, +second: Bool, +a: Nat, +b: Nat, +left: Bool) ->
    I.Cap(sloped(plan, x_axis, second, a, b), tall(plan, x_axis, second, a, b), tall(plan, x_axis, Bool.not(second), a, b), D.most(plan),
      T.corner(C.seen(plan, tile(x_axis, second, a, b), x_axis), second, left)):
  +n = tile(x_axis, second, a, b)
  %next_is(x_axis, second, a, b) : I.Cap(sloped(plan, x_axis, second, a, b), tall(plan, x_axis, second, a, b), P.height(plan, _), D.most(plan), T.corner(C.seen(plan, n, x_axis), second, left))
  H.cap(plan, n, x_axis, second, left)

def Rises(+half: Nat, +k: Nat, +end: Nat, +c: Nat, +b: Nat, +y: Nat) -> Data:
  F.Same(Nat.add(y, Nat.add(Nat.mul(k, Nat.add(half, b)), Nat.mul(end, b))), Nat.add(Nat.add(Nat.mul(k, Nat.add(half, half)), Nat.mul(end, half)), Nat.mul(c, b)))

def lift_cap(r: Bool, +k: Nat, +h: Nat, +m: Nat, +reach: Nat, +half: Nat, +body: Nat, +c: Nat, +c2: Nat, +b: Nat, +low: Nat, +high: Nat, +mid: Nat,
    +one: Rises(half, k, heads(r, h, k), c, b, high), +two: Rises(half, h, heads(r, k, h), c2, 0n, mid), +small: F.Le(b, body), +fits: F.Le(1n+body, half),
    +near: F.Le(k, Nat.add(h, reach)), cap: I.Cap(r, k, h, m, c), +floor: F.Le(mid, low)) ->
    F.Le(high, Nat.add(Nat.add(low, Nat.mul(reach, Nat.add(half, half))), Nat.mul(m, Nat.add(body, body)))):
  match r cap:
    case True{} +cap:
      A.le([low, reach, half, m, body, high, k, b, h, c, mid, c2], [A.Hint{G.L{1n}, G.A{G.V{5n}, G.A{G.M{G.V{6n}, G.A{G.V{2n}, G.V{7n}}}, G.M{G.V{8n}, G.V{7n}}}},
        G.A{G.A{G.M{G.V{6n}, G.A{G.V{2n}, G.V{2n}}}, G.M{G.V{8n}, G.V{2n}}}, G.M{G.V{9n}, G.V{7n}}}},
        A.Hint{G.L{1n}, G.A{G.A{G.M{G.V{8n}, G.A{G.V{2n}, G.V{2n}}}, G.M{G.V{6n}, G.V{2n}}}, G.M{G.V{11n}, G.L{0n}}},
        G.A{G.V{10n}, G.A{G.M{G.V{8n}, G.A{G.V{2n}, G.L{0n}}}, G.M{G.V{6n}, G.L{0n}}}}}, A.Hint{G.M{G.L{2n}, G.V{3n}}, G.V{7n}, G.V{4n}},
        A.Hint{G.V{7n}, G.V{9n}, G.A{G.A{G.V{8n}, G.V{6n}}, G.A{G.V{3n}, G.V{3n}}}}, A.Hint{G.L{1n}, G.V{10n}, G.V{0n}}], G.V{5n},
        G.A{G.A{G.V{0n}, G.M{G.V{1n}, G.A{G.V{2n}, G.V{2n}}}}, G.M{G.V{3n}, G.A{G.V{4n}, G.V{4n}}}}, 0n, G.M{G.M{G.L{2n}, G.V{1n}}, G.V{2n}},
        (A.up(Nat.add(high, Nat.add(Nat.mul(k, Nat.add(half, b)), Nat.mul(h, b))), Nat.add(Nat.add(Nat.mul(k, Nat.add(half, half)), Nat.mul(h, half)), Nat.mul(c, b)),
        one), (A.down(Nat.add(mid, Nat.add(Nat.mul(h, Nat.add(half, 0n)), Nat.mul(k, 0n))),
        Nat.add(Nat.add(Nat.mul(h, Nat.add(half, half)), Nat.mul(k, half)), Nat.mul(c2, 0n)), two), (small, (cap, (floor, Unit{}))))), {==})
    case False{} Inl{+cap}:
      A.le([low, reach, half, m, body, high, k, b, c, mid, h, c2], [A.Hint{G.L{1n}, G.A{G.V{5n}, G.A{G.M{G.V{6n}, G.A{G.V{2n}, G.V{7n}}}, G.M{G.V{6n}, G.V{7n}}}},
        G.A{G.A{G.M{G.V{6n}, G.A{G.V{2n}, G.V{2n}}}, G.M{G.V{6n}, G.V{2n}}}, G.M{G.V{8n}, G.V{7n}}}},
        A.Hint{G.L{1n}, G.A{G.A{G.M{G.V{10n}, G.A{G.V{2n}, G.V{2n}}}, G.M{G.V{10n}, G.V{2n}}}, G.M{G.V{11n}, G.L{0n}}},
        G.A{G.V{9n}, G.A{G.M{G.V{10n}, G.A{G.V{2n}, G.L{0n}}}, G.M{G.V{10n}, G.L{0n}}}}}, A.Hint{G.M{G.L{2n}, G.V{3n}}, G.V{7n}, G.V{4n}},
        A.Hint{G.V{7n}, G.V{8n}, G.A{G.A{G.V{6n}, G.V{6n}}, G.A{G.V{3n}, G.V{3n}}}}, A.Hint{G.L{1n}, G.V{9n}, G.V{0n}},
        A.Hint{G.M{G.L{2n}, G.V{2n}}, G.V{6n}, G.A{G.V{10n}, G.V{1n}}}], G.V{5n}, G.A{G.A{G.V{0n}, G.M{G.V{1n}, G.A{G.V{2n}, G.V{2n}}}},
        G.M{G.V{3n}, G.A{G.V{4n}, G.V{4n}}}}, 0n, G.L{0n}, (A.up(Nat.add(high, Nat.add(Nat.mul(k, Nat.add(half, b)), Nat.mul(k, b))),
        Nat.add(Nat.add(Nat.mul(k, Nat.add(half, half)), Nat.mul(k, half)), Nat.mul(c, b)), one),
        (A.down(Nat.add(mid, Nat.add(Nat.mul(h, Nat.add(half, 0n)), Nat.mul(h, 0n))), Nat.add(Nat.add(Nat.mul(h, Nat.add(half, half)), Nat.mul(h, half)),
        Nat.mul(c2, 0n)), two), (small, (cap, (floor, (near, Unit{})))))), {==})
    case False{} Inr{+cap}:
      +rest = Nat.sub(half, b)
      +gap = Q.gap(b, half, A.le([half, b, body], [A.Hint{G.L{1n}, G.V{1n}, G.V{2n}}, A.Hint{G.L{1n}, G.A{G.L{1n}, G.V{2n}}, G.V{0n}}], G.V{1n}, G.V{0n}, 0n, G.L{1n},
        (small, (fits, Unit{})), {==}))
      A.le([low, reach, half, m, body, high, k, b, c, mid, h, c2, rest], [A.Hint{G.L{1n}, G.A{G.V{5n}, G.A{G.M{G.V{6n}, G.A{G.V{2n}, G.V{7n}}}, G.M{G.V{6n}, G.V{7n}}}},
        G.A{G.A{G.M{G.V{6n}, G.A{G.V{2n}, G.V{2n}}}, G.M{G.V{6n}, G.V{2n}}}, G.M{G.V{8n}, G.V{7n}}}},
        A.Hint{G.L{1n}, G.A{G.A{G.M{G.V{10n}, G.A{G.V{2n}, G.V{2n}}}, G.M{G.V{10n}, G.V{2n}}}, G.M{G.V{11n}, G.L{0n}}},
        G.A{G.V{9n}, G.A{G.M{G.V{10n}, G.A{G.V{2n}, G.L{0n}}}, G.M{G.V{10n}, G.L{0n}}}}}, A.Hint{G.V{3n}, G.V{7n}, G.V{4n}},
        A.Hint{G.V{7n}, G.V{8n}, G.A{G.A{G.V{10n}, G.V{6n}}, G.V{3n}}}, A.Hint{G.L{1n}, G.V{9n}, G.V{0n}},
        A.Hint{G.A{G.V{7n}, G.M{G.L{2n}, G.V{12n}}}, G.V{6n}, G.A{G.V{10n}, G.V{1n}}}, A.Hint{G.A{G.M{G.L{2n}, G.V{1n}}, G.M{G.L{2n}, G.V{10n}}}, G.A{G.V{7n}, G.V{12n}},
        G.V{2n}}, A.Hint{G.M{G.L{2n}, G.V{6n}}, G.V{2n}, G.A{G.V{7n}, G.V{12n}}}], G.V{5n},
        G.A{G.A{G.V{0n}, G.M{G.V{1n}, G.A{G.V{2n}, G.V{2n}}}}, G.M{G.V{3n}, G.A{G.V{4n}, G.V{4n}}}}, 0n, G.A{G.M{G.V{1n}, G.V{7n}}, G.M{G.V{3n}, G.V{4n}}},
        (A.up(Nat.add(high, Nat.add(Nat.mul(k, Nat.add(half, b)), Nat.mul(k, b))), Nat.add(Nat.add(Nat.mul(k, Nat.add(half, half)), Nat.mul(k, half)), Nat.mul(c, b)),
        one), (A.down(Nat.add(mid, Nat.add(Nat.mul(h, Nat.add(half, 0n)), Nat.mul(h, 0n))),
        Nat.add(Nat.add(Nat.mul(h, Nat.add(half, half)), Nat.mul(h, half)), Nat.mul(c2, 0n)), two),
        (small, (cap, (floor, (near, (A.up(Nat.add(b, rest), half, gap), (A.down(Nat.add(b, rest), half, gap), Unit{})))))))), {==})

def not_not(b: Bool) -> {Bool.not(Bool.not(b)) == b : Bool}:
  match b:
    case True{}:
      {==}
    case False{}:
      {==}

# The same for the other tile's side of the edge.
def end_back(+plan: P.Plan, +x_axis: Bool, +second: Bool, +a: Nat, +b: Nat) ->
    {heads(sloped(plan, x_axis, second, a, b), tall(plan, x_axis, second, a, b), tall(plan, x_axis, Bool.not(second), a, b))
      == T.end(C.seen(plan, tile(x_axis, Bool.not(second), a, b), x_axis), Bool.not(second)) : Nat}:
  +not = Bool.not(second)
  %sloped_back(plan, x_axis, second, a, b) : {heads(_, tall(plan, x_axis, second, a, b), tall(plan, x_axis, not, a, b)) == T.end(C.seen(plan, tile(x_axis, not, a, b), x_axis), not) : Nat}
  %not_not(second) : {heads(sloped(plan, x_axis, not, a, b), tall(plan, x_axis, _, a, b), tall(plan, x_axis, not, a, b)) == T.end(C.seen(plan, tile(x_axis, not, a, b), x_axis), not) : Nat}
  end_of(plan, x_axis, not, a, b)

def this_rises(+plan: P.Plan, +x_axis: Bool, +second: Bool, +a: Nat, +b: Nat, +half: Nat, +left: Bool, +c: Nat, +cs: F.Le(c, half)) ->
    Rises(half, tall(plan, x_axis, second, a, b), heads(sloped(plan, x_axis, second, a, b), tall(plan, x_axis, Bool.not(second), a, b), tall(plan, x_axis, second, a, b)),
      T.corner(C.seen(plan, tile(x_axis, second, a, b), x_axis), second, left), c, T.at(C.face(plan, tile(x_axis, second, a, b), x_axis), half, edge(second, half), X.place(left, half, c))):
  +n = tile(x_axis, second, a, b)
  +view = C.seen(plan, n, x_axis)
  %Equal.sym(Nat, heads(sloped(plan, x_axis, second, a, b), tall(plan, x_axis, Bool.not(second), a, b), tall(plan, x_axis, second, a, b)), T.end(view, second), end_of(plan, x_axis, second, a, b)) :
    Rises(half, tall(plan, x_axis, second, a, b), _, T.corner(view, second, left), c, T.at(C.face(plan, n, x_axis), half, edge(second, half), X.place(left, half, c)))
  edge_at(view, second, left, half, tall(plan, x_axis, second, a, b), c, cs)

def other_rises(+plan: P.Plan, +x_axis: Bool, +second: Bool, +a: Nat, +b: Nat, +half: Nat) ->
    Rises(half, tall(plan, x_axis, Bool.not(second), a, b), heads(sloped(plan, x_axis, second, a, b), tall(plan, x_axis, second, a, b), tall(plan, x_axis, Bool.not(second), a, b)),
      T.corner(C.seen(plan, tile(x_axis, Bool.not(second), a, b), x_axis), Bool.not(second), False{}), 0n, middle(plan, x_axis, Bool.not(second), a, b, half)):
  +not = Bool.not(second)
  +o = tile(x_axis, not, a, b)
  +view = C.seen(plan, o, x_axis)
  %Equal.sym(Nat, heads(sloped(plan, x_axis, second, a, b), tall(plan, x_axis, second, a, b), tall(plan, x_axis, not, a, b)), T.end(view, not), end_back(plan, x_axis, second, a, b)) :
    Rises(half, tall(plan, x_axis, not, a, b), _, T.corner(view, not, False{}), 0n, middle(plan, x_axis, not, a, b, half))
  edge_at(view, not, False{}, half, tall(plan, x_axis, not, a, b), 0n, F.yes(Nat.is_le(0n, half), O.zero_le(half)))

def Bound(+plan: P.Plan, +half: Nat, +body: Nat, +low: Nat, +high: Nat) -> Data:
  F.Le(high, Nat.add(Nat.add(low, Nat.mul(D.reach_of(plan), Nat.add(half, half))), Nat.mul(D.most(plan), Nat.add(body, body))))

def bound.at(+plan: P.Plan, +x_axis: Bool, +second: Bool, +a: Nat, +b: Nat, +half: Nat, +body: Nat, +g: Nat, +low: Nat, +high: Nat, +at: F.Same(g, J.meet(second, half, body)), +fits: F.Le(1n+body, half),
    +near: F.Le(tall(plan, x_axis, second, a, b), Nat.add(tall(plan, x_axis, Bool.not(second), a, b), D.reach_of(plan))),
    +that: E.Top(plan, x_axis, Bool.not(second), a, b, half, body, g, low), peak: Peak(plan, x_axis, second, a, b, half, body, high)) -> Bound(plan, half, body, low, high):
  (+left, (+c, (+cs, +same))) = peak
  +n = tile(x_axis, second, a, b)
  +o = tile(x_axis, Bool.not(second), a, b)
  +y = T.at(C.face(plan, n, x_axis), half, edge(second, half), X.place(left, half, c))
  lift_cap(sloped(plan, x_axis, second, a, b), tall(plan, x_axis, second, a, b), tall(plan, x_axis, Bool.not(second), a, b), D.most(plan), D.reach_of(plan), half, body,
    T.corner(C.seen(plan, n, x_axis), second, left), T.corner(C.seen(plan, o, x_axis), Bool.not(second), False{}), c, low, high, middle(plan, x_axis, Bool.not(second), a, b, half),
    %A.equal(y, high, same) : Rises(half, tall(plan, x_axis, second, a, b), heads(sloped(plan, x_axis, second, a, b), tall(plan, x_axis, Bool.not(second), a, b), tall(plan, x_axis, second, a, b)),
        T.corner(C.seen(plan, n, x_axis), second, left), c, _)
      this_rises(plan, x_axis, second, a, b, half, left, c, A.le([half, c, body], [A.Hint{G.L{1n}, G.V{1n}, G.V{2n}}, A.Hint{G.L{1n}, G.A{G.L{1n}, G.V{2n}}, G.V{0n}}],
        G.V{1n}, G.V{0n}, 0n, G.L{1n}, (cs, (fits, Unit{})), {==})),
    other_rises(plan, x_axis, second, a, b, half), cs, fits, near, cap_of(plan, x_axis, second, a, b, left),
    floor_low(plan, x_axis, second, a, b, half, body, g, low, at, fits, that))

def bound(+plan: P.Plan, +x_axis: Bool, +second: Bool, +a: Nat, +b: Nat, +half: Nat, +body: Nat, +g: Nat, +low: Nat, +high: Nat, +fits: F.Le(1n+body, half),
    +near: F.Le(tall(plan, x_axis, second, a, b), Nat.add(tall(plan, x_axis, Bool.not(second), a, b), D.reach_of(plan))),
    ends: E.Ends(plan, x_axis, second, a, b, half, body, g, low, high)) -> Bound(plan, half, body, low, high):
  (+at, (+that, (+this, _))) = ends
  bound.at(plan, x_axis, second, a, b, half, body, g, low, high, at, fits, near, that, peak(plan, x_axis, second, a, b, half, body, g, high, at, fits, this))
