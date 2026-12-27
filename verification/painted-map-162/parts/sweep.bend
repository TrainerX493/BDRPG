import Base
import ../../highest-support-162/subject.bend as S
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
import ./tile.bend as T
import ./under.bend as U
import ./way.bend as V
import ./jump.bend as J
import ./ledge.bend as E
import ./group.bend as I
import ./clear.bend as C
import ./surface.bend as K
import ./room.bend as D

# The model finds nothing in the way between two joined tiles.

# ---------------- A place inside the body is no higher than the lower height ----------------

# This tile counts just before `g` and just after it.
def counts(second: Bool, +half: Nat, +body: Nat, +g: Nat) -> Bool:
  Bool.pick(Bool, second, Nat.is_lt(half, Nat.add(g, body)), Nat.is_lt(g, Nat.add(half, body)))

def strict_counts(second: Bool, +n: Nat, +a: Nat, +u: Nat, +half: Nat, +body: Nat, +g: Nat, +same: F.Same(n, U.nth(second, a)), +uw: F.Le(u, Nat.add(half, half)),
    in: C.Strict(Nat.add(Nat.mul(n, Nat.add(half, half)), u), Nat.add(Nat.mul(a, Nat.add(half, half)), Nat.add(half, g)), body)) -> F.Yes(counts(second, half, body, g)):
  match second:
    case True{}:
      (+one, _) = in
      J.to_lt(half, Nat.add(g, body), A.le([g, body, half, n, a, u], [A.Hint{G.M{G.L{2n}, G.V{2n}}, G.A{G.L{1n}, G.V{4n}}, G.V{3n}},
        A.Hint{G.L{1n}, G.A{G.L{1n}, G.A{G.M{G.V{3n}, G.A{G.V{2n}, G.V{2n}}}, G.V{5n}}}, G.A{G.A{G.M{G.V{4n}, G.A{G.V{2n}, G.V{2n}}}, G.A{G.V{2n}, G.V{0n}}}, G.V{1n}}}],
        G.A{G.L{1n}, G.V{2n}}, G.A{G.V{0n}, G.V{1n}}, 0n, G.V{5n}, (A.down(n, Nat.add(1n, a), same), (one, Unit{})), {==}))
    case False{}:
      (_, +other) = in
      J.to_lt(g, Nat.add(half, body), A.le([half, body, g, n, a, u], [A.Hint{G.M{G.L{2n}, G.V{0n}}, G.V{3n}, G.V{4n}}, A.Hint{G.L{1n}, G.V{5n}, G.A{G.V{0n}, G.V{0n}}},
        A.Hint{G.L{1n}, G.A{G.L{1n}, G.A{G.M{G.V{4n}, G.A{G.V{0n}, G.V{0n}}}, G.A{G.V{0n}, G.V{2n}}}}, G.A{G.A{G.M{G.V{3n}, G.A{G.V{0n}, G.V{0n}}}, G.V{5n}}, G.V{1n}}}],
        G.A{G.L{1n}, G.V{2n}}, G.A{G.V{0n}, G.V{1n}}, 0n, G.L{0n}, (A.up(n, a, same), (uw, (other, Unit{}))), {==}))

def along(+a: Nat, +half: Nat, +g: Nat) -> Nat:
  Nat.add(Nat.mul(a, Nat.add(half, half)), Nat.add(half, g))

def beside(+b: Nat, +half: Nat) -> Nat:
  Nat.add(Nat.mul(b, Nat.add(half, half)), half)

# The place `p`, `q` of the tile at column `i` and row `j` is painted and inside the body.
def Inside(+plan: P.Plan, x_axis: Bool, +a: Nat, +b: Nat, +half: Nat, +body: Nat, +g: Nat, +i: Nat, +j: Nat, +p: Nat, +q: Nat) -> Data:
  match x_axis:
    case True{}:
      C.In(plan, half, body, along(a, half, g), beside(b, half), i, j, p, q)
    case False{}:
      C.In(plan, half, body, beside(b, half), along(a, half, g), i, j, p, q)

def under(+plan: P.Plan, x_axis: Bool, +a: Nat, +b: Nat, +half: Nat, +body: Nat, +g: Nat, +i: Nat, +j: Nat, +p: Nat, +q: Nat, in: Inside(plan, x_axis, a, b, half, body, g, i, j, p, q)) ->
    L.Under(plan, half, body, E.Center(x_axis, a, b, half, g), P.Spot{i, j}, p, q):
  match x_axis:
    case True{}:
      C.under(plan, half, body, along(a, half, g), beside(b, half), i, j, p, q, in)
    case False{}:
      C.under(plan, half, body, beside(b, half), along(a, half, g), i, j, p, q, in)

def column(s: P.Spot) -> Nat:
  P.Spot{x, _} = s
  x

def row(s: P.Spot) -> Nat:
  P.Spot{_, z} = s
  z

def tile_counts(+plan: P.Plan, x_axis: Bool, +second: Bool, +a: Nat, +b: Nat, +half: Nat, +body: Nat, +g: Nat, +i: Nat, +j: Nat, +p: Nat, +q: Nat, in: Inside(plan, x_axis, a, b, half, body, g, i, j, p, q),
    same: {P.Spot{i, j} == V.tile_spot(x_axis, second, a, b) : P.Spot}) -> F.Yes(counts(second, half, body, g)):
  match x_axis:
    case True{}:
      (_, (+pw, (_, (+one, _)))) = in
      strict_counts(second, i, a, p, half, body, g, A.is_same(i, U.nth(second, a), Equal.cong(P.Spot, Nat, s => column(s), P.Spot{i, j}, P.Spot{U.nth(second, a), b}, same)), pw, one)
    case False{}:
      (_, (_, (+qw, (_, +other)))) = in
      strict_counts(second, j, a, q, half, body, g, A.is_same(j, U.nth(second, a), Equal.cong(P.Spot, Nat, s => row(s), P.Spot{i, j}, P.Spot{b, U.nth(second, a)}, same)), qw, other)

