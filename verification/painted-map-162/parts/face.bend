import Base
import ../../highest-support-162/subject.bend as S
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
import ./fan.bend as W
import ./lift.bend as C
import ./paint.bend as I
import ./corner.bend as K

# The model's pieces for a painted tile have the shape of that tile's painted floor.

# ---------------- The painted floor, seen along x or along z ----------------

def twice(+plan: P.Plan, +s: P.Spot, +x: P.Side, +z: P.Side) -> Nat:
  Nat.add(L.lowest(plan, s, x, z), L.highest(plan, s, x, z))

def painted_shape(+plan: P.Plan, +s: P.Spot) -> M.Shape:
  M.Shape{L.toward(plan, s, P.West{}), L.toward(plan, s, P.East{}), L.toward(plan, s, P.North{}), L.toward(plan, s, P.South{}),
    twice(plan, s, P.West{}, P.North{}), twice(plan, s, P.East{}, P.North{}), twice(plan, s, P.West{}, P.South{}), twice(plan, s, P.East{}, P.South{})}

def seen(+plan: P.Plan, +s: P.Spot, x_axis: Bool) -> M.View:
  M.view(painted_shape(plan, s), x_axis)

def face(+plan: P.Plan, +s: P.Spot, x_axis: Bool) -> T.Face:
  T.Face{P.height(plan, s), seen(plan, s, x_axis)}

# The floor in the statements, once it's known on which side of the center lines the place is.
def floor_of(+plan: P.Plan, +s: P.Spot, +half: Nat, +bp: Bool, +bq: Bool, +a: Nat, +b: Nat) -> Nat:
  +x = Bool.pick(P.Side, bp, P.West{}, P.East{})
  +z = Bool.pick(P.Side, bq, P.North{}, P.South{})
  +h = P.height(plan, s)
  Bool.pick(Nat, Nat.is_le(b, a),
    L.triangle(half, h, L.toward(plan, s, x), L.lowest(plan, s, x, z), L.highest(plan, s, x, z), a, b),
    L.triangle(half, h, L.toward(plan, s, z), L.lowest(plan, s, x, z), L.highest(plan, s, x, z), b, a))

def along_x(+plan: P.Plan, +s: P.Spot, +half: Nat, bp: Bool, bq: Bool, +a: Nat, +b: Nat) -> {T.part(seen(plan, s, True{}), bp, bq, half, P.height(plan, s), a, b) == floor_of(plan, s, half, bp, bq, a, b) : Nat}:
  match bp bq:
    case True{} True{}:
      {==}
    case True{} False{}:
      {==}
    case False{} True{}:
      {==}
    case False{} False{}:
      {==}

def tie(+half: Nat, +h: Nat, +e: Nat, +s: Nat, +c: Nat, +a: Nat, +b: Nat, +same: F.Same(a, b)) -> F.Same(Q.triangle(half, h, e, c, a, b), Q.triangle(half, h, s, c, b, a)):
  %A.equal(a, b, same) : F.Same(Q.triangle(half, h, e, c, a, _), Q.triangle(half, h, s, c, _, a))
  +t = Nat.sub(Nat.add(half, half), Nat.add(a, a))
  +g = Nat.sub(a, a)
  A.same([h, t, s, g, c, a, e], [A.Even{G.V{6n}, G.V{2n}, G.V{3n}, G.L{0n}}], G.A{G.A{G.M{G.V{0n}, G.V{1n}}, G.M{G.V{6n}, G.V{3n}}}, G.M{G.V{4n}, G.V{5n}}},
    G.A{G.A{G.M{G.V{0n}, G.V{1n}}, G.M{G.V{2n}, G.V{3n}}}, G.M{G.V{4n}, G.V{5n}}}, 0n, (X.none_left(a, a, A.refl(a)), Unit{}), {==})

