import Base
import ../../highest-support-162/subject.bend as S
import ../../highest-support-162/order.bend as O
import ../map.bend as P
import ../subject.bend as M
import ../statements.bend as L
import ./algebra.bend as G
import ./numbers.bend as N
import ./logic.bend as B
import ./tile.bend as T
import ./world.bend as W
import ./under.bend as U
import ./way.bend as V
import ./walk.bend as K
import ./jump.bend as J
import ./step.bend as X

# ---------------- Exactly ----------------

def then(-a: Type, -b: Type, -c: Type, ab: L.Exactly(a, b), bc: L.Exactly(b, c)) -> L.Exactly(a, c):
  (f, g) = ab
  (h, i) = bc
  (x => h(f(x)), y => g(i(y)))

def or_to(-p: Bool, -q: Bool, -a: Type, -b: Type, f: B.Yes(p) -> a, g: B.Yes(q) -> b, some: Or(B.Yes(p), B.Yes(q))) -> Or(a, b):
  match some:
    case Inl{x}:
      Inl{f(x)}
    case Inr{x}:
      Inr{g(x)}

def or_from(p: Bool, -q: Bool, -a: Type, -b: Type, f: a -> B.Yes(p), g: b -> B.Yes(q), some: Or(a, b)) -> B.Yes(p || q):
  match some:
    case Inl{x}:
      B.or_left(p, q, f(x))
    case Inr{x}:
      B.or_right(p, q, g(x))

def either_one(+p: Bool, -q: Bool, -a: Type, -b: Type, one: L.Exactly(B.Yes(p), a), other: L.Exactly(B.Yes(q), b)) -> L.Exactly(B.Yes(p || q), Or(a, b)):
  (f, g) = one
  (h, i) = other
  (some => or_to(p, q, a, b, f, h, B.or_either(p, q, some)), some => or_from(p, q, a, b, g, i, some))

# ---------------- Both tiles are under the body where a step can be ----------------

def SomeTop(+plan: P.Plan, +x_axis: Bool, +second: Bool, +a: Nat, +b: Nat, +half: Nat, +body: Nat, +m: Nat) -> Type:
  Exists(Nat, h => {V.top_height(plan, x_axis, second, a, b, half, body, m) == Some{h} : Maybe<&2, Nat>})

def some_top.on(+plan: P.Plan, +x_axis: Bool, +second: Bool, +a: Nat, +b: Nat, +half: Nat, +body: Nat, +m: Nat, +u: Nat,
    along: T.Along(U.start(second, half), half, body, Nat.sub(m, body), u), y: Maybe<&2, Nat>,
    e: {V.top_height(plan, x_axis, second, a, b, half, body, m) == y : Maybe<&2, Nat>}, tops: V.Tops(plan, x_axis, second, a, b, half, body, m, y)) ->
    SomeTop(plan, x_axis, second, a, b, half, body, m):
  match y:
    case None{}:
      Empty.absurd(SomeTop(plan, x_axis, second, a, b, half, body, m), tops(u, half, along, (O.le_add(half, body), O.le_add(half, body))))
    case Some{+h}:
      (h, e)

def some_top(+plan: P.Plan, +x_axis: Bool, +second: Bool, +a: Nat, +b: Nat, +half: Nat, +body: Nat, +m: Nat, +u: Nat, fits: L.AtMost(body, half),
    along: T.Along(U.start(second, half), half, body, Nat.sub(m, body), u)) -> SomeTop(plan, x_axis, second, a, b, half, body, m):
  some_top.on(plan, x_axis, second, a, b, half, body, m, u, along, V.top_height(plan, x_axis, second, a, b, half, body, m), {==},
    V.tops(plan, x_axis, second, a, b, half, body, m, fits))