def below.on(+plan: P.Plan, +x_axis: Bool, +second: Bool, +a: Nat, +b: Nat, +half: Nat, +body: Nat, +g: Nat, +low: Nat, y: Maybe<&2, Nat>, +t: P.Spot, +p: Nat, +q: Nat, +less: D.Below(y, low),
    tops: V.Tops(plan, x_axis, second, a, b, half, body, Nat.add(half, g), y), on: U.OnTile(x_axis, second, half, body, a, b, Nat.add(half, g), t, p, q)) -> F.Le(L.floor(plan, t, half, p, q), low):
  match y:
    case None{}:
      Empty.absurd(F.Le(L.floor(plan, t, half, p, q), low), V.not_there(plan, x_axis, second, half, body, a, b, Nat.add(half, g), t, p, q, on, tops))
    case Some{+y}:
      A.trans(L.floor(plan, t, half, p, q), y, low, E.above.on(plan, x_axis, second, a, b, half, body, g, y, t, p, q, on, tops), less)

def counted(r: Bool, -a: Data, +yes: F.Yes(r), i: I.If(r, a)) -> a:
  match r:
    case True{}:
      i
    case False{}:
      Empty.absurd(a, yes)

def Lower(+plan: P.Plan, +x_axis: Bool, +second: Bool, +a: Nat, +b: Nat, +half: Nat, +body: Nat, +g: Nat, +low: Nat) -> Data:
  I.If(counts(second, half, body, g), D.Below(D.top(plan, x_axis, second, a, b, half, body, g), low))

def below.at(+plan: P.Plan, +x_axis: Bool, +second: Bool, +a: Nat, +b: Nat, +half: Nat, +body: Nat, +g: Nat, +low: Nat, +fits: F.Le(1n+body, half), +i: Nat, +j: Nat, +p: Nat, +q: Nat,
    +in: Inside(plan, x_axis, a, b, half, body, g, i, j, p, q), +less: Lower(plan, x_axis, second, a, b, half, body, g, low),
    same: Pair({P.Spot{i, j} == V.tile_spot(x_axis, second, a, b) : P.Spot}, {P.Spot{i, j} == V.tile_spot(x_axis, second, a, b) : P.Spot}), place: E.OnBody(x_axis, second, half, body, Nat.add(half, g), p, q)) ->
    F.Le(L.floor(plan, P.Spot{i, j}, half, p, q), low):
  (one, other) = same
  +y = D.top(plan, x_axis, second, a, b, half, body, g)
  below.on(plan, x_axis, second, a, b, half, body, g, low, y, P.Spot{i, j}, p, q,
    counted(counts(second, half, body, g), D.Below(y, low), tile_counts(plan, x_axis, second, a, b, half, body, g, i, j, p, q, in, one), less),
    V.tops(plan, x_axis, second, a, b, half, body, Nat.add(half, g), V.narrow(half, body, F.true(Nat.is_le(1n+body, half), fits))), (other, place))

def below.tile(+plan: P.Plan, +x_axis: Bool, +second: Bool, +a: Nat, +b: Nat, +half: Nat, +body: Nat, +g: Nat, +low: Nat, +fits: F.Le(1n+body, half), +i: Nat, +j: Nat, +p: Nat, +q: Nat,
    +in: Inside(plan, x_axis, a, b, half, body, g, i, j, p, q), +less: Lower(plan, x_axis, second, a, b, half, body, g, low), on: U.OnTile(x_axis, second, half, body, a, b, Nat.add(half, g), P.Spot{i, j}, p, q)) ->
    F.Le(L.floor(plan, P.Spot{i, j}, half, p, q), low):
  (at, place) = on
  below.at(plan, x_axis, second, a, b, half, body, g, low, fits, i, j, p, q, in, less, E.two_same(P.Spot{i, j}, V.tile_spot(x_axis, second, a, b), at), place)

def below.seen(+plan: P.Plan, +x_axis: Bool, +a: Nat, +b: Nat, +half: Nat, +body: Nat, +g: Nat, +low: Nat, +fits: F.Le(1n+body, half), +i: Nat, +j: Nat, +p: Nat, +q: Nat,
    +in: Inside(plan, x_axis, a, b, half, body, g, i, j, p, q), +one: Lower(plan, x_axis, False{}, a, b, half, body, g, low), +two: Lower(plan, x_axis, True{}, a, b, half, body, g, low),
    seen: U.Seen(x_axis, half, body, a, b, Nat.add(half, g), P.Spot{i, j}, p, q)) -> F.Le(L.floor(plan, P.Spot{i, j}, half, p, q), low):
  match seen:
    case Inl{on}:
      below.tile(plan, x_axis, False{}, a, b, half, body, g, low, fits, i, j, p, q, in, one, on)
    case Inr{on}:
      below.tile(plan, x_axis, True{}, a, b, half, body, g, low, fits, i, j, p, q, in, two, on)

def below(+plan: P.Plan, +x_axis: Bool, +a: Nat, +b: Nat, +half: Nat, +body: Nat, +g: Nat, +low: Nat, +fits: F.Le(1n+body, half), +end: F.Le(g, Nat.add(half, half)), +i: Nat, +j: Nat, +p: Nat, +q: Nat,
    +in: Inside(plan, x_axis, a, b, half, body, g, i, j, p, q), +one: Lower(plan, x_axis, False{}, a, b, half, body, g, low), +two: Lower(plan, x_axis, True{}, a, b, half, body, g, low)) ->
    F.Le(L.floor(plan, P.Spot{i, j}, half, p, q), low):
  below.seen(plan, x_axis, a, b, half, body, g, low, fits, i, j, p, q, in, one, two,
    V.seen(plan, x_axis, half, body, a, b, Nat.add(half, g), P.Spot{i, j}, p, q, E.room(half, body, g, end, fits), under(plan, x_axis, a, b, half, body, g, i, j, p, q, in)))

