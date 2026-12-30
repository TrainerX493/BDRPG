import Base
import ../../highest-support-162/order.bend as O
import ../../painted-map-162/map.bend as P
import ../../painted-map-162/subject.bend as M
import ../../painted-map-162/parts/facts.bend as F
import ../../painted-map-162/parts/linear.bend as A
import ../../painted-map-162/parts/algebra.bend as G
import ../../painted-map-162/parts/face.bend as X
import ../../painted-map-162/parts/corner.bend as K
import ../../painted-map-162/parts/top.bend as T
import ../../painted-map-162/parts/way.bend as V
import ../../painted-map-162/parts/jump.bend as J
import ../../painted-map-162/parts/group.bend as I
import ../../painted-map-162/parts/rise.bend as R
import ../../painted-map-162/parts/room.bend as N
import ../../painted-map-162/parts/edge.bend as E
import ../../painted-map-162/parts/low.bend as Q
import ./level.bend as H
import ./climb.bend as C

# How high the feet are at one place on the way, from the highest floors of the two tiles there.

# ---------------- Both tiles together ----------------

def zero(+low: Nat) -> F.Le(0n, low):
  F.yes(Nat.is_le(0n, low), O.zero_le(low))

# If no tile that counts is above `low`, the feet aren't.
def early_low(a: Bool, b: Bool, y: Maybe<&2, Nat>, z: Maybe<&2, Nat>, +low: Nat, one: I.If(a, N.Below(y, low)), other: I.If(b, N.Below(z, low))) -> F.Le(H.value(J.early(a, b, y, z)), low):
  match a b y z:
    case True{} True{} Some{+y} Some{+z}:
      K.high_both(low, y, z, one, other)
    case True{} True{} Some{+y} None{}:
      one
    case True{} True{} None{} Some{+z}:
      other
    case True{} True{} None{} None{}:
      zero(low)
    case True{} False{} Some{+y} z:
      one
    case True{} False{} None{} z:
      zero(low)
    case False{} True{} y Some{+z}:
      other
    case False{} True{} y None{}:
      zero(low)
    case False{} False{} y z:
      zero(low)

# There is such a height, and it's `low` or more.
def Above(y: Maybe<&2, Nat>, +low: Nat) -> Data:
  match y:
    case Some{y}:
      F.Le(low, y)
    case None{}:
      Empty

# The feet are at least as high as each tile that counts.
def early_first(a: Bool, b: Bool, y: Maybe<&2, Nat>, z: Maybe<&2, Nat>, +low: Nat, yes: F.Yes(a), +one: Above(y, low)) -> F.Le(low, H.value(J.early(a, b, y, z))):
  match a b y z:
    case True{} True{} Some{+y} Some{+z}:
      A.trans(low, y, Nat.max(y, z), one, T.left_max(y, z))
    case True{} True{} Some{+y} None{}:
      one
    case True{} False{} Some{+y} z:
      one
    case True{} b None{} z:
      Empty.absurd(F.Le(low, H.value(J.early(True{}, b, None{}, z))), one)
    case False{} b y z:
      Empty.absurd(F.Le(low, H.value(J.early(False{}, b, y, z))), yes)

def early_second(a: Bool, b: Bool, y: Maybe<&2, Nat>, z: Maybe<&2, Nat>, +low: Nat, yes: F.Yes(b), +other: Above(z, low)) -> F.Le(low, H.value(J.early(a, b, y, z))):
  match a b y z:
    case True{} True{} Some{+y} Some{+z}:
      A.trans(low, z, Nat.max(y, z), other, T.right_max(y, z))
    case True{} True{} None{} Some{+z}:
      other
    case False{} True{} y Some{+z}:
      other
    case a True{} y None{}:
      Empty.absurd(F.Le(low, H.value(J.early(a, True{}, y, None{}))), other)
    case a False{} y z:
      Empty.absurd(F.Le(low, H.value(J.early(a, False{}, y, z))), yes)

