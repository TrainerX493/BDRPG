import Base
import ../../highest-support-162/order.bend as O
import ../subject.bend as M
import ../statements.bend as L
import ./algebra.bend as G
import ./numbers.bend as N
import ./line.bend as I

# A body that is centered across a ramp covers the same part of it all the way. The highest
# point there is the tile's own height plus `raise`.

def lifted(half: Nat, +h: Nat, back: Nat, front: Nat, body: Nat) -> Nat:
  Nat.add(M.level(half, h), M.raise(h, back, front, body))

# A side at most `m` higher than `h` adds at most `body * m` over `e` steps, for e up to body.
def lift(+h: Nat, +x: Nat, +e: Nat, +body: Nat, +m: Nat, tall: L.AtMost(x, Nat.add(h, m)), near: L.AtMost(e, body)) ->
    L.AtMost(Nat.mul(x, e), Nat.add(Nat.mul(h, e), Nat.mul(body, m))):
  O.trans(Nat.mul(x, e), Nat.mul(Nat.add(h, m), e), Nat.add(Nat.mul(h, e), Nat.mul(body, m)),
    O.mul_left(x, Nat.add(h, m), e, tall),
    N.le_as(Nat.add(Nat.mul(h, e), Nat.mul(e, m)), Nat.add(Nat.mul(h, e), Nat.mul(body, m)),
      Nat.mul(Nat.add(h, m), e), Nat.add(Nat.mul(h, e), Nat.mul(body, m)),
      G.same_value([h, m, e], G.A{G.M{G.a(), G.c()}, G.M{G.c(), G.b()}}, G.M{G.A{G.a(), G.b()}, G.c()}, {==}), {==},
      O.add_left(Nat.mul(h, e), Nat.mul(e, m), Nat.mul(body, m), O.mul_left(e, body, m, near))))

def tall_back(+h: Nat, +back: Nat, +front: Nat) -> L.AtMost(back, Nat.add(h, Nat.max(Nat.sub(back, h), Nat.sub(front, h)))):
  O.trans(back, Nat.add(h, Nat.sub(back, h)), Nat.add(h, Nat.max(Nat.sub(back, h), Nat.sub(front, h))),
    N.refill(back, h), O.add_left(h, Nat.sub(back, h), Nat.max(Nat.sub(back, h), Nat.sub(front, h)),
      O.le_max_l(Nat.sub(back, h), Nat.sub(front, h))))

def tall_front(+h: Nat, +back: Nat, +front: Nat) -> L.AtMost(front, Nat.add(h, Nat.max(Nat.sub(back, h), Nat.sub(front, h)))):
  O.trans(front, Nat.add(h, Nat.sub(front, h)), Nat.add(h, Nat.max(Nat.sub(back, h), Nat.sub(front, h))),
    N.refill(front, h), O.add_left(h, Nat.sub(front, h), Nat.max(Nat.sub(back, h), Nat.sub(front, h)),
      O.le_max_r(Nat.sub(back, h), Nat.sub(front, h))))

# Behind the center, `r` steps short of it.
def high_back(+v: Nat, +r: Nat, +h: Nat, +back: Nat, +front: Nat, +body: Nat, near: L.AtMost(r, body)) ->
    L.AtMost(L.line(Nat.add(v, r), h, back, front, v), lifted(Nat.add(v, r), h, back, front, body)):
  +m = Nat.max(Nat.sub(back, h), Nat.sub(front, h))
  N.le_as(Nat.add(Nat.mul(h, Nat.add(Nat.add(v, r), v)), Nat.mul(back, r)),
    Nat.add(Nat.mul(h, Nat.add(Nat.add(v, r), v)), Nat.add(Nat.mul(h, r), Nat.mul(body, m))),
    L.line(Nat.add(v, r), h, back, front, v), lifted(Nat.add(v, r), h, back, front, body),
    Equal.sym(Nat, L.line(Nat.add(v, r), h, back, front, v),
      Nat.add(Nat.mul(h, Nat.add(Nat.add(v, r), v)), Nat.mul(back, r)), I.line_back(v, r, h, back, front)),
    G.same_value([h, v, r, body, m],
      G.A{G.M{G.a(), G.A{G.A{G.b(), G.c()}, G.b()}}, G.A{G.M{G.a(), G.c()}, G.M{G.d(), G.e()}}},
      G.A{G.M{G.a(), G.A{G.A{G.b(), G.c()}, G.A{G.b(), G.c()}}}, G.M{G.d(), G.e()}}, {==}),
    O.add_left(Nat.mul(h, Nat.add(Nat.add(v, r), v)), Nat.mul(back, r), Nat.add(Nat.mul(h, r), Nat.mul(body, m)),
      lift(h, back, r, body, m, tall_back(h, back, front), near)))