def top_is(+plan: P.Plan, +x_axis: Bool, +second: Bool, +a: Nat, +b: Nat, +half: Nat, +body: Nat, +m: Nat, +h: Nat, fits: L.AtMost(body, half),
    e: {V.top_height(plan, x_axis, second, a, b, half, body, m) == Some{h} : Maybe<&2, Nat>}) -> V.Tops(plan, x_axis, second, a, b, half, body, m, Some{h}):
  %e : V.Tops(plan, x_axis, second, a, b, half, body, m, _)
  V.tops(plan, x_axis, second, a, b, half, body, m, fits)

# Where the body comes to the second tile, and where it leaves the first.
def comes(+half: Nat, +body: Nat) -> Nat:
  Nat.sub(half, body)

def leaves(+half: Nat, +body: Nat) -> Nat:
  Nat.add(half, body)

def meet(second: Bool, +half: Nat, +body: Nat) -> Nat:
  Bool.pick(Nat, second, comes(half, body), leaves(half, body))

# The center of the body is a whole tile less or more its own half from the back of the first tile.
def comes_far(+half: Nat, +body: Nat, +r: Nat, gap: {Nat.add(body, r) == half : Nat}) -> {Nat.add(Nat.add(half, r), body) == Nat.add(half, half) : Nat}:
  %gap : {Nat.add(Nat.add(half, r), body) == Nat.add(half, _) : Nat}
  G.same_value([half, body, r], G.A{G.A{G.a(), G.c()}, G.b()}, G.A{G.a(), G.A{G.b(), G.c()}}, {==})

def meets_first.comes(+half: Nat, +body: Nat, +r: Nat, wide: L.AtMost(body, Nat.add(half, r)), far: {Nat.add(Nat.add(half, r), body) == Nat.add(half, half) : Nat}) ->
    T.Along(0n, half, body, Nat.sub(Nat.add(half, r), body), Nat.add(half, r)):
  +m = Nat.add(half, r)
  (%far : L.AtMost(m, _)
      O.le_add(m, body), W.stretch(m, m, body, wide, (O.le_add(m, body), O.le_add(m, body))))

def meets_second.comes(+half: Nat, +body: Nat, +r: Nat, wide: L.AtMost(body, Nat.add(half, r)),
    far: Pair({Nat.add(Nat.add(half, r), body) == Nat.add(half, half) : Nat}, {Nat.add(Nat.add(half, r), body) == Nat.add(half, half) : Nat})) ->
    T.Along(Nat.add(half, half), half, body, Nat.sub(Nat.add(half, r), body), 0n):
  (one, other) = far
  +m = Nat.add(half, r)
  +w = Nat.add(half, half)
  (O.zero_le(w), W.stretch(Nat.add(w, 0n), m, body, wide,
    %Equal.sym(Nat, Nat.add(w, 0n), w, G.add_zero(w)) : L.Near(_, m, body)
      (%one : L.AtMost(_, Nat.add(m, body))
          O.refl(Nat.add(m, body)),
        %other : L.AtMost(m, Nat.add(_, body))
          O.trans(m, Nat.add(m, body), Nat.add(Nat.add(m, body), body), O.le_add(m, body), O.le_add(Nat.add(m, body), body)))))

def leaves_far(+half: Nat, +body: Nat) -> {Nat.add(half, Nat.add(half, body)) == Nat.add(Nat.add(half, half), body) : Nat}:
  Equal.sym(Nat, Nat.add(Nat.add(half, half), body), Nat.add(half, Nat.add(half, body)), G.add_assoc(half, half, body))

def meets_first.leaves(+half: Nat, +body: Nat, wide: L.AtMost(body, Nat.add(half, Nat.add(half, body)))) ->
    T.Along(0n, half, body, Nat.sub(Nat.add(half, Nat.add(half, body)), body), Nat.add(half, half)):
  +w = Nat.add(half, half)
  (O.refl(w), W.stretch(w, Nat.add(half, Nat.add(half, body)), body, wide,
    %Equal.sym(Nat, Nat.add(half, Nat.add(half, body)), Nat.add(w, body), leaves_far(half, body)) : L.Near(w, _, body)
      (O.trans(w, Nat.add(w, body), Nat.add(Nat.add(w, body), body), O.le_add(w, body), O.le_add(Nat.add(w, body), body)), O.refl(Nat.add(w, body)))))