# ---------------- Just before a place and just after it ----------------

def before_is(+plan: P.Plan, +x_axis: Bool, +a: Nat, +b: Nat, +half: Nat, +body: Nat, +g: Nat) ->
    {M.before(H.one(plan, x_axis, a, b, half, body), H.two(plan, x_axis, a, b, half, body), half, body, g) ==
      J.early(Nat.is_le(g, Nat.add(half, body)), Nat.is_lt(half, Nat.add(g, body)), N.top(plan, x_axis, False{}, a, b, half, body, g), N.top(plan, x_axis, True{}, a, b, half, body, g)) : Maybe<&2, Nat>}:
  +back = Nat.sub(Nat.add(half, g), body)
  R.scan_both(Nat.is_le(g, Nat.add(half, body)), Nat.is_lt(half, Nat.add(g, body)), H.one(plan, x_axis, a, b, half, body), H.two(plan, x_axis, a, b, half, body), back, Nat.add(back, Nat.add(body, body)))

def after_is(+plan: P.Plan, +x_axis: Bool, +a: Nat, +b: Nat, +half: Nat, +body: Nat, +g: Nat) ->
    {M.after(H.one(plan, x_axis, a, b, half, body), H.two(plan, x_axis, a, b, half, body), half, body, g) ==
      J.early(Nat.is_lt(g, Nat.add(half, body)), Nat.is_le(half, Nat.add(g, body)), N.top(plan, x_axis, False{}, a, b, half, body, g), N.top(plan, x_axis, True{}, a, b, half, body, g)) : Maybe<&2, Nat>}:
  +back = Nat.sub(Nat.add(half, g), body)
  R.scan_both(Nat.is_lt(g, Nat.add(half, body)), Nat.is_le(half, Nat.add(g, body)), H.one(plan, x_axis, a, b, half, body), H.two(plan, x_axis, a, b, half, body), back, Nat.add(back, Nat.add(body, body)))

def before_low(+plan: P.Plan, +x_axis: Bool, +a: Nat, +b: Nat, +half: Nat, +body: Nat, +g: Nat, +low: Nat, one: I.If(Nat.is_le(g, Nat.add(half, body)), N.Below(N.top(plan, x_axis, False{}, a, b, half, body, g), low)),
    other: I.If(Nat.is_lt(half, Nat.add(g, body)), N.Below(N.top(plan, x_axis, True{}, a, b, half, body, g), low))) -> F.Le(H.before(plan, x_axis, a, b, half, body, g), low):
  +y = N.top(plan, x_axis, False{}, a, b, half, body, g)
  +z = N.top(plan, x_axis, True{}, a, b, half, body, g)
  %Equal.sym(Maybe<&2, Nat>, M.before(H.one(plan, x_axis, a, b, half, body), H.two(plan, x_axis, a, b, half, body), half, body, g), J.early(Nat.is_le(g, Nat.add(half, body)), Nat.is_lt(half, Nat.add(g, body)), y, z), before_is(plan, x_axis, a, b, half, body, g)) :
    F.Le(H.value(_), low)
  early_low(Nat.is_le(g, Nat.add(half, body)), Nat.is_lt(half, Nat.add(g, body)), y, z, low, one, other)

def after_low(+plan: P.Plan, +x_axis: Bool, +a: Nat, +b: Nat, +half: Nat, +body: Nat, +g: Nat, +low: Nat, one: I.If(Nat.is_lt(g, Nat.add(half, body)), N.Below(N.top(plan, x_axis, False{}, a, b, half, body, g), low)),
    other: I.If(Nat.is_le(half, Nat.add(g, body)), N.Below(N.top(plan, x_axis, True{}, a, b, half, body, g), low))) -> F.Le(H.after(plan, x_axis, a, b, half, body, g), low):
  +y = N.top(plan, x_axis, False{}, a, b, half, body, g)
  +z = N.top(plan, x_axis, True{}, a, b, half, body, g)
  %Equal.sym(Maybe<&2, Nat>, M.after(H.one(plan, x_axis, a, b, half, body), H.two(plan, x_axis, a, b, half, body), half, body, g), J.early(Nat.is_lt(g, Nat.add(half, body)), Nat.is_le(half, Nat.add(g, body)), y, z), after_is(plan, x_axis, a, b, half, body, g)) :
    F.Le(H.value(_), low)
  early_low(Nat.is_lt(g, Nat.add(half, body)), Nat.is_le(half, Nat.add(g, body)), y, z, low, one, other)

