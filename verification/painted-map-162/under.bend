import Base
import ../highest-support-162/order.bend as O
import ./map.bend as P
import ./statements.bend as L
import ./algebra.bend as G
import ./numbers.bend as N
import ./logic.bend as B
import ./tile.bend as T
import ./face.bend as F
import ./world.bend as W

# A way runs along x or along z from tile (a, b) to the next one, where `a` counts along the
# way and `b` across it. The body's center is `m` past the back edge of the first tile.

def spot(x_axis: Bool, a: Nat, b: Nat) -> P.Spot:
  match x_axis:
    case True{}:
      P.Spot{a, b}
    case False{}:
      P.Spot{b, a}

def center(x_axis: Bool, a: Nat, b: Nat, +half: Nat, m: Nat) -> P.Spot:
  spot(x_axis, Nat.add(Nat.mul(a, Nat.add(half, half)), m), Nat.add(Nat.mul(b, Nat.add(half, half)), half))

# The first or the second tile of the way, and where it starts.
def nth(second: Bool, +a: Nat) -> Nat:
  Bool.pick(Nat, second, 1n+a, a)

def start(second: Bool, +half: Nat) -> Nat:
  Bool.pick(Nat, second, Nat.add(half, half), 0n)

def row(second: Bool, +a: Nat, +half: Nat, +u: Nat) ->
    {Nat.add(Nat.mul(nth(second, a), Nat.add(half, half)), u) == Nat.add(Nat.mul(a, Nat.add(half, half)), Nat.add(start(second, half), u)) : Nat}:
  match second:
    case True{}:
      G.same_value([Nat.add(half, half), Nat.mul(a, Nat.add(half, half)), u], G.A{G.A{G.a(), G.b()}, G.c()}, G.A{G.b(), G.A{G.a(), G.c()}}, {==})
    case False{}:
      {==}

# ---------------- From a tile to the map ----------------

def put(+plan: P.Plan, x_axis: Bool, +half: Nat, +body: Nat, +a: Nat, +b: Nat, +m: Nat, +t: Nat, +u: Nat, +v: Nat,
    painted: B.Yes(P.painted(plan, spot(x_axis, t, b))), on: L.AtMost(u, Nat.add(half, half)), across: L.AtMost(v, Nat.add(half, half)),
    near: L.Near(Nat.add(Nat.mul(t, Nat.add(half, half)), u), Nat.add(Nat.mul(a, Nat.add(half, half)), m), body),
    beside: L.Near(Nat.add(Nat.mul(b, Nat.add(half, half)), v), Nat.add(Nat.mul(b, Nat.add(half, half)), half), body)) ->
    L.Under(plan, half, body, center(x_axis, a, b, half, m), spot(x_axis, t, b), Bool.pick(Nat, x_axis, u, v), Bool.pick(Nat, x_axis, v, u)):
  match x_axis:
    case True{}:
      (painted, ((on, across), (near, beside)))
    case False{}:
      (painted, ((across, on), (beside, near)))

# A place on one of the two tiles, in the words of the law.
def place(+plan: P.Plan, +x_axis: Bool, +second: Bool, +half: Nat, +body: Nat, +a: Nat, +b: Nat, +m: Nat, +u: Nat, +v: Nat,
    painted: B.Yes(P.painted(plan, spot(x_axis, nth(second, a), b))), wide: L.AtMost(body, m),
    along: T.Along(start(second, half), half, body, Nat.sub(m, body), u), near: Pair(L.Near(v, half, body), L.AtMost(v, Nat.add(half, half)))) ->
    L.Under(plan, half, body, center(x_axis, a, b, half, m), spot(x_axis, nth(second, a), b), Bool.pick(Nat, x_axis, u, v), Bool.pick(Nat, x_axis, v, u)):
  (on, stretch) = along
  (beside, across) = near
  put(plan, x_axis, half, body, a, b, m, nth(second, a), u, v, painted, on, across,
    %Equal.sym(Nat, Nat.add(Nat.mul(nth(second, a), Nat.add(half, half)), u), Nat.add(Nat.mul(a, Nat.add(half, half)), Nat.add(start(second, half), u)), row(second, a, half, u)) :
      L.Near(_, Nat.add(Nat.mul(a, Nat.add(half, half)), m), body)
      W.near_add(Nat.mul(a, Nat.add(half, half)), Nat.add(start(second, half), u), m, body,
        W.unstretch(Nat.add(start(second, half), u), m, body, wide, stretch)),
    W.near_add(Nat.mul(b, Nat.add(half, half)), v, half, body, beside))