# ---------------- One place ----------------

def not_yes(b: Bool, no: F.Yes(b) -> Empty) -> F.Yes(Bool.not(b)):
  match b:
    case True{}:
      no(Unit{})
    case False{}:
      Unit{}

def two_yes(a: Bool, -b: Bool, yes: F.Yes(a && b)) -> F.Both(F.Yes(a), F.Yes(b)):
  match a:
    case True{}:
      (Unit{}, yes)
    case False{}:
      Empty.absurd(F.Both(F.Yes(False{}), F.Yes(b)), yes)

# The place `x`, `z` of the map is strictly inside the body's square.
def Square(x_axis: Bool, +a: Nat, +b: Nat, +half: Nat, +body: Nat, +g: Nat, +x: Nat, +z: Nat) -> Data:
  match x_axis:
    case True{}:
      F.Both(C.Strict(x, along(a, half, g), body), C.Strict(z, beside(b, half), body))
    case False{}:
      F.Both(C.Strict(x, beside(b, half), body), C.Strict(z, along(a, half, g), body))

def inside_tile(+plan: P.Plan, x_axis: Bool, +a: Nat, +b: Nat, +half: Nat, +body: Nat, +g: Nat, +i: Nat, +j: Nat, +x: Nat, +z: Nat, +p: Nat, +q: Nat, +painted: F.Yes(P.painted(plan, P.Spot{i, j})),
    square: Square(x_axis, a, b, half, body, g, x, z), +px: F.Same(x, Nat.add(Nat.mul(i, Nat.add(half, half)), p)), +qz: F.Same(z, Nat.add(Nat.mul(j, Nat.add(half, half)), q)),
    +pw: F.Le(p, Nat.add(half, half)), +qw: F.Le(q, Nat.add(half, half))) -> Inside(plan, x_axis, a, b, half, body, g, i, j, p, q):
  match x_axis:
    case True{}:
      (+one, +other) = square
      (painted, (pw, (qw, (%A.equal(x, Nat.add(Nat.mul(i, Nat.add(half, half)), p), px) : C.Strict(_, along(a, half, g), body)
          one, %A.equal(z, Nat.add(Nat.mul(j, Nat.add(half, half)), q), qz) : C.Strict(_, beside(b, half), body)
          other))))
    case False{}:
      (+one, +other) = square
      (painted, (pw, (qw, (%A.equal(x, Nat.add(Nat.mul(i, Nat.add(half, half)), p), px) : C.Strict(_, beside(b, half), body)
          one, %A.equal(z, Nat.add(Nat.mul(j, Nat.add(half, half)), q), qz) : C.Strict(_, along(a, half, g), body)
          other))))

def height_at(+plan: P.Plan, +i: Nat, +j: Nat, +half: Nat, +x: Nat, +z: Nat) -> Nat:
  +w = Nat.add(half, half)
  M.surface(M.shape(plan, M.ramps(plan), P.Spot{i, j}), half, P.height(plan, P.Spot{i, j}), Nat.sub(x, Nat.mul(i, w)), Nat.sub(z, Nat.mul(j, w)))

def place_free.on(+plan: P.Plan, +x_axis: Bool, +a: Nat, +b: Nat, +half: Nat, +body: Nat, +g: Nat, +low: Nat, +fits: F.Le(1n+body, half), +end: F.Le(g, Nat.add(half, half)), +i: Nat, +j: Nat, +x: Nat, +z: Nat,
    +painted: F.Yes(P.painted(plan, P.Spot{i, j})), +one: Lower(plan, x_axis, False{}, a, b, half, body, g, low), +two: Lower(plan, x_axis, True{}, a, b, half, body, g, low),
    +square: Square(x_axis, a, b, half, body, g, x, z), +west: F.Le(Nat.mul(i, Nat.add(half, half)), x), +east: F.Le(x, Nat.add(Nat.mul(i, Nat.add(half, half)), Nat.add(half, half))),
    +north: F.Le(Nat.mul(j, Nat.add(half, half)), z), +south: F.Le(z, Nat.add(Nat.mul(j, Nat.add(half, half)), Nat.add(half, half))), +above: F.Yes(Nat.is_lt(low, height_at(plan, i, j, half, x, z)))) -> Empty:
  +w = Nat.add(half, half)
  +iw = Nat.mul(i, w)
  +jw = Nat.mul(j, w)
  +p = Nat.sub(x, iw)
  +q = Nat.sub(z, jw)
  +px = Q.gap(iw, x, west)
  +qz = Q.gap(jw, z, north)
  +pw = {A.le([half, p, i, x], [A.Hint{G.L{1n}, G.A{G.M{G.V{2n}, G.A{G.V{0n}, G.V{0n}}}, G.V{1n}}, G.V{3n}},
    A.Hint{G.L{1n}, G.V{3n}, G.A{G.M{G.V{2n}, G.A{G.V{0n}, G.V{0n}}}, G.A{G.V{0n}, G.V{0n}}}}], G.V{1n}, G.A{G.V{0n}, G.V{0n}}, 0n, G.L{0n},
    (A.up(Nat.add(Nat.mul(i, Nat.add(half, half)), p), x, px), (east, Unit{})), {==}) : F.Le(p, w)}
  +qw = {A.le([half, q, j, z], [A.Hint{G.L{1n}, G.A{G.M{G.V{2n}, G.A{G.V{0n}, G.V{0n}}}, G.V{1n}}, G.V{3n}},
    A.Hint{G.L{1n}, G.V{3n}, G.A{G.M{G.V{2n}, G.A{G.V{0n}, G.V{0n}}}, G.A{G.V{0n}, G.V{0n}}}}], G.V{1n}, G.A{G.V{0n}, G.V{0n}}, 0n, G.L{0n},
    (A.up(Nat.add(Nat.mul(j, Nat.add(half, half)), q), z, qz), (south, Unit{})), {==}) : F.Le(q, w)}
  +y = height_at(plan, i, j, half, x, z)
  +f = L.floor(plan, P.Spot{i, j}, half, p, q)
  +same = K.surface(plan, P.Spot{i, j}, half, p, q, pw, qw)
  +less = below(plan, x_axis, a, b, half, body, g, low, fits, end, i, j, p, q,
    inside_tile(plan, x_axis, a, b, half, body, g, i, j, x, z, p, q, painted, square, J.back(Nat.add(iw, p), x, px), J.back(Nat.add(jw, q), z, qz), pw, qw), one, two)
  +strict = J.lt(low, y, above)
  A.le([y, f, low], [A.Hint{G.L{1n}, G.V{0n}, G.V{1n}}, A.Hint{G.L{1n}, G.V{1n}, G.V{2n}}, A.Hint{G.L{1n}, G.A{G.L{1n}, G.V{2n}}, G.V{0n}}], G.L{1n}, G.L{0n}, 0n,
    G.L{0n}, (A.up(y, f, same), (less, (strict, Unit{}))), {==})