def before_first(+plan: P.Plan, +x_axis: Bool, +a: Nat, +b: Nat, +half: Nat, +body: Nat, +g: Nat, +low: Nat, yes: F.Yes(Nat.is_le(g, Nat.add(half, body))), +one: Above(N.top(plan, x_axis, False{}, a, b, half, body, g), low)) ->
    F.Le(low, H.before(plan, x_axis, a, b, half, body, g)):
  +y = N.top(plan, x_axis, False{}, a, b, half, body, g)
  +z = N.top(plan, x_axis, True{}, a, b, half, body, g)
  %Equal.sym(Maybe<&2, Nat>, M.before(H.one(plan, x_axis, a, b, half, body), H.two(plan, x_axis, a, b, half, body), half, body, g), J.early(Nat.is_le(g, Nat.add(half, body)), Nat.is_lt(half, Nat.add(g, body)), y, z), before_is(plan, x_axis, a, b, half, body, g)) :
    F.Le(low, H.value(_))
  early_first(Nat.is_le(g, Nat.add(half, body)), Nat.is_lt(half, Nat.add(g, body)), y, z, low, yes, one)

def before_second(+plan: P.Plan, +x_axis: Bool, +a: Nat, +b: Nat, +half: Nat, +body: Nat, +g: Nat, +low: Nat, yes: F.Yes(Nat.is_lt(half, Nat.add(g, body))), +other: Above(N.top(plan, x_axis, True{}, a, b, half, body, g), low)) ->
    F.Le(low, H.before(plan, x_axis, a, b, half, body, g)):
  +y = N.top(plan, x_axis, False{}, a, b, half, body, g)
  +z = N.top(plan, x_axis, True{}, a, b, half, body, g)
  %Equal.sym(Maybe<&2, Nat>, M.before(H.one(plan, x_axis, a, b, half, body), H.two(plan, x_axis, a, b, half, body), half, body, g), J.early(Nat.is_le(g, Nat.add(half, body)), Nat.is_lt(half, Nat.add(g, body)), y, z), before_is(plan, x_axis, a, b, half, body, g)) :
    F.Le(low, H.value(_))
  early_second(Nat.is_le(g, Nat.add(half, body)), Nat.is_lt(half, Nat.add(g, body)), y, z, low, yes, other)

# ---------------- A tile without a ramp ----------------

def wide(+plan: P.Plan, +x_axis: Bool, +second: Bool, +a: Nat, +b: Nat, +half: Nat) -> Nat:
  Nat.mul(E.tall(plan, x_axis, second, a, b), Nat.add(half, half))

def tops(+plan: P.Plan, +x_axis: Bool, +second: Bool, +a: Nat, +b: Nat, +half: Nat, +body: Nat, +g: Nat, +fits: F.Le(1n+body, half)) -> V.Tops(plan, x_axis, second, a, b, half, body, Nat.add(half, g), N.top(plan, x_axis, second, a, b, half, body, g)):
  V.tops(plan, x_axis, second, a, b, half, body, Nat.add(half, g), V.narrow(half, body, F.true(Nat.is_le(1n+body, half), fits)))