# ---------------- From the map to a tile ----------------

# The place is on this tile of the way, under the body.
def OnTile(+x_axis: Bool, +second: Bool, +half: Nat, +body: Nat, +a: Nat, +b: Nat, +m: Nat, +t: P.Spot, +p: Nat, +q: Nat) -> Type:
  Pair({t == spot(x_axis, nth(second, a), b) : P.Spot},
    Pair(T.Along(start(second, half), half, body, Nat.sub(m, body), Bool.pick(Nat, x_axis, p, q)), L.Near(Bool.pick(Nat, x_axis, q, p), half, body)))

def Seen(+x_axis: Bool, +half: Nat, +body: Nat, +a: Nat, +b: Nat, +m: Nat, +t: P.Spot, +p: Nat, +q: Nat) -> Type:
  Or(OnTile(x_axis, False{}, half, body, a, b, m, t, p, q), OnTile(x_axis, True{}, half, body, a, b, m, t, p, q))

def spot_same(x_axis: Bool, -i: Nat, -j: Nat, -a: Nat, -b: Nat, ia: {i == a : Nat}, jb: {j == b : Nat}) ->
    {spot(x_axis, i, j) == spot(x_axis, a, b) : P.Spot}:
  %ia : {spot(x_axis, i, j) == spot(x_axis, _, b) : P.Spot}
  %jb : {spot(x_axis, i, j) == spot(x_axis, i, _) : P.Spot}
  {==}

def seen.on(+x_axis: Bool, +half: Nat, +body: Nat, +a: Nat, +b: Nat, +m: Nat, +i: Nat, +j: Nat, +u: Nat, +v: Nat,
    on: L.AtMost(u, Nat.add(half, half)), wide: L.AtMost(body, m), spots: W.Spots(a, i, u, m, half, body), row: Pair({j == b : Nat}, L.Near(v, half, body))) ->
    Or(Pair({spot(x_axis, i, j) == spot(x_axis, a, b) : P.Spot}, Pair(T.Along(0n, half, body, Nat.sub(m, body), u), L.Near(v, half, body))),
      Pair({spot(x_axis, i, j) == spot(x_axis, 1n+a, b) : P.Spot}, Pair(T.Along(Nat.add(half, half), half, body, Nat.sub(m, body), u), L.Near(v, half, body)))):
  match spots:
    case Inl{(ia, near)}:
      match row:
        case (jb, beside):
          Inl{(spot_same(x_axis, i, j, a, b, ia, jb), ((on, W.stretch(u, m, body, wide, near)), beside))}
    case Inr{(ia, near)}:
      match row:
        case (jb, beside):
          Inr{(spot_same(x_axis, i, j, 1n+a, b, ia, jb), ((on, W.stretch(Nat.add(Nat.add(half, half), u), m, body, wide, near)), beside))}

def fits_three(-half: Nat, -body: Nat, fits: L.AtMost(1n+body, half)) ->
    Pair(Pair(L.AtMost(1n+body, half), L.AtMost(1n+body, half)), Pair(L.AtMost(1n+body, half), L.AtMost(1n+body, half))):
  %fits : Pair(Pair({Nat.is_le(1n+body, half) == _ : Bool}, {Nat.is_le(1n+body, half) == _ : Bool}),
    Pair({Nat.is_le(1n+body, half) == _ : Bool}, {Nat.is_le(1n+body, half) == _ : Bool}))
  (({==}, {==}), ({==}, {==}))