def meets_second.leaves(+half: Nat, +body: Nat, wide: L.AtMost(body, Nat.add(half, Nat.add(half, body))), fits: L.AtMost(body, half)) ->
    T.Along(Nat.add(half, half), half, body, Nat.sub(Nat.add(half, Nat.add(half, body)), body), body):
  +w = Nat.add(half, half)
  (O.trans(body, half, w, fits, O.le_add(half, half)), W.stretch(Nat.add(w, body), Nat.add(half, Nat.add(half, body)), body, wide,
    %Equal.sym(Nat, Nat.add(half, Nat.add(half, body)), Nat.add(w, body), leaves_far(half, body)) : L.Near(Nat.add(w, body), _, body)
      (O.le_add(Nat.add(w, body), body), O.le_add(Nat.add(w, body), body))))

# ---------------- The step at one of the two places ----------------

def Is(+plan: P.Plan, +x_axis: Bool, +second: Bool, +a: Nat, +b: Nat, +half: Nat, +body: Nat, +m: Nat, +h: Nat) -> Type:
  {V.top_height(plan, x_axis, second, a, b, half, body, m) == Some{h} : Maybe<&2, Nat>}

def Here(+plan: P.Plan, +x_axis: Bool, +second: Bool, +a: Nat, +b: Nat) -> Type:
  B.Yes(P.painted(plan, V.tile_spot(x_axis, second, a, b)))

def exact_step(+plan: P.Plan, +x_axis: Bool, +second: Bool, +a: Nat, +b: Nat, +half: Nat, +body: Nat, +m: Nat, +limit: Nat, +y: Nat, +z: Nat,
    this: Pair(Is(plan, x_axis, second, a, b, half, body, m, y), Is(plan, x_axis, second, a, b, half, body, m, y)),
    that: Pair(Is(plan, x_axis, Bool.not(second), a, b, half, body, m, z), Is(plan, x_axis, Bool.not(second), a, b, half, body, m, z)),
    painted: Here(plan, x_axis, second, a, b), painted2: Here(plan, x_axis, Bool.not(second), a, b),
    rooms: Pair(Pair(V.Room(half, body, m), V.Room(half, body, m)), Pair(V.Room(half, body, m), V.Room(half, body, m))),
    fits: Pair(Pair(L.AtMost(body, half), L.AtMost(body, half)), Pair(L.AtMost(body, half), L.AtMost(body, half)))) ->
    L.Exactly(J.Over(z, y, limit), X.Step(plan, x_axis, second, a, b, half, body, m, limit)):
  (this1, this2) = this
  (that1, that2) = that
  ((room1, room2), (room3, room4)) = rooms
  ((fit1, fit2), (fit3, fit4)) = fits
  (over => X.step_to(plan, x_axis, second, a, b, half, body, m, limit, y, z,
      X.top_spot(plan, x_axis, second, a, b, half, body, m, y, painted, room1, top_is(plan, x_axis, second, a, b, half, body, m, y, fit1, this1)), room2, over,
      top_is(plan, x_axis, Bool.not(second), a, b, half, body, m, z, fit2, that1)),
    step => X.step_from(plan, x_axis, second, a, b, half, body, m, limit, y, z, step, room3,
      X.top_spot(plan, x_axis, Bool.not(second), a, b, half, body, m, z, painted2, room4, top_is(plan, x_axis, Bool.not(second), a, b, half, body, m, z, fit3, that2)),
      top_is(plan, x_axis, second, a, b, half, body, m, y, fit4, this2)))