def flat_low.on(m: Maybe<&2, Nat>, +plan: P.Plan, +x_axis: Bool, +second: Bool, +a: Nat, +b: Nat, +half: Nat, +body: Nat, +g: Nat, +fits: F.Le(1n+body, half), +no: F.No(X.any_ramp(plan, E.tile(x_axis, second, a, b))),
    tops: V.Tops(plan, x_axis, second, a, b, half, body, Nat.add(half, g), m)) -> N.Below(m, wide(plan, x_axis, second, a, b, half)):
  match m:
    case None{}:
      Unit{}
    case Some{+y}:
      A.up(y, wide(plan, x_axis, second, a, b, half), Q.level_top.on(plan, x_axis, second, a, b, half, body, g, y, fits, no, tops))

def flat_low(+plan: P.Plan, +x_axis: Bool, +second: Bool, +a: Nat, +b: Nat, +half: Nat, +body: Nat, +g: Nat, +fits: F.Le(1n+body, half), +no: F.No(X.any_ramp(plan, E.tile(x_axis, second, a, b)))) ->
    N.Below(N.top(plan, x_axis, second, a, b, half, body, g), wide(plan, x_axis, second, a, b, half)):
  flat_low.on(N.top(plan, x_axis, second, a, b, half, body, g), plan, x_axis, second, a, b, half, body, g, fits, no, tops(plan, x_axis, second, a, b, half, body, g, fits))

def flat_high.on(m: Maybe<&2, Nat>, +plan: P.Plan, +x_axis: Bool, +second: Bool, +a: Nat, +b: Nat, +half: Nat, +body: Nat, +g: Nat, +fits: F.Le(1n+body, half), +no: F.No(X.any_ramp(plan, E.tile(x_axis, second, a, b))), some: N.IsSome(m),
    tops: V.Tops(plan, x_axis, second, a, b, half, body, Nat.add(half, g), m)) -> Above(m, wide(plan, x_axis, second, a, b, half)):
  match m:
    case None{}:
      some
    case Some{+y}:
      A.down(y, wide(plan, x_axis, second, a, b, half), Q.level_top.on(plan, x_axis, second, a, b, half, body, g, y, fits, no, tops))

def flat_high(+plan: P.Plan, +x_axis: Bool, +second: Bool, +a: Nat, +b: Nat, +half: Nat, +body: Nat, +g: Nat, +fits: F.Le(1n+body, half), +no: F.No(X.any_ramp(plan, E.tile(x_axis, second, a, b))), some: N.IsSome(N.top(plan, x_axis, second, a, b, half, body, g))) ->
    Above(N.top(plan, x_axis, second, a, b, half, body, g), wide(plan, x_axis, second, a, b, half)):
  flat_high.on(N.top(plan, x_axis, second, a, b, half, body, g), plan, x_axis, second, a, b, half, body, g, fits, no, some, tops(plan, x_axis, second, a, b, half, body, g, fits))

def below_up(m: Maybe<&2, Nat>, +low: Nat, +more: Nat, +le: F.Le(low, more), below: N.Below(m, low)) -> N.Below(m, more):
  match m:
    case None{}:
      Unit{}
    case Some{+y}:
      A.trans(y, low, more, below, le)

# ---------------- Two reasons why the feet stay low ----------------

# Neither tile has a ramp. Or the body is slim, and ramps lead up beside the way to `climb` above
# `top` at most.
def Why(+plan: P.Plan, +x_axis: Bool, +a: Nat, +b: Nat, +half: Nat, +body: Nat, +thick: Nat, +top: Nat, +climb: Nat) -> Data:
  F.One(F.Both(F.No(X.any_ramp(plan, E.tile(x_axis, False{}, a, b))), F.No(X.any_ramp(plan, E.tile(x_axis, True{}, a, b)))),
    F.Both(F.Le(Nat.add(Nat.add(body, body), thick), half), F.Both(C.Up(plan, x_axis, False{}, a, b, top, climb), C.Up(plan, x_axis, True{}, a, b, top, climb))))