# In front of the center, `e` steps past it.
def high_front(+e: Nat, +k: Nat, +h: Nat, +back: Nat, +front: Nat, +body: Nat, near: L.AtMost(e, body)) ->
    L.AtMost(L.line(Nat.add(e, k), h, back, front, Nat.add(Nat.add(e, k), e)), lifted(Nat.add(e, k), h, back, front, body)):
  +m = Nat.max(Nat.sub(back, h), Nat.sub(front, h))
  N.le_as(Nat.add(Nat.mul(h, Nat.add(Nat.add(e, k), k)), Nat.mul(front, e)),
    Nat.add(Nat.mul(h, Nat.add(Nat.add(e, k), k)), Nat.add(Nat.mul(h, e), Nat.mul(body, m))),
    L.line(Nat.add(e, k), h, back, front, Nat.add(Nat.add(e, k), e)), lifted(Nat.add(e, k), h, back, front, body),
    Equal.sym(Nat, L.line(Nat.add(e, k), h, back, front, Nat.add(Nat.add(e, k), e)),
      Nat.add(Nat.mul(h, Nat.add(Nat.add(e, k), k)), Nat.mul(front, e)), I.line_front(e, k, h, back, front)),
    G.same_value([h, e, k, body, m],
      G.A{G.M{G.a(), G.A{G.A{G.b(), G.c()}, G.c()}}, G.A{G.M{G.a(), G.b()}, G.M{G.d(), G.e()}}},
      G.A{G.M{G.a(), G.A{G.A{G.b(), G.c()}, G.A{G.b(), G.c()}}}, G.M{G.d(), G.e()}}, {==}),
    O.add_left(Nat.mul(h, Nat.add(Nat.add(e, k), k)), Nat.mul(front, e), Nat.add(Nat.mul(h, e), Nat.mul(body, m)),
      lift(h, front, e, body, m, tall_front(h, back, front), near)))

def high.past.at(+half: Nat, +body: Nat, +h: Nat, +back: Nat, +front: Nat, +e: Nat,
    near: Pair(L.AtMost(e, body), L.AtMost(e, body)), fits: L.AtMost(body, half)) ->
    L.AtMost(L.line(half, h, back, front, Nat.add(half, e)), lifted(half, h, back, front, body)):
  (one, other) = near
  %N.gap(e, half, O.trans(e, body, half, one, fits)) :
    L.AtMost(L.line(_, h, back, front, Nat.add(_, e)), lifted(_, h, back, front, body))
  high_front(e, Nat.sub(half, e), h, back, front, body, other)

def high.past(+half: Nat, +body: Nat, +h: Nat, +back: Nat, +front: Nat, +v: Nat, +e: Nat,
    gap: Pair({Nat.add(half, e) == v : Nat}, {Nat.add(half, e) == v : Nat}), long: L.AtMost(v, Nat.add(half, body)),
    fits: L.AtMost(body, half)) ->
    L.AtMost(L.line(half, h, back, front, v), lifted(half, h, back, front, body)):
  (one, other) = gap
  %one : L.AtMost(L.line(half, h, back, front, _), lifted(half, h, back, front, body))
  high.past.at(half, body, h, back, front, e,
    N.two(Bool, Nat.is_le(e, body), True{},
      N.cancel(half, e, body, %Equal.sym(Nat, Nat.add(half, e), v, other) : L.AtMost(_, Nat.add(half, body))
        long)), fits)