# On the line to a corner, both triangles give the same height.
def flip(+half: Nat, +h: Nat, +e: Nat, +s: Nat, +c: Nat, +a: Nat, +b: Nat) -> F.Same(Q.quarter(half, h, e, s, c, a, b), Q.quarter(half, h, s, e, c, b, a)):
  +one = Q.quarter(half, h, e, s, c, a, b)
  +other = Q.quarter(half, h, s, e, c, b, a)
  +x = Q.triangle(half, h, e, c, a, b)
  +y = Q.triangle(half, h, s, c, b, a)
  F.cases(F.Same(one, other), b, a,
    +ba => (F.cases(F.Same(one, other), a, b,
      +ab => A.same([other, one, x, y], [A.Even{G.L{1n}, G.L{0n}, G.V{1n}, G.V{2n}}, A.Even{G.L{0n}, G.L{1n}, G.V{0n}, G.V{3n}},
        A.Even{G.L{1n}, G.L{0n}, G.V{2n}, G.V{3n}}], G.V{1n}, G.V{0n}, 0n, (Q.pick_yes(Nat.is_le(b, a), x, y, ba),
        (Q.pick_yes(Nat.is_le(a, b), y, x, ab), (tie(half, h, e, s, c, a, b, A.both(a, b, ab, ba)), Unit{}))), {==}),
      +no => A.same([other, one, x], [A.Even{G.L{1n}, G.L{0n}, G.V{1n}, G.V{2n}}, A.Even{G.L{0n}, G.L{1n}, G.V{0n}, G.V{2n}}], G.V{1n}, G.V{0n}, 0n,
        (Q.pick_yes(Nat.is_le(b, a), x, y, ba), (Q.pick_no(Nat.is_le(a, b), y, x, no), Unit{})), {==}))),
    +no => A.same([other, one, y], [A.Even{G.L{1n}, G.L{0n}, G.V{1n}, G.V{2n}}, A.Even{G.L{0n}, G.L{1n}, G.V{0n}, G.V{2n}}], G.V{1n}, G.V{0n}, 0n,
      (Q.pick_no(Nat.is_le(b, a), x, y, no), (Q.pick_yes(Nat.is_le(a, b), y, x, W.later(b, a, no)), Unit{})), {==}))

def along_z.same(+plan: P.Plan, +s: P.Spot, +half: Nat, bp: Bool, bq: Bool, +a: Nat, +b: Nat) ->
    {Q.quarter(half, P.height(plan, s), T.side(seen(plan, s, False{}), bp), T.end(seen(plan, s, False{}), bq), T.corner(seen(plan, s, False{}), bq, bp), a, b) == floor_of(plan, s, half, bp, bq, a, b) : Nat}:
  match bp bq:
    case True{} True{}:
      {==}
    case True{} False{}:
      {==}
    case False{} True{}:
      {==}
    case False{} False{}:
      {==}

def along_z(+plan: P.Plan, +s: P.Spot, +half: Nat, +bp: Bool, +bq: Bool, +a: Nat, +b: Nat) -> {T.part(seen(plan, s, False{}), bq, bp, half, P.height(plan, s), b, a) == floor_of(plan, s, half, bp, bq, a, b) : Nat}:
  +view = seen(plan, s, False{})
  +h = P.height(plan, s)
  +one = Q.quarter(half, h, T.end(view, bq), T.side(view, bp), T.corner(view, bq, bp), b, a)
  +other = Q.quarter(half, h, T.side(view, bp), T.end(view, bq), T.corner(view, bq, bp), a, b)
  Equal.trans(Nat, one, other, floor_of(plan, s, half, bp, bq, a, b), A.equal(one, other, flip(half, h, T.end(view, bq), T.side(view, bp), T.corner(view, bq, bp), b, a)),
    along_z.same(plan, s, half, bp, bq, a, b))

# The place `u` along and `v` across is `p` from the west edge and `q` from the north edge.
def floor(+plan: P.Plan, +s: P.Spot, x_axis: Bool, +half: Nat, +u: Nat, +v: Nat) ->
    {T.at(face(plan, s, x_axis), half, u, v) == L.floor(plan, s, half, Bool.pick(Nat, x_axis, u, v), Bool.pick(Nat, x_axis, v, u)) : Nat}:
  match x_axis:
    case True{}:
      along_x(plan, s, half, Nat.is_le(u, half), Nat.is_le(v, half), L.off_center(half, u), L.off_center(half, v))
    case False{}:
      along_z(plan, s, half, Nat.is_le(v, half), Nat.is_le(u, half), L.off_center(half, v), L.off_center(half, u))

# ---------------- The model's shape of a tile ----------------

def any_ramp(+plan: P.Plan, +s: P.Spot) -> Bool:
  L.ramp(plan, s, P.West{}) || L.ramp(plan, s, P.East{}) || L.ramp(plan, s, P.North{}) || L.ramp(plan, s, P.South{})