def Six(-a: Bool, -b: Bool, -c: Bool, -d: Bool, -e: Bool) -> Data:
  F.Both(F.Yes(a), F.Both(F.Yes(b), F.Both(F.Yes(c), F.Both(F.Yes(d), F.Yes(e)))))

def six(a: Bool, b: Bool, c: Bool, d: Bool, e: Bool, -f: Bool, yes: F.Yes(a && b && c && d && e && f)) -> Six(a, b, c, d, e):
  match a b c d e:
    case True{} True{} True{} True{} True{}:
      (Unit{}, (Unit{}, (Unit{}, (Unit{}, Unit{}))))
    case False{} b c d e:
      Empty.absurd(Six(False{}, b, c, d, e), yes)
    case True{} False{} c d e:
      Empty.absurd(Six(True{}, False{}, c, d, e), yes)
    case True{} True{} False{} d e:
      Empty.absurd(Six(True{}, True{}, False{}, d, e), yes)
    case True{} True{} True{} False{} e:
      Empty.absurd(Six(True{}, True{}, True{}, False{}, e), yes)
    case True{} True{} True{} True{} False{}:
      Empty.absurd(Six(True{}, True{}, True{}, True{}, False{}), yes)

def place_free.six(+plan: P.Plan, +x_axis: Bool, +a: Nat, +b: Nat, +half: Nat, +body: Nat, +g: Nat, +low: Nat, +fits: F.Le(1n+body, half), +end: F.Le(g, Nat.add(half, half)), +i: Nat, +j: Nat, +x: Nat, +z: Nat,
    +painted: F.Yes(P.painted(plan, P.Spot{i, j})), +one: Lower(plan, x_axis, False{}, a, b, half, body, g, low), +two: Lower(plan, x_axis, True{}, a, b, half, body, g, low),
    +square: Square(x_axis, a, b, half, body, g, x, z),
    six: Six(Nat.is_le(Nat.mul(i, Nat.add(half, half)), x), Nat.is_le(x, Nat.add(Nat.mul(i, Nat.add(half, half)), Nat.add(half, half))),
      Nat.is_le(Nat.mul(j, Nat.add(half, half)), z), Nat.is_le(z, Nat.add(Nat.mul(j, Nat.add(half, half)), Nat.add(half, half))), Nat.is_lt(low, height_at(plan, i, j, half, x, z)))) -> Empty:
  (+west, (+east, (+north, (+south, +above)))) = six
  place_free.on(plan, x_axis, a, b, half, body, g, low, fits, end, i, j, x, z, painted, one, two, square, west, east, north, south, above)

# No place inside the body is above the lower height and below the top.
def place_free(+plan: P.Plan, +x_axis: Bool, +a: Nat, +b: Nat, +half: Nat, +body: Nat, +g: Nat, +low: Nat, +roof: Nat, +fits: F.Le(1n+body, half), +end: F.Le(g, Nat.add(half, half)), +i: Nat, +j: Nat, +x: Nat, +z: Nat,
    +painted: F.Yes(P.painted(plan, P.Spot{i, j})), +one: Lower(plan, x_axis, False{}, a, b, half, body, g, low), +two: Lower(plan, x_axis, True{}, a, b, half, body, g, low),
    +square: Square(x_axis, a, b, half, body, g, x, z)) ->
    F.Yes(M.free_at(M.shape(plan, M.ramps(plan), P.Spot{i, j}), half, P.height(plan, P.Spot{i, j}), Nat.mul(i, Nat.add(half, half)), Nat.mul(j, Nat.add(half, half)), low, roof, x, z)):
  +w = Nat.add(half, half)
  +iw = Nat.mul(i, w)
  +jw = Nat.mul(j, w)
  +y = height_at(plan, i, j, half, x, z)
  not_yes(Nat.is_le(iw, x) && Nat.is_le(x, Nat.add(iw, w)) && Nat.is_le(jw, z) && Nat.is_le(z, Nat.add(jw, w)) && Nat.is_lt(low, y) && Nat.is_lt(y, roof),
    yes => place_free.six(plan, x_axis, a, b, half, body, g, low, fits, end, i, j, x, z, painted, one, two, square,
      six(Nat.is_le(iw, x), Nat.is_le(x, Nat.add(iw, w)), Nat.is_le(jw, z), Nat.is_le(z, Nat.add(jw, w)), Nat.is_lt(low, y), Nat.is_lt(y, roof), yes)))

# ---------------- Every place inside the body ----------------