def up_of(+plan: P.Plan, +x_axis: Bool, second: Bool, +a: Nat, +b: Nat, +top: Nat, +climb: Nat, ups: F.Both(C.Up(plan, x_axis, False{}, a, b, top, climb), C.Up(plan, x_axis, True{}, a, b, top, climb))) -> C.Up(plan, x_axis, second, a, b, top, climb):
  match second:
    case True{}:
      (_, other) = ups
      other
    case False{}:
      (one, _) = ups
      one

def flat_of(+plan: P.Plan, +x_axis: Bool, second: Bool, +a: Nat, +b: Nat, flat: F.Both(F.No(X.any_ramp(plan, E.tile(x_axis, False{}, a, b))), F.No(X.any_ramp(plan, E.tile(x_axis, True{}, a, b))))) -> F.No(X.any_ramp(plan, E.tile(x_axis, second, a, b))):
  match second:
    case True{}:
      (_, other) = flat
      other
    case False{}:
      (one, _) = flat
      one

def tile_low(+plan: P.Plan, +x_axis: Bool, +second: Bool, +a: Nat, +b: Nat, +half: Nat, +body: Nat, +thick: Nat, +g: Nat, +top: Nat, +climb: Nat, +fits: F.Le(1n+body, half), +within: C.Within(half, body, thick, g),
    +own: F.Le(E.tall(plan, x_axis, second, a, b), top), +next: F.Le(E.tall(plan, x_axis, Bool.not(second), a, b), top), why: Why(plan, x_axis, a, b, half, body, thick, top, climb)) -> N.Below(N.top(plan, x_axis, second, a, b, half, body, g), C.limit(half, body, top, climb)):
  match why:
    case Inl{flat}:
      +h = E.tall(plan, x_axis, second, a, b)
      below_up(N.top(plan, x_axis, second, a, b, half, body, g), wide(plan, x_axis, second, a, b, half), C.limit(half, body, top, climb),
        A.le([top, half, climb, body, h], [A.Hint{G.M{G.L{2n}, G.V{1n}}, G.V{4n}, G.V{0n}}], G.M{G.V{4n}, G.A{G.V{1n}, G.V{1n}}},
        G.A{G.M{G.V{0n}, G.A{G.V{1n}, G.V{1n}}}, G.M{G.V{2n}, G.V{3n}}}, 0n, G.M{G.V{2n}, G.V{3n}}, (own, Unit{}), {==}),
        flat_low(plan, x_axis, second, a, b, half, body, g, fits, flat_of(plan, x_axis, second, a, b, flat)))
    case Inr{(+slim, ups)}:
      C.climb_below(N.top(plan, x_axis, second, a, b, half, body, g), plan, x_axis, second, a, b, half, body, thick, g, top, climb, fits, slim, within, own, next, up_of(plan, x_axis, second, a, b, top, climb, ups), tops(plan, x_axis, second, a, b, half, body, g, fits))

# In the frame the feet stay below the limit, just before each place and just after it.
def Limited(+plan: P.Plan, +x_axis: Bool, +a: Nat, +b: Nat, +half: Nat, +body: Nat, +g: Nat, +low: Nat) -> Data:
  F.Both(F.Le(H.before(plan, x_axis, a, b, half, body, g), low), F.Le(H.after(plan, x_axis, a, b, half, body, g), low))

def always(r: Bool, -a: Data, one: a) -> I.If(r, a):
  match r:
    case True{}:
      one
    case False{}:
      Unit{}

def limited.on(+plan: P.Plan, +x_axis: Bool, +a: Nat, +b: Nat, +half: Nat, +body: Nat, +g: Nat, +low: Nat, +one: N.Below(N.top(plan, x_axis, False{}, a, b, half, body, g), low), +other: N.Below(N.top(plan, x_axis, True{}, a, b, half, body, g), low)) ->
    Limited(plan, x_axis, a, b, half, body, g, low):
  (before_low(plan, x_axis, a, b, half, body, g, low, always(Nat.is_le(g, Nat.add(half, body)), N.Below(N.top(plan, x_axis, False{}, a, b, half, body, g), low), one), always(Nat.is_lt(half, Nat.add(g, body)), N.Below(N.top(plan, x_axis, True{}, a, b, half, body, g), low), other)),
    after_low(plan, x_axis, a, b, half, body, g, low, always(Nat.is_lt(g, Nat.add(half, body)), N.Below(N.top(plan, x_axis, False{}, a, b, half, body, g), low), one), always(Nat.is_le(half, Nat.add(g, body)), N.Below(N.top(plan, x_axis, True{}, a, b, half, body, g), low), other)))