def high.short(+half: Nat, +body: Nat, +h: Nat, +back: Nat, +front: Nat, +v: Nat, +r: Nat,
    gap: Pair({Nat.add(v, r) == half : Nat}, {Nat.add(v, r) == half : Nat}), short: L.AtMost(half, Nat.add(v, body))) ->
    L.AtMost(L.line(half, h, back, front, v), lifted(half, h, back, front, body)):
  (one, other) = gap
  %one : L.AtMost(L.line(_, h, back, front, v), lifted(_, h, back, front, body))
  high_back(v, r, h, back, front, body,
    N.cancel(v, r, body, %Equal.sym(Nat, Nat.add(v, r), half, other) : L.AtMost(_, Nat.add(v, body))
      short))

def high.on(+half: Nat, +body: Nat, +h: Nat, +back: Nat, +front: Nat, +v: Nat,
    c: Bool, e: {Nat.is_le(v, half) == c : Bool}, near: L.Near(v, half, body), fits: L.AtMost(body, half)) ->
    L.AtMost(L.line(half, h, back, front, v), lifted(half, h, back, front, body)):
  match c:
    case True{}:
      (_, short) = near
      high.short(half, body, h, back, front, v, Nat.sub(half, v), N.two(Nat, Nat.add(v, Nat.sub(half, v)), half, N.gap(v, half, e)), short)
    case False{}:
      (long, _) = near
      high.past(half, body, h, back, front, v, Nat.sub(v, half),
        N.two(Nat, Nat.add(half, Nat.sub(v, half)), v, N.gap(half, v, O.total(v, half, e))), long, fits)

def high(+half: Nat, +body: Nat, +h: Nat, +back: Nat, +front: Nat, +v: Nat, near: L.Near(v, half, body), fits: L.AtMost(body, half)) ->
    L.AtMost(L.line(half, h, back, front, v), lifted(half, h, back, front, body)):
  high.on(half, body, h, back, front, v, Nat.is_le(v, half), {==}, near, fits)

# ---------------- Some place under the body is that high ----------------

def Hit(-half: Nat, -body: Nat, -h: Nat, -back: Nat, -front: Nat, -y: Nat) -> Type:
  Exists(Nat, v => Pair(L.Near(v, half, body), {L.line(half, h, back, front, v) == y : Nat}))

def line_middle(+half: Nat, +h: Nat, +back: Nat, +front: Nat) -> {L.line(half, h, back, front, half) == M.level(half, h) : Nat}:
  %Equal.sym(Bool, Nat.is_le(half, half), True{}, O.refl(half)) :
    {Bool.pick(Nat, _, Nat.add(Nat.mul(h, Nat.add(half, half)), Nat.mul(back, Nat.sub(half, half))),
      Nat.add(Nat.mul(h, Nat.sub(Nat.add(Nat.add(half, half), half), half)), Nat.mul(front, Nat.sub(half, half)))) ==
      M.level(half, h) : Nat}
  %Equal.sym(Nat, Nat.sub(half, half), 0n, N.sub_self(half)) :
    {Nat.add(Nat.mul(h, Nat.add(half, half)), Nat.mul(back, _)) == M.level(half, h) : Nat}
  %Equal.sym(Nat, Nat.mul(back, 0n), 0n, G.mul_zero(back)) :
    {Nat.add(Nat.mul(h, Nat.add(half, half)), _) == M.level(half, h) : Nat}
  G.add_zero(Nat.mul(h, Nat.add(half, half)))