def and_yes(a: Bool, -b: Bool, one: F.Yes(a), other: F.Yes(b)) -> F.Yes(a && b):
  match a:
    case True{}:
      other
    case False{}:
      one

# The corner of the body's square, and a place `1 + k` and `1 + n` steps from it.
def corner_x(x_axis: Bool, +a: Nat, +b: Nat, +half: Nat, +body: Nat, +g: Nat) -> Nat:
  Nat.sub(Bool.pick(Nat, x_axis, along(a, half, g), beside(b, half)), body)

def corner_z(x_axis: Bool, +a: Nat, +b: Nat, +half: Nat, +body: Nat, +g: Nat) -> Nat:
  Nat.sub(Bool.pick(Nat, x_axis, beside(b, half), along(a, half, g)), body)

def one_side(+c: Nat, +body: Nat, +k: Nat, +room: F.Le(body, c), +small: F.Le(2n+k, Nat.add(body, body))) -> C.Strict(Nat.add(Nat.sub(c, body), 1n+k), c, body):
  +r = Nat.sub(c, body)
  +gap = Q.gap(body, c, room)
  (A.le([c, body, r, k], [A.Hint{G.L{1n}, G.A{G.V{1n}, G.V{2n}}, G.V{0n}}, A.Hint{G.L{1n}, G.A{G.L{2n}, G.V{3n}}, G.A{G.V{1n}, G.V{1n}}}],
    G.A{G.L{1n}, G.A{G.V{2n}, G.A{G.L{1n}, G.V{3n}}}}, G.A{G.V{0n}, G.V{1n}}, 0n, G.L{0n}, (A.up(Nat.add(body, r), c, gap), (small, Unit{})), {==}),
    A.le([r, k, body, c], [A.Hint{G.L{1n}, G.V{3n}, G.A{G.V{2n}, G.V{0n}}}], G.A{G.L{1n}, G.V{3n}}, G.A{G.A{G.V{0n}, G.A{G.L{1n}, G.V{1n}}}, G.V{2n}}, 0n, G.V{1n},
    (A.down(Nat.add(body, r), c, gap), Unit{}), {==}))

def square.on(x_axis: Bool, +a: Nat, +b: Nat, +half: Nat, +body: Nat, +g: Nat, +k: Nat, +n: Nat, +one: F.Le(body, along(a, half, g)), +two: F.Le(body, beside(b, half)), +ks: F.Le(2n+k, Nat.add(body, body)), +ns: F.Le(2n+n, Nat.add(body, body))) ->
    Square(x_axis, a, b, half, body, g, Nat.add(corner_x(x_axis, a, b, half, body, g), 1n+k), Nat.add(corner_z(x_axis, a, b, half, body, g), 1n+n)):
  match x_axis:
    case True{}:
      (one_side(along(a, half, g), body, k, one, ks), one_side(beside(b, half), body, n, two, ns))
    case False{}:
      (one_side(beside(b, half), body, k, two, ks), one_side(along(a, half, g), body, n, one, ns))

def square(x_axis: Bool, +a: Nat, +b: Nat, +half: Nat, +body: Nat, +g: Nat, +k: Nat, +n: Nat, +fits: F.Le(1n+body, half), +ks: F.Le(2n+k, Nat.add(body, body)), +ns: F.Le(2n+n, Nat.add(body, body))) ->
    Square(x_axis, a, b, half, body, g, Nat.add(corner_x(x_axis, a, b, half, body, g), 1n+k), Nat.add(corner_z(x_axis, a, b, half, body, g), 1n+n)):
  +one = A.le([a, half, g, body], [A.Hint{G.L{1n}, G.A{G.L{1n}, G.V{3n}}, G.V{1n}}], G.V{3n}, G.A{G.M{G.V{0n}, G.A{G.V{1n}, G.V{1n}}}, G.A{G.V{1n}, G.V{2n}}}, 0n,
    G.A{G.A{G.L{1n}, G.V{2n}}, G.M{G.M{G.L{2n}, G.V{0n}}, G.V{1n}}}, (fits, Unit{}), {==})
  +two = A.le([b, half, body], [A.Hint{G.L{1n}, G.A{G.L{1n}, G.V{2n}}, G.V{1n}}], G.V{2n}, G.A{G.M{G.V{0n}, G.A{G.V{1n}, G.V{1n}}}, G.V{1n}}, 0n,
    G.A{G.L{1n}, G.M{G.M{G.L{2n}, G.V{0n}}, G.V{1n}}}, (fits, Unit{}), {==})
  square.on(x_axis, a, b, half, body, g, k, n, one, two, ks, ns)