def limited(+plan: P.Plan, +x_axis: Bool, +a: Nat, +b: Nat, +half: Nat, +body: Nat, +thick: Nat, +g: Nat, +top: Nat, +climb: Nat, +fits: F.Le(1n+body, half), +within: C.Within(half, body, thick, g),
    +first: F.Le(E.tall(plan, x_axis, False{}, a, b), top), +second: F.Le(E.tall(plan, x_axis, True{}, a, b), top), +why: Why(plan, x_axis, a, b, half, body, thick, top, climb)) -> Limited(plan, x_axis, a, b, half, body, g, C.limit(half, body, top, climb)):
  limited.on(plan, x_axis, a, b, half, body, g, C.limit(half, body, top, climb), tile_low(plan, x_axis, False{}, a, b, half, body, thick, g, top, climb, fits, within, first, second, why),
    tile_low(plan, x_axis, True{}, a, b, half, body, thick, g, top, climb, fits, within, second, first, why))

# ---------------- Three places where level tiles set the height ----------------

def Flat(+plan: P.Plan, +x_axis: Bool, +a: Nat, +b: Nat) -> Data:
  F.Both(F.No(X.any_ramp(plan, E.tile(x_axis, False{}, a, b))), F.No(X.any_ramp(plan, E.tile(x_axis, True{}, a, b))))

# At the edge the body is on both tiles.
def edge_high(+plan: P.Plan, +x_axis: Bool, second: Bool, +a: Nat, +b: Nat, +half: Nat, +body: Nat, +fits: F.Le(1n+body, half), +thin: F.Le(1n, body), +flat: Flat(plan, x_axis, a, b)) ->
    F.Le(wide(plan, x_axis, second, a, b, half), H.before(plan, x_axis, a, b, half, body, half)):
  match second:
    case False{}:
      +on = A.le([half, body], Nil{}, G.V{0n}, G.A{G.V{0n}, G.V{1n}}, 0n, G.V{1n}, Unit{}, {==})
      before_first(plan, x_axis, a, b, half, body, half, wide(plan, x_axis, False{}, a, b, half), on,
        flat_high(plan, x_axis, False{}, a, b, half, body, half, fits, flat_of(plan, x_axis, False{}, a, b, flat), N.has_top(plan, x_axis, False{}, a, b, half, body, half, fits, N.reached.first(half, body, half, fits, on, F.order(half, half)))))
    case True{}:
      +on = A.le([half, body], Nil{}, G.V{0n}, G.A{G.V{0n}, G.V{1n}}, 0n, G.V{1n}, Unit{}, {==})
      before_second(plan, x_axis, a, b, half, body, half, wide(plan, x_axis, True{}, a, b, half),
        J.to_lt(half, Nat.add(half, body), A.le([half, body], [A.Hint{G.L{1n}, G.L{1n}, G.V{1n}}], G.A{G.L{1n}, G.V{0n}}, G.A{G.V{0n}, G.V{1n}}, 0n, G.L{0n},
        (thin, Unit{}), {==})),
        flat_high(plan, x_axis, True{}, a, b, half, body, half, fits, flat_of(plan, x_axis, True{}, a, b, flat),
          N.has_top(plan, x_axis, True{}, a, b, half, body, half, fits, N.reached.second(half, body, half, fits,
          A.le([half], Nil{}, G.V{0n}, G.A{G.V{0n}, G.V{0n}}, 0n, G.V{0n}, Unit{}, {==}), on, F.order(half, half)))))