def swap(-a: Type, -b: Type, some: Or(a, b)) -> Or(b, a):
  match some:
    case Inl{x}:
      Inr{x}
    case Inr{x}:
      Inl{x}

# Over the limit to the higher of two heights, or to the other one: the same thing.
def over_same(+low: Nat, +high: Nat, +top: Nat, +limit: Nat, pick: Or({top == low : Nat}, {top == high : Nat}), above: L.AtMost(high, top)) ->
    L.Exactly(J.Over(low, top, limit), J.Over(low, high, limit)):
  (over => J.over_max(low, high, top, limit, pick, over), over => O.trans(1n+Nat.add(low, limit), high, top, over, above))

def at_comes(+plan: P.Plan, +x_axis: Bool, +a: Nat, +b: Nat, +half: Nat, +body: Nat, +m: Nat, +limit: Nat, +y: Nat, +z: Nat,
    first: Pair(Is(plan, x_axis, False{}, a, b, half, body, m, y), Pair(Is(plan, x_axis, False{}, a, b, half, body, m, y), Is(plan, x_axis, False{}, a, b, half, body, m, y))),
    second: Pair(Is(plan, x_axis, True{}, a, b, half, body, m, z), Pair(Is(plan, x_axis, True{}, a, b, half, body, m, z), Is(plan, x_axis, True{}, a, b, half, body, m, z))),
    painted: Here(plan, x_axis, False{}, a, b), painted2: Here(plan, x_axis, True{}, a, b),
    rooms: Pair(Pair(V.Room(half, body, m), V.Room(half, body, m)), Pair(V.Room(half, body, m), V.Room(half, body, m))),
    fits: Pair(Pair(L.AtMost(body, half), L.AtMost(body, half)), Pair(L.AtMost(body, half), L.AtMost(body, half)))) ->
    L.Exactly(B.Yes(M.too_high(V.top_height(plan, x_axis, False{}, a, b, half, body, m),
        S.higher(V.top_height(plan, x_axis, False{}, a, b, half, body, m), V.top_height(plan, x_axis, True{}, a, b, half, body, m)), limit)),
      X.Step(plan, x_axis, True{}, a, b, half, body, m, limit)):
  (one, more) = first
  (two, more2) = second
  +top = Nat.max(y, z)
  %Equal.sym(Maybe<&2, Nat>, V.top_height(plan, x_axis, False{}, a, b, half, body, m), Some{y}, one) :
    L.Exactly(B.Yes(M.too_high(_, S.higher(_, V.top_height(plan, x_axis, True{}, a, b, half, body, m)), limit)), X.Step(plan, x_axis, True{}, a, b, half, body, m, limit))
  %Equal.sym(Maybe<&2, Nat>, V.top_height(plan, x_axis, True{}, a, b, half, body, m), Some{z}, two) :
    L.Exactly(B.Yes(M.too_high(Some{y}, S.higher(Some{y}, _), limit)), X.Step(plan, x_axis, True{}, a, b, half, body, m, limit))
  then(B.Yes(M.too_high(Some{y}, Some{top}, limit)), J.Over(y, top, limit), X.Step(plan, x_axis, True{}, a, b, half, body, m, limit),
    J.up_is(y, top, limit, N.two(Bool, Nat.is_le(y, top), True{}, O.le_max_l(y, z))),
    then(J.Over(y, top, limit), J.Over(y, z, limit), X.Step(plan, x_axis, True{}, a, b, half, body, m, limit),
      over_same(y, z, top, limit, O.max_pick(y, z), O.le_max_r(y, z)),
      exact_step(plan, x_axis, True{}, a, b, half, body, m, limit, z, y, more2, more, painted2, painted, rooms, fits)))