# The center, when neither side is higher.
def hit_middle(+half: Nat, +body: Nat, +h: Nat, +back: Nat, +front: Nat, +m: Nat, none: {m == 0n : Nat}) ->
    Hit(half, body, h, back, front, Nat.add(M.level(half, h), Nat.mul(body, m))):
  %Equal.sym(Nat, m, 0n, none) : Hit(half, body, h, back, front, Nat.add(M.level(half, h), Nat.mul(body, _)))
  %Equal.sym(Nat, Nat.mul(body, 0n), 0n, G.mul_zero(body)) : Hit(half, body, h, back, front, Nat.add(M.level(half, h), _))
  %Equal.sym(Nat, Nat.add(M.level(half, h), 0n), M.level(half, h), G.add_zero(M.level(half, h))) : Hit(half, body, h, back, front, _)
  (half, ((O.le_add(half, body), O.le_add(half, body)), line_middle(half, h, back, front)))

# The back edge of the body, `v` from the edge of the tile, with the floor `d` higher there.
def hit_back.at(+v: Nat, +body: Nat, +h: Nat, +d: Nat, +front: Nat) ->
    Hit(Nat.add(v, body), body, h, Nat.add(h, d), front, Nat.add(M.level(Nat.add(v, body), h), Nat.mul(body, d))):
  (v, ((O.trans(v, Nat.add(v, body), Nat.add(Nat.add(v, body), body), O.le_add(v, body), O.le_add(Nat.add(v, body), body)),
      O.refl(Nat.add(v, body))),
    Equal.trans(Nat, L.line(Nat.add(v, body), h, Nat.add(h, d), front, v),
      Nat.add(Nat.mul(h, Nat.add(Nat.add(v, body), v)), Nat.mul(Nat.add(h, d), body)),
      Nat.add(M.level(Nat.add(v, body), h), Nat.mul(body, d)),
      I.line_back(v, body, h, Nat.add(h, d), front),
      G.same_value([h, v, body, d],
        G.A{G.M{G.a(), G.A{G.A{G.b(), G.c()}, G.b()}}, G.M{G.A{G.a(), G.d()}, G.c()}},
        G.A{G.M{G.a(), G.A{G.A{G.b(), G.c()}, G.A{G.b(), G.c()}}}, G.M{G.c(), G.d()}}, {==}))))

def hit_front.at(+k: Nat, +body: Nat, +h: Nat, +back: Nat, +d: Nat) ->
    Hit(Nat.add(body, k), body, h, back, Nat.add(h, d), Nat.add(M.level(Nat.add(body, k), h), Nat.mul(body, d))):
  (Nat.add(Nat.add(body, k), body), ((O.refl(Nat.add(Nat.add(body, k), body)),
      O.trans(Nat.add(body, k), Nat.add(Nat.add(body, k), body), Nat.add(Nat.add(Nat.add(body, k), body), body),
        O.le_add(Nat.add(body, k), body), O.le_add(Nat.add(Nat.add(body, k), body), body))),
    Equal.trans(Nat, L.line(Nat.add(body, k), h, back, Nat.add(h, d), Nat.add(Nat.add(body, k), body)),
      Nat.add(Nat.mul(h, Nat.add(Nat.add(body, k), k)), Nat.mul(Nat.add(h, d), body)),
      Nat.add(M.level(Nat.add(body, k), h), Nat.mul(body, d)),
      I.line_front(body, k, h, back, Nat.add(h, d)),
      G.same_value([h, k, body, d],
        G.A{G.M{G.a(), G.A{G.A{G.c(), G.b()}, G.b()}}, G.M{G.A{G.a(), G.d()}, G.c()}},
        G.A{G.M{G.a(), G.A{G.A{G.c(), G.b()}, G.A{G.c(), G.b()}}}, G.M{G.c(), G.d()}}, {==}))))