def heads(+plan: P.Plan, +s: P.Spot, +side: P.Side) -> {M.heads(plan, M.ramps(plan), s, side) == L.toward(plan, s, side) : Nat}:
  %I.ramp(plan, s, side) : {M.heads(plan, M.ramps(plan), s, side) == Bool.pick(Nat, _, P.height(plan, P.next(s, side)), P.height(plan, s)) : Nat}
  {==}

def some_shape(yes: Bool, w: Nat, e: Nat, n: Nat, s: Nat, nw: Nat, ne: Nat, sw: Nat, se: Nat) -> Maybe<&2, M.Shape>:
  Bool.pick(Maybe<&2, M.Shape>, yes, Some{M.Shape{w, e, n, s, nw, ne, sw, se}}, None{})

def modeled(+plan: P.Plan, +s: P.Spot) -> {M.shape(plan, M.ramps(plan), s) == Bool.pick(Maybe<&2, M.Shape>, any_ramp(plan, s), Some{painted_shape(plan, s)}, None{}) : Maybe<&2, M.Shape>}:
  +rs = M.ramps(plan)
  +any = M.rises(rs, s, P.West{}) || M.rises(rs, s, P.East{}) || M.rises(rs, s, P.North{}) || M.rises(rs, s, P.South{})
  +w = L.toward(plan, s, P.West{})
  +e = L.toward(plan, s, P.East{})
  +n = L.toward(plan, s, P.North{})
  +t = L.toward(plan, s, P.South{})
  +nw = twice(plan, s, P.West{}, P.North{})
  +ne = twice(plan, s, P.East{}, P.North{})
  +sw = twice(plan, s, P.West{}, P.South{})
  +se = twice(plan, s, P.East{}, P.South{})
  %I.ramp(plan, s, P.West{}) : {M.shape(plan, rs, s) == some_shape(_ || L.ramp(plan, s, P.East{}) || L.ramp(plan, s, P.North{}) || L.ramp(plan, s, P.South{}), w, e, n, t, nw, ne, sw, se) : Maybe<&2, M.Shape>}
  %I.ramp(plan, s, P.East{}) : {M.shape(plan, rs, s) == some_shape(M.rises(rs, s, P.West{}) || _ || L.ramp(plan, s, P.North{}) || L.ramp(plan, s, P.South{}), w, e, n, t, nw, ne, sw, se) : Maybe<&2, M.Shape>}
  %I.ramp(plan, s, P.North{}) : {M.shape(plan, rs, s) == some_shape(M.rises(rs, s, P.West{}) || M.rises(rs, s, P.East{}) || _ || L.ramp(plan, s, P.South{}), w, e, n, t, nw, ne, sw, se) : Maybe<&2, M.Shape>}
  %I.ramp(plan, s, P.South{}) : {M.shape(plan, rs, s) == some_shape(M.rises(rs, s, P.West{}) || M.rises(rs, s, P.East{}) || M.rises(rs, s, P.North{}) || _, w, e, n, t, nw, ne, sw, se) : Maybe<&2, M.Shape>}
  %heads(plan, s, P.West{}) : {M.shape(plan, rs, s) == some_shape(any, _, e, n, t, nw, ne, sw, se) : Maybe<&2, M.Shape>}
  %heads(plan, s, P.East{}) : {M.shape(plan, rs, s) == some_shape(any, M.heads(plan, rs, s, P.West{}), _, n, t, nw, ne, sw, se) : Maybe<&2, M.Shape>}
  %heads(plan, s, P.North{}) : {M.shape(plan, rs, s) == some_shape(any, M.heads(plan, rs, s, P.West{}), M.heads(plan, rs, s, P.East{}), _, t, nw, ne, sw, se) : Maybe<&2, M.Shape>}
  %heads(plan, s, P.South{}) : {M.shape(plan, rs, s) == some_shape(any, M.heads(plan, rs, s, P.West{}), M.heads(plan, rs, s, P.East{}), M.heads(plan, rs, s, P.North{}), _, nw, ne, sw, se) : Maybe<&2, M.Shape>}
  +a = M.heads(plan, rs, s, P.West{})
  +b = M.heads(plan, rs, s, P.East{})
  +c = M.heads(plan, rs, s, P.North{})
  +d = M.heads(plan, rs, s, P.South{})
  %K.corner(plan, s, True{}, True{}) : {M.shape(plan, rs, s) == some_shape(any, a, b, c, d, _, ne, sw, se) : Maybe<&2, M.Shape>}
  %K.corner(plan, s, False{}, True{}) : {M.shape(plan, rs, s) == some_shape(any, a, b, c, d, M.corner(plan, rs, s, P.West{}, P.North{}), _, sw, se) : Maybe<&2, M.Shape>}
  %K.corner(plan, s, True{}, False{}) : {M.shape(plan, rs, s) == some_shape(any, a, b, c, d, M.corner(plan, rs, s, P.West{}, P.North{}), M.corner(plan, rs, s, P.East{}, P.North{}), _, se) : Maybe<&2, M.Shape>}
  %K.corner(plan, s, False{}, False{}) : {M.shape(plan, rs, s) == some_shape(any, a, b, c, d, M.corner(plan, rs, s, P.West{}, P.North{}), M.corner(plan, rs, s, P.East{}, P.North{}), M.corner(plan, rs, s, P.West{}, P.South{}), _) : Maybe<&2, M.Shape>}
  {==}