def seen.at(+x_axis: Bool, +half: Nat, +body: Nat, +a: Nat, +b: Nat, +m: Nat, +i: Nat, +j: Nat, +u: Nat, +v: Nat,
    on: Pair(L.AtMost(u, Nat.add(half, half)), L.AtMost(u, Nat.add(half, half))), across: L.AtMost(v, Nat.add(half, half)),
    near: L.Near(Nat.add(Nat.mul(i, Nat.add(half, half)), u), Nat.add(Nat.mul(a, Nat.add(half, half)), m), body),
    beside: L.Near(Nat.add(Nat.mul(j, Nat.add(half, half)), v), Nat.add(Nat.mul(b, Nat.add(half, half)), half), body),
    wide: L.AtMost(body, m), long: L.AtMost(half, m), short: L.AtMost(m, Nat.add(half, Nat.add(half, half))),
    fits: Pair(Pair(L.AtMost(1n+body, half), L.AtMost(1n+body, half)), Pair(L.AtMost(1n+body, half), L.AtMost(1n+body, half)))) ->
    Or(Pair({spot(x_axis, i, j) == spot(x_axis, a, b) : P.Spot}, Pair(T.Along(0n, half, body, Nat.sub(m, body), u), L.Near(v, half, body))),
      Pair({spot(x_axis, i, j) == spot(x_axis, 1n+a, b) : P.Spot}, Pair(T.Along(Nat.add(half, half), half, body, Nat.sub(m, body), u), L.Near(v, half, body)))):
  (one, other) = on
  (fits1, fits2) = fits
  seen.on(x_axis, half, body, a, b, m, i, j, u, v, one, wide,
    W.spots(a, i, u, m, half, body, other, near, long, short, fits1),
    W.same_row(b, j, v, half, body, across, beside, fits2))

# Nothing else on the map is under the body: a place that is, is on one of the two tiles.
def seen(+plan: P.Plan, x_axis: Bool, +half: Nat, +body: Nat, +a: Nat, +b: Nat, +m: Nat, t: P.Spot, +p: Nat, +q: Nat,
    under: L.Under(plan, half, body, center(x_axis, a, b, half, m), t, p, q),
    wide: L.AtMost(body, m), long: L.AtMost(half, m), short: L.AtMost(m, Nat.add(half, Nat.add(half, half))), fits: L.AtMost(1n+body, half)) ->
    Seen(x_axis, half, body, a, b, m, t, p, q):
  match x_axis t:
    case True{} P.Spot{+i, +j}:
      (_, ((on, across), (near, beside))) = under
      seen.at(True{}, half, body, a, b, m, i, j, p, q, N.two(Bool, Nat.is_le(p, Nat.add(half, half)), True{}, on), across, near, beside,
        wide, long, short, fits_three(half, body, fits))
    case False{} P.Spot{+i, +j}:
      (_, ((across, on), (beside, near))) = under
      seen.at(False{}, half, body, a, b, m, j, i, q, p, N.two(Bool, Nat.is_le(q, Nat.add(half, half)), True{}, on), across, near, beside,
        wide, long, short, fits_three(half, body, fits))

# The height there, as the tile's view of its floor.
def floor(+plan: P.Plan, +t: P.Spot, x_axis: Bool, +half: Nat, +p: Nat, +q: Nat) ->
    {T.at(F.face(plan, t, x_axis), half, Bool.pick(Nat, x_axis, p, q), Bool.pick(Nat, x_axis, q, p)) == L.floor(plan, t, half, p, q) : Nat}:
  match x_axis:
    case True{}:
      F.floor(plan, t, True{}, half, p, q)
    case False{}:
      F.floor(plan, t, False{}, half, q, p)