def at_leaves(+plan: P.Plan, +x_axis: Bool, +a: Nat, +b: Nat, +half: Nat, +body: Nat, +m: Nat, +limit: Nat, +y: Nat, +z: Nat,
    first: Pair(Is(plan, x_axis, False{}, a, b, half, body, m, y), Pair(Is(plan, x_axis, False{}, a, b, half, body, m, y), Is(plan, x_axis, False{}, a, b, half, body, m, y))),
    second: Pair(Is(plan, x_axis, True{}, a, b, half, body, m, z), Pair(Is(plan, x_axis, True{}, a, b, half, body, m, z), Is(plan, x_axis, True{}, a, b, half, body, m, z))),
    painted: Here(plan, x_axis, False{}, a, b), painted2: Here(plan, x_axis, True{}, a, b),
    rooms: Pair(Pair(V.Room(half, body, m), V.Room(half, body, m)), Pair(V.Room(half, body, m), V.Room(half, body, m))),
    fits: Pair(Pair(L.AtMost(body, half), L.AtMost(body, half)), Pair(L.AtMost(body, half), L.AtMost(body, half)))) ->
    L.Exactly(B.Yes(M.too_high(S.higher(V.top_height(plan, x_axis, False{}, a, b, half, body, m), V.top_height(plan, x_axis, True{}, a, b, half, body, m)),
        V.top_height(plan, x_axis, True{}, a, b, half, body, m), limit)),
      X.Step(plan, x_axis, False{}, a, b, half, body, m, limit)):
  (one, more) = first
  (two, more2) = second
  +top = Nat.max(y, z)
  %Equal.sym(Maybe<&2, Nat>, V.top_height(plan, x_axis, True{}, a, b, half, body, m), Some{z}, two) :
    L.Exactly(B.Yes(M.too_high(S.higher(V.top_height(plan, x_axis, False{}, a, b, half, body, m), _), _, limit)), X.Step(plan, x_axis, False{}, a, b, half, body, m, limit))
  %Equal.sym(Maybe<&2, Nat>, V.top_height(plan, x_axis, False{}, a, b, half, body, m), Some{y}, one) :
    L.Exactly(B.Yes(M.too_high(S.higher(_, Some{z}), Some{z}, limit)), X.Step(plan, x_axis, False{}, a, b, half, body, m, limit))
  then(B.Yes(M.too_high(Some{top}, Some{z}, limit)), J.Over(z, top, limit), X.Step(plan, x_axis, False{}, a, b, half, body, m, limit),
    J.down_is(z, top, limit, N.two(Bool, Nat.is_le(z, top), True{}, O.le_max_r(y, z))),
    then(J.Over(z, top, limit), J.Over(z, y, limit), X.Step(plan, x_axis, False{}, a, b, half, body, m, limit),
      over_same(z, y, top, limit, swap({top == y : Nat}, {top == z : Nat}, O.max_pick(y, z)), O.le_max_l(y, z)),
      exact_step(plan, x_axis, False{}, a, b, half, body, m, limit, y, z, more, more2, painted, painted2, rooms, fits)))

# ---------------- Both places together ----------------

def Twice(-a: Type) -> Type:
  Pair(a, a)

def Fit(+half: Nat, +body: Nat) -> Type:
  L.AtMost(1n+body, half)

def fits4(-half: Nat, -body: Nat, fits: Fit(half, body)) -> Twice(Twice(Fit(half, body))):
  %fits : Pair(Pair({Nat.is_le(1n+body, half) == _ : Bool}, {Nat.is_le(1n+body, half) == _ : Bool}),
    Pair({Nat.is_le(1n+body, half) == _ : Bool}, {Nat.is_le(1n+body, half) == _ : Bool}))
  (({==}, {==}), ({==}, {==}))

def fits16.on(-half: Nat, -body: Nat, fits: Twice(Twice(Fit(half, body)))) -> Twice(Twice(Twice(Twice(Fit(half, body))))):
  ((a, b), (c, d)) = fits
  ((fits4(half, body, a), fits4(half, body, b)), (fits4(half, body, c), fits4(half, body, d)))