def line_free(n: Nat, +k: Nat, +plan: P.Plan, +x_axis: Bool, +a: Nat, +b: Nat, +half: Nat, +body: Nat, +g: Nat, +low: Nat, +roof: Nat, +fits: F.Le(1n+body, half), +end: F.Le(g, Nat.add(half, half)), +i: Nat, +j: Nat,
    +painted: F.Yes(P.painted(plan, P.Spot{i, j})), +one: Lower(plan, x_axis, False{}, a, b, half, body, g, low), +two: Lower(plan, x_axis, True{}, a, b, half, body, g, low),
    +ks: F.Le(2n+k, Nat.add(body, body)), +ns: F.Le(1n+n, Nat.add(body, body))) -> F.Yes(M.free_line(n, M.shape(plan, M.ramps(plan), P.Spot{i, j}), half, P.height(plan, P.Spot{i, j}), Nat.mul(i, Nat.add(half, half)), Nat.mul(j, Nat.add(half, half)), low, roof, Nat.add(corner_x(x_axis, a, b, half, body, g), 1n+k), corner_z(x_axis, a, b, half, body, g))):
  match n:
    case 0n:
      Unit{}
    case 1n+m:
      +m = m
      +x = Nat.add(corner_x(x_axis, a, b, half, body, g), 1n+k)
      +z = corner_z(x_axis, a, b, half, body, g)
      and_yes(M.free_at(M.shape(plan, M.ramps(plan), P.Spot{i, j}), half, P.height(plan, P.Spot{i, j}), Nat.mul(i, Nat.add(half, half)), Nat.mul(j, Nat.add(half, half)), low, roof, x, Nat.add(z, 1n+m)), M.free_line(m, M.shape(plan, M.ramps(plan), P.Spot{i, j}), half, P.height(plan, P.Spot{i, j}), Nat.mul(i, Nat.add(half, half)), Nat.mul(j, Nat.add(half, half)), low, roof, x, z),
        place_free(plan, x_axis, a, b, half, body, g, low, roof, fits, end, i, j, x, Nat.add(z, 1n+m), painted, one, two, square(x_axis, a, b, half, body, g, k, m, fits, ks, ns)),
        line_free(m, k, plan, x_axis, a, b, half, body, g, low, roof, fits, end, i, j, painted, one, two, ks,
          A.le([body, m], [A.Hint{G.L{1n}, G.A{G.L{2n}, G.V{1n}}, G.A{G.V{0n}, G.V{0n}}}], G.A{G.L{1n}, G.V{1n}}, G.A{G.V{0n}, G.V{0n}}, 0n, G.L{1n}, (ns, Unit{}),
          {==})))

def square_free(n: Nat, +m: Nat, +plan: P.Plan, +x_axis: Bool, +a: Nat, +b: Nat, +half: Nat, +body: Nat, +g: Nat, +low: Nat, +roof: Nat, +fits: F.Le(1n+body, half), +end: F.Le(g, Nat.add(half, half)), +i: Nat, +j: Nat,
    +painted: F.Yes(P.painted(plan, P.Spot{i, j})), +one: Lower(plan, x_axis, False{}, a, b, half, body, g, low), +two: Lower(plan, x_axis, True{}, a, b, half, body, g, low),
    +ns: F.Le(1n+n, Nat.add(body, body)), +ms: F.Le(1n+m, Nat.add(body, body))) -> F.Yes(M.free_square(n, m, M.shape(plan, M.ramps(plan), P.Spot{i, j}), half, P.height(plan, P.Spot{i, j}), Nat.mul(i, Nat.add(half, half)), Nat.mul(j, Nat.add(half, half)), low, roof, corner_x(x_axis, a, b, half, body, g), corner_z(x_axis, a, b, half, body, g))):
  match n:
    case 0n:
      Unit{}
    case 1n+k:
      +k = k
      +x = corner_x(x_axis, a, b, half, body, g)
      +z = corner_z(x_axis, a, b, half, body, g)
      and_yes(M.free_line(m, M.shape(plan, M.ramps(plan), P.Spot{i, j}), half, P.height(plan, P.Spot{i, j}), Nat.mul(i, Nat.add(half, half)), Nat.mul(j, Nat.add(half, half)), low, roof, Nat.add(x, 1n+k), z), M.free_square(k, m, M.shape(plan, M.ramps(plan), P.Spot{i, j}), half, P.height(plan, P.Spot{i, j}), Nat.mul(i, Nat.add(half, half)), Nat.mul(j, Nat.add(half, half)), low, roof, x, z),
        line_free(m, k, plan, x_axis, a, b, half, body, g, low, roof, fits, end, i, j, painted, one, two, ns, ms),
        square_free(k, m, plan, x_axis, a, b, half, body, g, low, roof, fits, end, i, j, painted, one, two,
          A.le([body, k], [A.Hint{G.L{1n}, G.A{G.L{2n}, G.V{1n}}, G.A{G.V{0n}, G.V{0n}}}], G.A{G.L{1n}, G.V{1n}}, G.A{G.V{0n}, G.V{0n}}, 0n, G.L{1n}, (ns, Unit{}), {==}),
          ms))

def last(wide: Nat) -> F.One(F.Same(Nat.sub(wide, 1n), 0n), F.Le(1n+Nat.sub(wide, 1n), wide)):
  match wide:
    case 0n:
      Inl{Unit{}}
    case 1n+p:
      +p = p
      Inr{F.yes(Nat.is_le(Nat.sub(p, 0n), p), O.sub_le(p, 0n))}

def none_free(n: Nat, +m: Nat, +shape: Maybe<&2, M.Shape>, +half: Nat, +h: Nat, +west: Nat, +north: Nat, +low: Nat, +roof: Nat, +x: Nat, +z: Nat, none: F.Same(n, 0n)) ->
    F.Yes(M.free_square(n, m, shape, half, h, west, north, low, roof, x, z)):
  match n:
    case 0n:
      Unit{}
    case 1n+k:
      +k = k
      Empty.absurd(F.Yes(M.free_square(1n+k, m, shape, half, h, west, north, low, roof, x, z)), none)

def tile_free.on(+plan: P.Plan, +x_axis: Bool, +a: Nat, +b: Nat, +half: Nat, +body: Nat, +g: Nat, +low: Nat, +roof: Nat, +fits: F.Le(1n+body, half), +end: F.Le(g, Nat.add(half, half)), +i: Nat, +j: Nat,
    +painted: F.Yes(P.painted(plan, P.Spot{i, j})), +one: Lower(plan, x_axis, False{}, a, b, half, body, g, low), +two: Lower(plan, x_axis, True{}, a, b, half, body, g, low),
    c: F.One(F.Same(Nat.sub(Nat.add(body, body), 1n), 0n), F.Le(1n+Nat.sub(Nat.add(body, body), 1n), Nat.add(body, body)))) ->
    F.Yes(M.free_square(Nat.sub(Nat.add(body, body), 1n), Nat.sub(Nat.add(body, body), 1n), M.shape(plan, M.ramps(plan), P.Spot{i, j}), half, P.height(plan, P.Spot{i, j}), Nat.mul(i, Nat.add(half, half)), Nat.mul(j, Nat.add(half, half)), low, roof, corner_x(x_axis, a, b, half, body, g), corner_z(x_axis, a, b, half, body, g))):
  match c:
    case Inl{none}:
      +n = Nat.sub(Nat.add(body, body), 1n)
      none_free(n, n, M.shape(plan, M.ramps(plan), P.Spot{i, j}), half, P.height(plan, P.Spot{i, j}), Nat.mul(i, Nat.add(half, half)), Nat.mul(j, Nat.add(half, half)), low, roof, corner_x(x_axis, a, b, half, body, g), corner_z(x_axis, a, b, half, body, g), none)
    case Inr{+ns}:
      +n = Nat.sub(Nat.add(body, body), 1n)
      square_free(n, n, plan, x_axis, a, b, half, body, g, low, roof, fits, end, i, j, painted, one, two, ns, ns)