# ---------------- A tile without a ramp ----------------

def level_toward(+plan: P.Plan, +s: P.Spot, +side: P.Side, +no: F.No(L.ramp(plan, s, side))) -> {L.toward(plan, s, side) == P.height(plan, s) : Nat}:
  %Equal.sym(Bool, L.ramp(plan, s, side), False{}, F.false(L.ramp(plan, s, side), no)) : {Bool.pick(Nat, _, P.height(plan, P.next(s, side)), P.height(plan, s)) == P.height(plan, s) : Nat}
  {==}

def beside_no(+plan: P.Plan, +s: P.Spot, +a: P.Side, +b: P.Side, +na: F.No(L.ramp(plan, s, a)), +nb: F.No(L.ramp(plan, s, b))) -> {L.leads_beside(plan, s, a, b) == False{} : Bool}:
  +t = P.next(s, b)
  +far = P.next(t, a)
  %Equal.sym(Bool, L.ramp(plan, s, a), False{}, F.false(L.ramp(plan, s, a), na)) : {_ || (L.ramp(plan, s, b) && L.ramp(plan, t, a) && L.ramp(plan, far, P.opposite(b))) == False{} : Bool}
  %Equal.sym(Bool, L.ramp(plan, s, b), False{}, F.false(L.ramp(plan, s, b), nb)) : {_ && L.ramp(plan, t, a) && L.ramp(plan, far, P.opposite(b)) == False{} : Bool}
  {==}

def across_no(+plan: P.Plan, +s: P.Spot, +a: P.Side, +b: P.Side, +na: F.No(L.ramp(plan, s, a)), +nb: F.No(L.ramp(plan, s, b))) -> {L.leads_across(plan, s, a, b) == False{} : Bool}:
  %Equal.sym(Bool, L.ramp(plan, s, a), False{}, F.false(L.ramp(plan, s, a), na)) : {(_ && L.ramp(plan, P.next(s, a), b)) || (L.ramp(plan, s, b) && L.ramp(plan, P.next(s, b), a)) == False{} : Bool}
  %Equal.sym(Bool, L.ramp(plan, s, b), False{}, F.false(L.ramp(plan, s, b), nb)) : {_ && L.ramp(plan, P.next(s, b), a) == False{} : Bool}
  {==}

def level_sum(+h: Nat) -> F.Same(Nat.add(K.least(h, h, h, h), K.most(h, h, h, h)), Nat.add(h, h)):
  +low = K.least(h, h, h, h)
  +high = K.most(h, h, h, h)
  +r = A.refl(h)
  A.same([h, low, high], [A.Even{G.L{1n}, G.L{0n}, G.V{1n}, G.V{0n}}, A.Even{G.L{1n}, G.L{0n}, G.V{2n}, G.V{0n}}], G.A{G.V{1n}, G.V{2n}}, G.A{G.V{0n}, G.V{0n}}, 0n,
    (A.both(low, h, K.least1(h, h, h, h), K.least_all(h, h, h, h, h, r, r, r, r)), (A.both(high, h, K.most_all(h, h, h, h, h, r, r, r, r), K.most1(h, h, h, h)), Unit{})),
    {==})