def fits16(-half: Nat, -body: Nat, fits: Fit(half, body)) -> Twice(Twice(Twice(Twice(Fit(half, body))))):
  fits16.on(half, body, fits4(half, body, fits))

def narrow4.on(+half: Nat, +body: Nat, fits: Twice(Twice(Fit(half, body)))) -> Twice(Twice(L.AtMost(body, half))):
  ((a, b), (c, d)) = fits
  ((V.narrow(half, body, a), V.narrow(half, body, b)), (V.narrow(half, body, c), V.narrow(half, body, d)))

def narrow4(+half: Nat, +body: Nat, fits: Fit(half, body)) -> Twice(Twice(L.AtMost(body, half))):
  narrow4.on(half, body, fits4(half, body, fits))

def rooms4.on(-half: Nat, -body: Nat, -m: Nat, rooms: Twice(V.Room(half, body, m))) -> Twice(Twice(V.Room(half, body, m))):
  (a, b) = rooms
  (V.two_rooms(half, body, m, a), V.two_rooms(half, body, m, b))

def rooms4(+half: Nat, +body: Nat, +g: Nat, on: L.AtMost(g, Nat.add(half, half)), fits: Twice(Fit(half, body))) -> Twice(Twice(V.Room(half, body, Nat.add(half, g)))):
  rooms4.on(half, body, Nat.add(half, g), V.two_rooms(half, body, Nat.add(half, g), K.room_at(half, body, g, on, fits)))

def comes_on(+half: Nat, +body: Nat) -> L.AtMost(comes(half, body), Nat.add(half, half)):
  O.trans(Nat.sub(half, body), half, Nat.add(half, half), O.sub_le(half, body), O.le_add(half, half))

def leaves_on(+half: Nat, +body: Nat, fits: Fit(half, body)) -> L.AtMost(leaves(half, body), Nat.add(half, half)):
  O.add_left(half, body, half, V.narrow(half, body, fits))

def wide(+half: Nat, +body: Nat, +g: Nat, fits: Fit(half, body)) -> L.AtMost(body, Nat.add(half, g)):
  O.trans(body, half, Nat.add(half, g), V.narrow(half, body, fits), O.le_add(half, g))

def far(+half: Nat, +body: Nat, fits: Fit(half, body)) -> {Nat.add(Nat.add(half, comes(half, body)), body) == Nat.add(half, half) : Nat}:
  comes_far(half, body, Nat.sub(half, body), N.gap(body, half, V.narrow(half, body, fits)))

def comes_first(+plan: P.Plan, +x_axis: Bool, +a: Nat, +b: Nat, +half: Nat, +body: Nat, fits: Twice(Twice(Fit(half, body)))) ->
    SomeTop(plan, x_axis, False{}, a, b, half, body, Nat.add(half, comes(half, body))):
  ((one, two), (three, _)) = fits
  +m = Nat.add(half, comes(half, body))
  some_top(plan, x_axis, False{}, a, b, half, body, m, m, V.narrow(half, body, one),
    meets_first.comes(half, body, comes(half, body), wide(half, body, comes(half, body), two), far(half, body, three)))

def comes_second(+plan: P.Plan, +x_axis: Bool, +a: Nat, +b: Nat, +half: Nat, +body: Nat, fits: Twice(Twice(Fit(half, body)))) ->
    SomeTop(plan, x_axis, True{}, a, b, half, body, Nat.add(half, comes(half, body))):
  ((one, two), (three, four)) = fits
  +m = Nat.add(half, comes(half, body))
  some_top(plan, x_axis, True{}, a, b, half, body, m, 0n, V.narrow(half, body, one),
    meets_second.comes(half, body, comes(half, body), wide(half, body, comes(half, body), two), (far(half, body, three), far(half, body, four))))