# The place where the body comes to a frame, or the one where it leaves it.
def Rim(second: Bool, +half: Nat, +body: Nat, +thick: Nat, +g: Nat) -> Data:
  match second:
    case False{}:
      F.Same(Nat.add(g, Nat.add(body, thick)), half)
    case True{}:
      F.Same(g, Nat.add(half, Nat.add(body, thick)))

def no_lt(+a: Nat, +b: Nat, +ba: F.Le(b, a)) -> F.No(Nat.is_lt(a, b)):
  %Equal.sym(Bool, Nat.is_lt(a, b), False{}, J.no_lt(a, b, ba)) : F.No(_)
  Unit{}

def no_le(+a: Nat, +b: Nat, +ba: F.Le(1n+b, a)) -> F.No(Nat.is_le(a, b)):
  %Equal.sym(Bool, Nat.is_le(a, b), False{}, J.no_le(a, b, ba)) : F.No(_)
  Unit{}

def none_if(r: Bool, -a: Data, no: F.No(r)) -> I.If(r, a):
  match r:
    case True{}:
      Empty.absurd(a, no)
    case False{}:
      Unit{}

# Where the body comes to the frame it's on the first tile alone, and where it leaves it on the second one.
def rim_low(+plan: P.Plan, +x_axis: Bool, second: Bool, +a: Nat, +b: Nat, +half: Nat, +body: Nat, +thick: Nat, +g: Nat, +fits: F.Le(1n+body, half), +solid: F.Le(1n, thick), +flat: Flat(plan, x_axis, a, b), at: Rim(second, half, body, thick, g)) ->
    F.Le(H.before(plan, x_axis, a, b, half, body, g), wide(plan, x_axis, second, a, b, half)):
  match second:
    case False{}:
      +low = wide(plan, x_axis, False{}, a, b, half)
      +at = at
      before_low(plan, x_axis, a, b, half, body, g, low, always(Nat.is_le(g, Nat.add(half, body)), N.Below(N.top(plan, x_axis, False{}, a, b, half, body, g), low), flat_low(plan, x_axis, False{}, a, b, half, body, g, fits, flat_of(plan, x_axis, False{}, a, b, flat))),
        none_if(Nat.is_lt(half, Nat.add(g, body)), N.Below(N.top(plan, x_axis, True{}, a, b, half, body, g), low),
          no_lt(half, Nat.add(g, body), A.le([half, g, body, thick], [A.Hint{G.L{1n}, G.A{G.V{1n}, G.A{G.V{2n}, G.V{3n}}}, G.V{0n}}], G.A{G.V{1n}, G.V{2n}}, G.V{0n}, 0n,
          G.V{3n}, (A.up(Nat.add(g, Nat.add(body, thick)), half, at), Unit{}), {==}))))
    case True{}:
      +low = wide(plan, x_axis, True{}, a, b, half)
      +at = at
      before_low(plan, x_axis, a, b, half, body, g, low, none_if(Nat.is_le(g, Nat.add(half, body)), N.Below(N.top(plan, x_axis, False{}, a, b, half, body, g), low),
        no_le(g, Nat.add(half, body), A.le([g, half, body, thick], [A.Hint{G.L{1n}, G.A{G.V{1n}, G.A{G.V{2n}, G.V{3n}}}, G.V{0n}}, A.Hint{G.L{1n}, G.L{1n}, G.V{3n}}],
        G.A{G.L{1n}, G.A{G.V{1n}, G.V{2n}}}, G.V{0n}, 0n, G.L{0n}, (A.down(g, Nat.add(half, Nat.add(body, thick)), at), (solid, Unit{})), {==}))),
        always(Nat.is_lt(half, Nat.add(g, body)), N.Below(N.top(plan, x_axis, True{}, a, b, half, body, g), low), flat_low(plan, x_axis, True{}, a, b, half, body, g, fits, flat_of(plan, x_axis, True{}, a, b, flat))))