def level_twice(+plan: P.Plan, +s: P.Spot, +a: P.Side, +b: P.Side, +na: F.No(L.ramp(plan, s, a)), +nb: F.No(L.ramp(plan, s, b))) -> {twice(plan, s, a, b) == Nat.add(P.height(plan, s), P.height(plan, s)) : Nat}:
  +h = P.height(plan, s)
  +p = P.height(plan, P.next(s, a))
  +q = P.height(plan, P.next(s, b))
  +f = P.height(plan, P.next(P.next(s, a), b))
  +one = L.leads_beside(plan, s, a, b)
  +two = L.leads_beside(plan, s, b, a)
  +three = L.leads_across(plan, s, a, b)
  %Equal.sym(Bool, one, False{}, beside_no(plan, s, a, b, na, nb)) : {Nat.add(K.low(h, p, q, f, _, two, three), K.high(h, p, q, f, _, two, three)) == Nat.add(h, h) : Nat}
  %Equal.sym(Bool, two, False{}, beside_no(plan, s, b, a, nb, na)) : {Nat.add(K.low(h, p, q, f, False{}, _, three), K.high(h, p, q, f, False{}, _, three)) == Nat.add(h, h) : Nat}
  %Equal.sym(Bool, three, False{}, across_no(plan, s, a, b, na, nb)) : {Nat.add(K.low(h, p, q, f, False{}, False{}, _), K.high(h, p, q, f, False{}, False{}, _)) == Nat.add(h, h) : Nat}
  A.equal(Nat.add(K.least(h, h, h, h), K.most(h, h, h, h)), Nat.add(h, h), level_sum(h))

def level_shape(+h: Nat) -> M.Shape:
  +two = Nat.add(h, h)
  M.Shape{h, h, h, h, two, two, two, two}

def level_is(+plan: P.Plan, +s: P.Spot, +w: F.No(L.ramp(plan, s, P.West{})), +e: F.No(L.ramp(plan, s, P.East{})), +n: F.No(L.ramp(plan, s, P.North{})), +t: F.No(L.ramp(plan, s, P.South{}))) ->
    {painted_shape(plan, s) == level_shape(P.height(plan, s)) : M.Shape}:
  +h = P.height(plan, s)
  +two = Nat.add(h, h)
  +nw = twice(plan, s, P.West{}, P.North{})
  +ne = twice(plan, s, P.East{}, P.North{})
  +sw = twice(plan, s, P.West{}, P.South{})
  +se = twice(plan, s, P.East{}, P.South{})
  %Equal.sym(Nat, L.toward(plan, s, P.West{}), h, level_toward(plan, s, P.West{}, w)) : {M.Shape{_, L.toward(plan, s, P.East{}), L.toward(plan, s, P.North{}), L.toward(plan, s, P.South{}), nw, ne, sw, se} == level_shape(h) : M.Shape}
  %Equal.sym(Nat, L.toward(plan, s, P.East{}), h, level_toward(plan, s, P.East{}, e)) : {M.Shape{h, _, L.toward(plan, s, P.North{}), L.toward(plan, s, P.South{}), nw, ne, sw, se} == level_shape(h) : M.Shape}
  %Equal.sym(Nat, L.toward(plan, s, P.North{}), h, level_toward(plan, s, P.North{}, n)) : {M.Shape{h, h, _, L.toward(plan, s, P.South{}), nw, ne, sw, se} == level_shape(h) : M.Shape}
  %Equal.sym(Nat, L.toward(plan, s, P.South{}), h, level_toward(plan, s, P.South{}, t)) : {M.Shape{h, h, h, _, nw, ne, sw, se} == level_shape(h) : M.Shape}
  %Equal.sym(Nat, nw, two, level_twice(plan, s, P.West{}, P.North{}, w, n)) : {M.Shape{h, h, h, h, _, ne, sw, se} == level_shape(h) : M.Shape}
  %Equal.sym(Nat, ne, two, level_twice(plan, s, P.East{}, P.North{}, e, n)) : {M.Shape{h, h, h, h, two, _, sw, se} == level_shape(h) : M.Shape}
  %Equal.sym(Nat, sw, two, level_twice(plan, s, P.West{}, P.South{}, w, t)) : {M.Shape{h, h, h, h, two, two, _, se} == level_shape(h) : M.Shape}
  %Equal.sym(Nat, se, two, level_twice(plan, s, P.East{}, P.South{}, e, t)) : {M.Shape{h, h, h, h, two, two, two, _} == level_shape(h) : M.Shape}
  {==}