def leaves_first(+plan: P.Plan, +x_axis: Bool, +a: Nat, +b: Nat, +half: Nat, +body: Nat, fits: Twice(Fit(half, body))) ->
    SomeTop(plan, x_axis, False{}, a, b, half, body, Nat.add(half, leaves(half, body))):
  (one, two) = fits
  +m = Nat.add(half, leaves(half, body))
  some_top(plan, x_axis, False{}, a, b, half, body, m, Nat.add(half, half), V.narrow(half, body, one), meets_first.leaves(half, body, wide(half, body, leaves(half, body), two)))

def leaves_second(+plan: P.Plan, +x_axis: Bool, +a: Nat, +b: Nat, +half: Nat, +body: Nat, fits: Twice(Twice(Fit(half, body)))) ->
    SomeTop(plan, x_axis, True{}, a, b, half, body, Nat.add(half, leaves(half, body))):
  ((one, two), (three, _)) = fits
  +m = Nat.add(half, leaves(half, body))
  some_top(plan, x_axis, True{}, a, b, half, body, m, body, V.narrow(half, body, one),
    meets_second.leaves(half, body, wide(half, body, leaves(half, body), two), V.narrow(half, body, three)))

def three_is(-t: Maybe<&2, Nat>, -h: Nat, e: {t == Some{h} : Maybe<&2, Nat>}) ->
    Pair({t == Some{h} : Maybe<&2, Nat>}, Pair({t == Some{h} : Maybe<&2, Nat>}, {t == Some{h} : Maybe<&2, Nat>})):
  %e : Pair({t == _ : Maybe<&2, Nat>}, Pair({t == _ : Maybe<&2, Nat>}, {t == _ : Maybe<&2, Nat>}))
  ({==}, ({==}, {==}))

def comes_exact(+plan: P.Plan, +x_axis: Bool, +a: Nat, +b: Nat, +half: Nat, +body: Nat, +m: Nat, +limit: Nat,
    first: SomeTop(plan, x_axis, False{}, a, b, half, body, m), second: SomeTop(plan, x_axis, True{}, a, b, half, body, m),
    painted: Here(plan, x_axis, False{}, a, b), painted2: Here(plan, x_axis, True{}, a, b),
    rooms: Twice(Twice(V.Room(half, body, m))), fits: Twice(Twice(L.AtMost(body, half)))) ->
    L.Exactly(B.Yes(M.too_high(V.top_height(plan, x_axis, False{}, a, b, half, body, m),
        S.higher(V.top_height(plan, x_axis, False{}, a, b, half, body, m), V.top_height(plan, x_axis, True{}, a, b, half, body, m)), limit)),
      X.Step(plan, x_axis, True{}, a, b, half, body, m, limit)):
  (+y, one) = first
  (+z, two) = second
  at_comes(plan, x_axis, a, b, half, body, m, limit, y, z, three_is(V.top_height(plan, x_axis, False{}, a, b, half, body, m), y, one),
    three_is(V.top_height(plan, x_axis, True{}, a, b, half, body, m), z, two), painted, painted2, rooms, fits)

def leaves_exact(+plan: P.Plan, +x_axis: Bool, +a: Nat, +b: Nat, +half: Nat, +body: Nat, +m: Nat, +limit: Nat,
    first: SomeTop(plan, x_axis, False{}, a, b, half, body, m), second: SomeTop(plan, x_axis, True{}, a, b, half, body, m),
    painted: Here(plan, x_axis, False{}, a, b), painted2: Here(plan, x_axis, True{}, a, b),
    rooms: Twice(Twice(V.Room(half, body, m))), fits: Twice(Twice(L.AtMost(body, half)))) ->
    L.Exactly(B.Yes(M.too_high(S.higher(V.top_height(plan, x_axis, False{}, a, b, half, body, m), V.top_height(plan, x_axis, True{}, a, b, half, body, m)),
        V.top_height(plan, x_axis, True{}, a, b, half, body, m), limit)),
      X.Step(plan, x_axis, False{}, a, b, half, body, m, limit)):
  (+y, one) = first
  (+z, two) = second
  at_leaves(plan, x_axis, a, b, half, body, m, limit, y, z, three_is(V.top_height(plan, x_axis, False{}, a, b, half, body, m), y, one),
    three_is(V.top_height(plan, x_axis, True{}, a, b, half, body, m), z, two), painted, painted2, rooms, fits)