def tile_free(+plan: P.Plan, +x_axis: Bool, +a: Nat, +b: Nat, +half: Nat, +body: Nat, +g: Nat, +low: Nat, +roof: Nat, +fits: F.Le(1n+body, half), +end: F.Le(g, Nat.add(half, half)), +i: Nat, +j: Nat,
    +painted: F.Yes(P.painted(plan, P.Spot{i, j})), +one: Lower(plan, x_axis, False{}, a, b, half, body, g, low), +two: Lower(plan, x_axis, True{}, a, b, half, body, g, low)) ->
    F.Yes(M.free_square(Nat.sub(Nat.add(body, body), 1n), Nat.sub(Nat.add(body, body), 1n), M.shape(plan, M.ramps(plan), P.Spot{i, j}), half, P.height(plan, P.Spot{i, j}), Nat.mul(i, Nat.add(half, half)), Nat.mul(j, Nat.add(half, half)), low, roof, corner_x(x_axis, a, b, half, body, g), corner_z(x_axis, a, b, half, body, g))):
  tile_free.on(plan, x_axis, a, b, half, body, g, low, roof, fits, end, i, j, painted, one, two, last(Nat.add(body, body)))

# ---------------- Every tile of the map ----------------

# Every tile on this list is painted on the map.
def All(+plan: P.Plan, tiles: List<&2, P.Tile>) -> Data:
  match tiles:
    case Nil{}:
      Unit
    case Con{P.Tile{P.Spot{+i, +j}, _, _}, rest}:
      F.Both(F.Yes(P.painted(plan, P.Spot{i, j})), All(plan, rest))

def has(tiles: List<&2, P.Tile>, +s: P.Spot) -> Bool:
  P.painted.of(P.find(tiles, s))

def Has(+all: List<&2, P.Tile>, tiles: List<&2, P.Tile>) -> Data:
  match tiles:
    case Nil{}:
      Unit
    case Con{P.Tile{+s, _, _}, rest}:
      F.Both(F.Yes(has(all, s)), Has(all, rest))

def pick_has(b: Bool, -t: P.Tile, -found: Maybe<&2, P.Tile>, yes: F.Yes(P.painted.of(found))) -> F.Yes(P.painted.of(Bool.pick(Maybe<&2, P.Tile>, b, Some{t}, found))):
  match b:
    case True{}:
      Unit{}
    case False{}:
      yes

def has_more(tiles: List<&2, P.Tile>, +t: P.Tile, +all: List<&2, P.Tile>, has: Has(all, tiles)) -> Has(t <> all, tiles):
  match tiles t:
    case Nil{} _:
      Unit{}
    case Con{P.Tile{+s, _, _}, rest} P.Tile{+at, +h, +smooth}:
      (one, more) = has
      (pick_has(P.same_spot(at, s), P.Tile{at, h, smooth}, P.find(all, s), one), has_more(rest, P.Tile{at, h, smooth}, all, more))

def pick_here(b: Bool, -t: P.Tile, -found: Maybe<&2, P.Tile>, yes: F.Yes(b)) -> F.Yes(P.painted.of(Bool.pick(Maybe<&2, P.Tile>, b, Some{t}, found))):
  match b:
    case True{}:
      Unit{}
    case False{}:
      Empty.absurd(F.Yes(P.painted.of(found)), yes)

def has_all(tiles: List<&2, P.Tile>) -> Has(tiles, tiles):
  match tiles:
    case Nil{}:
      Unit{}
    case Con{P.Tile{+at, +h, +smooth}, +rest}:
      (pick_here(P.same_spot(at, at), P.Tile{at, h, smooth}, P.find(rest, at), F.yes(P.same_spot(at, at), B.spot_same(at))),
        has_more(rest, P.Tile{at, h, smooth}, rest, has_all(rest)))

def all_of(tiles: List<&2, P.Tile>, +all: List<&2, P.Tile>, +walls: List<&2, P.Line>, +finishes: List<&2, P.Finish>, +reach: Nat, +steep: Nat, has: Has(all, tiles)) -> All(P.Plan{all, walls, finishes, reach, steep}, tiles):
  match tiles:
    case Nil{}:
      Unit{}
    case Con{P.Tile{P.Spot{+i, +j}, _, _}, rest}:
      (one, more) = has
      (one, all_of(rest, all, walls, finishes, reach, steep, more))

def all_painted(plan: P.Plan) -> All(plan, M.tiles_of(plan)):
  match plan:
    case P.Plan{+tiles, +walls, +finishes, +reach, +steep}:
      all_of(tiles, tiles, walls, finishes, reach, steep, has_all(tiles))

def looked(far: Bool, +plan: P.Plan, +s: P.Spot, +half: Nat, +wide: Nat, +west: Nat, +north: Nat, +low: Nat, +roof: Nat, +x: Nat, +z: Nat,
    here: F.Yes(M.free_square(Nat.sub(wide, 1n), Nat.sub(wide, 1n), M.shape(plan, M.ramps(plan), s), half, P.height(plan, s), west, north, low, roof, x, z))) ->
    F.Yes(M.free_tile(far, plan, M.ramps(plan), s, half, wide, west, north, low, roof, x, z)):
  match far:
    case True{}:
      Unit{}
    case False{}:
      here