def none_four(a: Bool, b: Bool, c: Bool, d: Bool, no: F.No(a || b || c || d)) -> F.Both(F.No(a), F.Both(F.No(b), F.Both(F.No(c), F.No(d)))):
  match a b c d:
    case False{} False{} False{} False{}:
      (Unit{}, (Unit{}, (Unit{}, Unit{})))
    case True{} b c d:
      Empty.absurd(F.Both(F.No(True{}), F.Both(F.No(b), F.Both(F.No(c), F.No(d)))), no)
    case False{} True{} c d:
      Empty.absurd(F.Both(F.No(False{}), F.Both(F.No(True{}), F.Both(F.No(c), F.No(d)))), no)
    case False{} False{} True{} d:
      Empty.absurd(F.Both(F.No(False{}), F.Both(F.No(False{}), F.Both(F.No(True{}), F.No(d)))), no)
    case False{} False{} False{} True{}:
      Empty.absurd(F.Both(F.No(False{}), F.Both(F.No(False{}), F.Both(F.No(False{}), F.No(True{})))), no)

def level_from(+plan: P.Plan, +s: P.Spot, no: F.Both(F.No(L.ramp(plan, s, P.West{})), F.Both(F.No(L.ramp(plan, s, P.East{})), F.Both(F.No(L.ramp(plan, s, P.North{})), F.No(L.ramp(plan, s, P.South{})))))) ->
    {painted_shape(plan, s) == level_shape(P.height(plan, s)) : M.Shape}:
  (+w, (+e, (+n, +t))) = no
  level_is(plan, s, w, e, n, t)

def level_shapes(+plan: P.Plan, +s: P.Spot, +no: F.No(any_ramp(plan, s))) -> {painted_shape(plan, s) == level_shape(P.height(plan, s)) : M.Shape}:
  level_from(plan, s, none_four(L.ramp(plan, s, P.West{}), L.ramp(plan, s, P.East{}), L.ramp(plan, s, P.North{}), L.ramp(plan, s, P.South{}), no))

# ---------------- The shape ----------------

def level_seen(+h: Nat, x_axis: Bool) -> {C.level_view(h) == M.view(level_shape(h), x_axis) : M.View}:
  match x_axis:
    case True{}:
      {==}
    case False{}:
      {==}

def shape.on(any: Bool, +shape: M.Shape, +x_axis: Bool, +start: Nat, +half: Nat, +body: Nat, +h: Nat, +fits: F.Le(body, half), level: F.No(any) -> {shape == level_shape(h) : M.Shape}) ->
    T.Shape(T.Face{h, M.view(shape, x_axis)}, M.pieces(Bool.pick(Maybe<&2, M.Shape>, any, Some{shape}, None{}), x_axis, start, half, body, h), start, half, body):
  match any:
    case True{}:
      C.shape(M.view(shape, x_axis), start, half, body, h, fits)
    case False{}:
      %Equal.sym(M.Shape, shape, level_shape(h), level(Unit{})) : T.Shape(T.Face{h, M.view(_, x_axis)}, C.flat(start, half, M.level(half, h)), start, half, body)
      %level_seen(h, x_axis) : T.Shape(T.Face{h, _}, C.flat(start, half, M.level(half, h)), start, half, body)
      C.level(start, half, body, h, fits)

def shape(+plan: P.Plan, +s: P.Spot, +x_axis: Bool, +start: Nat, +half: Nat, +body: Nat, fits: L.AtMost(body, half)) ->
    T.Shape(face(plan, s, x_axis), M.tile(plan, M.ramps(plan), s, x_axis, start, half, body), start, half, body):
  %Equal.sym(Maybe<&2, M.Shape>, M.shape(plan, M.ramps(plan), s), Bool.pick(Maybe<&2, M.Shape>, any_ramp(plan, s), Some{painted_shape(plan, s)}, None{}), modeled(plan, s)) :
    T.Shape(face(plan, s, x_axis), M.pieces(_, x_axis, start, half, body, P.height(plan, s)), start, half, body)
  shape.on(any_ramp(plan, s), painted_shape(plan, s), x_axis, start, half, body, P.height(plan, s), F.yes(Nat.is_le(body, half), fits), no => level_shapes(plan, s, no))