# The model's test on the heights of the two tiles.
def jumps(+plan: P.Plan, +x_axis: Bool, +a: Nat, +b: Nat, +half: Nat, +body: Nat, +limit: Nat) -> Bool:
  +mc = Nat.add(half, comes(half, body))
  +ml = Nat.add(half, leaves(half, body))
  M.too_high(V.top_height(plan, x_axis, False{}, a, b, half, body, mc),
      S.higher(V.top_height(plan, x_axis, False{}, a, b, half, body, mc), V.top_height(plan, x_axis, True{}, a, b, half, body, mc)), limit)
    || M.too_high(S.higher(V.top_height(plan, x_axis, False{}, a, b, half, body, ml), V.top_height(plan, x_axis, True{}, a, b, half, body, ml)),
      V.top_height(plan, x_axis, True{}, a, b, half, body, ml), limit)

def Steps(+plan: P.Plan, +x_axis: Bool, +a: Nat, +b: Nat, +half: Nat, +body: Nat, +limit: Nat) -> Type:
  Or(X.Step(plan, x_axis, True{}, a, b, half, body, Nat.add(half, comes(half, body)), limit),
    X.Step(plan, x_axis, False{}, a, b, half, body, Nat.add(half, leaves(half, body)), limit))

def jumps_exact.on(+plan: P.Plan, +x_axis: Bool, +a: Nat, +b: Nat, +half: Nat, +body: Nat, +limit: Nat,
    painted: Twice(Here(plan, x_axis, False{}, a, b)), painted2: Twice(Here(plan, x_axis, True{}, a, b)),
    fits: Twice(Twice(Twice(Twice(Fit(half, body))))), more: Twice(Twice(Fit(half, body)))) ->
    L.Exactly(B.Yes(jumps(plan, x_axis, a, b, half, body, limit)), Steps(plan, x_axis, a, b, half, body, limit)):
  (p1, p2) = painted
  (q1, q2) = painted2
  ((f1, f2), ((f3, f3b), f4)) = fits
  ((g1, g2), (g3, g4)) = more
  +mc = Nat.add(half, comes(half, body))
  +ml = Nat.add(half, leaves(half, body))
  either_one(
    M.too_high(V.top_height(plan, x_axis, False{}, a, b, half, body, mc),
      S.higher(V.top_height(plan, x_axis, False{}, a, b, half, body, mc), V.top_height(plan, x_axis, True{}, a, b, half, body, mc)), limit),
    M.too_high(S.higher(V.top_height(plan, x_axis, False{}, a, b, half, body, ml), V.top_height(plan, x_axis, True{}, a, b, half, body, ml)),
      V.top_height(plan, x_axis, True{}, a, b, half, body, ml), limit),
    X.Step(plan, x_axis, True{}, a, b, half, body, mc, limit), X.Step(plan, x_axis, False{}, a, b, half, body, ml, limit),
    comes_exact(plan, x_axis, a, b, half, body, mc, limit, comes_first(plan, x_axis, a, b, half, body, f1), comes_second(plan, x_axis, a, b, half, body, f2), p1, q1,
      rooms4(half, body, comes(half, body), comes_on(half, body), f3), narrow4(half, body, g1)),
    leaves_exact(plan, x_axis, a, b, half, body, ml, limit, leaves_first(plan, x_axis, a, b, half, body, f3b), leaves_second(plan, x_axis, a, b, half, body, f4), p2, q2,
      rooms4(half, body, leaves(half, body), leaves_on(half, body, g3), N.two(Bool, Nat.is_le(1n+body, half), True{}, g2)),
      narrow4(half, body, g4)))