def hit_back(+half: Nat, +body: Nat, +h: Nat, +back: Nat, +front: Nat, +m: Nat, +d: Nat, md: {m == d : Nat},
    dd: {d == Nat.sub(back, h) : Nat},
    side: Or({Nat.sub(back, h) == 0n : Nat}, {Nat.add(h, Nat.sub(back, h)) == back : Nat}), fits: L.AtMost(body, half)) ->
    Hit(half, body, h, back, front, Nat.add(M.level(half, h), Nat.mul(body, m))):
  match side:
    case Inl{none}:
      hit_middle(half, body, h, back, front, m,
        Equal.trans(Nat, m, d, 0n, md, Equal.trans(Nat, d, Nat.sub(back, h), 0n, dd, none)))
    case Inr{up}:
      %Equal.sym(Nat, m, Nat.sub(back, h), Equal.trans(Nat, m, d, Nat.sub(back, h), md, dd)) :
        Hit(half, body, h, back, front, Nat.add(M.level(half, h), Nat.mul(body, _)))
      %up : Hit(half, body, h, _, front, Nat.add(M.level(half, h), Nat.mul(body, Nat.sub(back, h))))
      %Equal.trans(Nat, Nat.add(Nat.sub(half, body), body), Nat.add(body, Nat.sub(half, body)), half,
          G.add_comm(Nat.sub(half, body), body), N.gap(body, half, fits)) :
        Hit(_, body, h, Nat.add(h, Nat.sub(back, h)), front, Nat.add(M.level(_, h), Nat.mul(body, Nat.sub(back, h))))
      hit_back.at(Nat.sub(half, body), body, h, Nat.sub(back, h), front)

def hit_front(+half: Nat, +body: Nat, +h: Nat, +back: Nat, +front: Nat, +m: Nat, +d: Nat, md: {m == d : Nat},
    dd: {d == Nat.sub(front, h) : Nat},
    side: Or({Nat.sub(front, h) == 0n : Nat}, {Nat.add(h, Nat.sub(front, h)) == front : Nat}), fits: L.AtMost(body, half)) ->
    Hit(half, body, h, back, front, Nat.add(M.level(half, h), Nat.mul(body, m))):
  match side:
    case Inl{none}:
      hit_middle(half, body, h, back, front, m,
        Equal.trans(Nat, m, d, 0n, md, Equal.trans(Nat, d, Nat.sub(front, h), 0n, dd, none)))
    case Inr{up}:
      %Equal.sym(Nat, m, Nat.sub(front, h), Equal.trans(Nat, m, d, Nat.sub(front, h), md, dd)) :
        Hit(half, body, h, back, front, Nat.add(M.level(half, h), Nat.mul(body, _)))
      %up : Hit(half, body, h, back, _, Nat.add(M.level(half, h), Nat.mul(body, Nat.sub(front, h))))
      %N.gap(body, half, fits) :
        Hit(_, body, h, back, Nat.add(h, Nat.sub(front, h)), Nat.add(M.level(_, h), Nat.mul(body, Nat.sub(front, h))))
      hit_front.at(Nat.sub(half, body), body, h, back, Nat.sub(front, h))

def hit.on(+half: Nat, +body: Nat, +h: Nat, +back: Nat, +front: Nat, +m: Nat,
    pick: Or({m == Nat.sub(back, h) : Nat}, {m == Nat.sub(front, h) : Nat}), fits: L.AtMost(body, half)) ->
    Hit(half, body, h, back, front, Nat.add(M.level(half, h), Nat.mul(body, m))):
  match pick:
    case Inl{e}:
      hit_back(half, body, h, back, front, m, Nat.sub(back, h), e, {==}, N.rest_or_none(back, h), fits)
    case Inr{e}:
      hit_front(half, body, h, back, front, m, Nat.sub(front, h), e, {==}, N.rest_or_none(front, h), fits)

def hit(+half: Nat, +body: Nat, +h: Nat, +back: Nat, +front: Nat, fits: L.AtMost(body, half)) ->
    Hit(half, body, h, back, front, lifted(half, h, back, front, body)):
  hit.on(half, body, h, back, front, Nat.max(Nat.sub(back, h), Nat.sub(front, h)),
    O.max_pick(Nat.sub(back, h), Nat.sub(front, h)), fits)