def map_free(tiles: List<&2, P.Tile>, +plan: P.Plan, +x_axis: Bool, +a: Nat, +b: Nat, +half: Nat, +body: Nat, +g: Nat, +low: Nat, +roof: Nat, +fits: F.Le(1n+body, half), +end: F.Le(g, Nat.add(half, half)),
    +one: Lower(plan, x_axis, False{}, a, b, half, body, g, low), +two: Lower(plan, x_axis, True{}, a, b, half, body, g, low), all: All(plan, tiles)) -> F.Yes(M.free(tiles, plan, M.ramps(plan), half, body, low, roof, corner_x(x_axis, a, b, half, body, g), corner_z(x_axis, a, b, half, body, g))):
  match tiles:
    case Nil{}:
      Unit{}
    case Con{P.Tile{P.Spot{+i, +j}, _, _}, +rest}:
      (+painted, more) = all
      +w = Nat.add(half, half)
      +wide = Nat.add(body, body)
      +x = corner_x(x_axis, a, b, half, body, g)
      +z = corner_z(x_axis, a, b, half, body, g)
      +far = M.far(Nat.mul(i, w), Nat.mul(j, w), w, x, z, wide)
      +west = Nat.mul(i, w)
      +north = Nat.mul(j, w)
      and_yes(M.free_tile(far, plan, M.ramps(plan), P.Spot{i, j}, half, wide, west, north, low, roof, x, z), M.free(rest, plan, M.ramps(plan), half, body, low, roof, x, z),
        looked(far, plan, P.Spot{i, j}, half, wide, west, north, low, roof, x, z, tile_free(plan, x_axis, a, b, half, body, g, low, roof, fits, end, i, j, painted, one, two)),
        map_free(rest, plan, x_axis, a, b, half, body, g, low, roof, fits, end, one, two, more))

# ---------------- Every place on the way ----------------

def fits.on(x_axis: Bool, lift: Maybe<&2, P.Lift>, +plan: P.Plan, +a: Nat, +b: Nat, +half: Nat, +body: Nat, +g: Nat, +tall: Nat, +fits: F.Le(1n+body, half), +end: F.Le(g, Nat.add(half, half)),
    covers: D.Covers(plan, x_axis, a, b, half, body, g, lift)) -> F.Yes(M.fits(plan, M.ramps(plan), half, body, tall, M.body_at(V.tile_spot(x_axis, False{}, a, b), x_axis, half, g), lift)):
  match x_axis lift:
    case True{} None{}:
      covers
    case False{} None{}:
      covers
    case True{} Some{P.Lift{+low, +high}}:
      (+one, +two) = covers
      map_free(M.tiles_of(plan), plan, True{}, a, b, half, body, g, low, Nat.add(high, M.level(half, tall)), fits, end, one, two, all_painted(plan))
    case False{} Some{P.Lift{+low, +high}}:
      (+one, +two) = covers
      map_free(M.tiles_of(plan), plan, False{}, a, b, half, body, g, low, Nat.add(high, M.level(half, tall)), fits, end, one, two, all_painted(plan))

def fits_at(+plan: P.Plan, +x_axis: Bool, +a: Nat, +b: Nat, +half: Nat, +body: Nat, +g: Nat, +tall: Nat, +fits: F.Le(1n+body, half), +end: F.Le(g, Nat.add(half, half))) ->
    F.Yes(M.fits_at(plan, M.ramps(plan), V.tile_spot(x_axis, False{}, a, b), x_axis, V.floors(plan, x_axis, False{}, a, b, half, body), V.floors(plan, x_axis, True{}, a, b, half, body), half, body, tall, g)):
  fits.on(x_axis, M.heights_at(V.floors(plan, x_axis, False{}, a, b, half, body), V.floors(plan, x_axis, True{}, a, b, half, body), half, body, g),
    plan, a, b, half, body, g, tall, fits, end, D.covers(plan, x_axis, a, b, half, body, g, fits, end))

def sweep(n: Nat, +plan: P.Plan, +x_axis: Bool, +a: Nat, +b: Nat, +half: Nat, +body: Nat, +tall: Nat, +fits: F.Le(1n+body, half), +end: F.Le(n, Nat.add(half, half))) ->
    F.Yes(M.sweep(n, plan, M.ramps(plan), V.tile_spot(x_axis, False{}, a, b), x_axis, V.floors(plan, x_axis, False{}, a, b, half, body), V.floors(plan, x_axis, True{}, a, b, half, body), half, body, tall)):
  match n:
    case 0n:
      fits_at(plan, x_axis, a, b, half, body, 0n, tall, fits, end)
    case 1n+k:
      +k = k
      +one = V.floors(plan, x_axis, False{}, a, b, half, body)
      +two = V.floors(plan, x_axis, True{}, a, b, half, body)
      +start = V.tile_spot(x_axis, False{}, a, b)
      and_yes(M.fits_at(plan, M.ramps(plan), start, x_axis, one, two, half, body, tall, 1n+k), M.sweep(k, plan, M.ramps(plan), start, x_axis, one, two, half, body, tall),
        fits_at(plan, x_axis, a, b, half, body, 1n+k, tall, fits, end), sweep(k, plan, x_axis, a, b, half, body, tall, fits,
          A.le([half, k], [A.Hint{G.L{1n}, G.A{G.L{1n}, G.V{1n}}, G.A{G.V{0n}, G.V{0n}}}], G.V{1n}, G.A{G.V{0n}, G.V{0n}}, 0n, G.L{1n}, (end, Unit{}), {==})))
