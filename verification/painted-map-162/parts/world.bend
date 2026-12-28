import Base
import ../../highest-support-162/order.bend as O
import ../statements.bend as L
import ./algebra.bend as G
import ./numbers.bend as N
import ./logic.bend as B

# Which tiles are under the body, and where on them. `m` is how far the body's center is from
# the back edge of the first tile.

def too_wide(+half: Nat, +body: Nat, fits: L.AtMost(1n+body, half), wide: L.AtMost(half, body)) -> Empty:
  N.not_less(body, O.trans(1n+body, half, body, fits, wide))

# A place on tile t that reaches the center line of tile a isn't on an earlier tile.
def not_before(+a: Nat, +t: Nat, +u: Nat, +half: Nat, +body: Nat, on: L.AtMost(u, Nat.add(half, half)),
    near: L.AtMost(Nat.add(Nat.mul(a, Nat.add(half, half)), half), Nat.add(Nat.add(Nat.mul(t, Nat.add(half, half)), u), body)),
    less: L.AtMost(1n+t, a)) -> L.AtMost(half, body):
  +w = Nat.add(half, half)
  +tw = Nat.mul(t, w)
  N.cancel(Nat.add(tw, w), half, body,
    O.trans(Nat.add(Nat.add(tw, w), half), Nat.add(Nat.mul(a, w), half), Nat.add(Nat.add(tw, w), body),
      N.le_as(Nat.add(half, Nat.add(w, tw)), Nat.add(half, Nat.mul(a, w)), Nat.add(Nat.add(tw, w), half), Nat.add(Nat.mul(a, w), half),
        G.same_value([half, tw], G.A{G.a(), G.A{G.A{G.a(), G.a()}, G.b()}}, G.A{G.A{G.b(), G.A{G.a(), G.a()}}, G.a()}, {==}),
        G.add_comm(half, Nat.mul(a, w)),
        O.add_left(half, Nat.add(w, tw), Nat.mul(a, w), O.mul_left(1n+t, a, w, less))),
      O.trans(Nat.add(Nat.mul(a, w), half), Nat.add(Nat.add(tw, u), body), Nat.add(Nat.add(tw, w), body), near,
        N.add_both(Nat.add(tw, u), Nat.add(tw, w), body, body, O.add_left(tw, u, w, on), O.refl(body)))))

# And not on a later one.
def not_after(+a: Nat, +t: Nat, +u: Nat, +half: Nat, +body: Nat,
    near: L.AtMost(Nat.add(Nat.mul(t, Nat.add(half, half)), u), Nat.add(Nat.add(Nat.mul(a, Nat.add(half, half)), half), body)),
    more: L.AtMost(1n+a, t)) -> L.AtMost(half, body):
  +w = Nat.add(half, half)
  +aw = Nat.mul(a, w)
  N.cancel(Nat.add(aw, half), half, body,
    O.trans(Nat.add(Nat.add(aw, half), half), Nat.mul(t, w), Nat.add(Nat.add(aw, half), body),
      N.le_as(Nat.add(w, aw), Nat.mul(t, w), Nat.add(Nat.add(aw, half), half), Nat.mul(t, w),
        G.same_value([half, aw], G.A{G.A{G.a(), G.a()}, G.b()}, G.A{G.A{G.b(), G.a()}, G.a()}, {==}), {==},
        O.mul_left(1n+a, t, w, more)),
      O.trans(Nat.mul(t, w), Nat.add(Nat.mul(t, w), u), Nat.add(Nat.add(aw, half), body), O.le_add(Nat.mul(t, w), u), near)))

def not_before.or(+a: Nat, +t: Nat, +u: Nat, +half: Nat, +body: Nat, on: L.AtMost(u, Nat.add(half, half)),
    near: L.AtMost(Nat.add(Nat.mul(a, Nat.add(half, half)), half), Nat.add(Nat.add(Nat.mul(t, Nat.add(half, half)), u), body)),
    fits: L.AtMost(1n+body, half), c: Or(B.Yes(Nat.is_le(a, t)), B.No(Nat.is_le(a, t)))) -> L.AtMost(a, t):
  match c:
    case Inl{yes}:
      yes
    case Inr{no}:
      Empty.absurd(L.AtMost(a, t), too_wide(half, body, fits, not_before(a, t, u, half, body, on, near, N.above(a, t, no))))

def from(+a: Nat, +t: Nat, +u: Nat, +half: Nat, +body: Nat, on: L.AtMost(u, Nat.add(half, half)),
    near: L.AtMost(Nat.add(Nat.mul(a, Nat.add(half, half)), half), Nat.add(Nat.add(Nat.mul(t, Nat.add(half, half)), u), body)),
    fits: L.AtMost(1n+body, half)) -> L.AtMost(a, t):
  not_before.or(a, t, u, half, body, on, near, fits, B.either(Nat.is_le(a, t)))

def not_after.or(+a: Nat, +t: Nat, +u: Nat, +half: Nat, +body: Nat,
    near: L.AtMost(Nat.add(Nat.mul(t, Nat.add(half, half)), u), Nat.add(Nat.add(Nat.mul(a, Nat.add(half, half)), half), body)),
    fits: L.AtMost(1n+body, half), c: Or(B.Yes(Nat.is_le(t, a)), B.No(Nat.is_le(t, a)))) -> L.AtMost(t, a):
  match c:
    case Inl{yes}:
      yes
    case Inr{no}:
      Empty.absurd(L.AtMost(t, a), too_wide(half, body, fits, not_after(a, t, u, half, body, near, N.above(t, a, no))))

def upto(+a: Nat, +t: Nat, +u: Nat, +half: Nat, +body: Nat,
    near: L.AtMost(Nat.add(Nat.mul(t, Nat.add(half, half)), u), Nat.add(Nat.add(Nat.mul(a, Nat.add(half, half)), half), body)),
    fits: L.AtMost(1n+body, half)) -> L.AtMost(t, a):
  not_after.or(a, t, u, half, body, near, fits, B.either(Nat.is_le(t, a)))

# Takes the same start away from both sides of `Near`.
def near_cancel(+k: Nat, +u: Nat, +m: Nat, +body: Nat, near: L.Near(Nat.add(k, u), Nat.add(k, m), body)) -> L.Near(u, m, body):
  (one, other) = near
  (N.cancel(k, u, Nat.add(m, body), %G.add_assoc(k, m, body) : L.AtMost(Nat.add(k, u), _)
      one),
    N.cancel(k, m, Nat.add(u, body), %G.add_assoc(k, u, body) : L.AtMost(Nat.add(k, m), _)
      other))

def near_add(+k: Nat, +u: Nat, +m: Nat, +body: Nat, near: L.Near(u, m, body)) -> L.Near(Nat.add(k, u), Nat.add(k, m), body):
  (one, other) = near
  (%Equal.sym(Nat, Nat.add(Nat.add(k, m), body), Nat.add(k, Nat.add(m, body)), G.add_assoc(k, m, body)) : L.AtMost(Nat.add(k, u), _)
      O.add_left(k, u, Nat.add(m, body), one),
    %Equal.sym(Nat, Nat.add(Nat.add(k, u), body), Nat.add(k, Nat.add(u, body)), G.add_assoc(k, u, body)) : L.AtMost(Nat.add(k, m), _)
      O.add_left(k, m, Nat.add(u, body), other))

# ---------------- Across the way ----------------

def Pair2(-a: Nat, -b: Nat, -c: Nat, -d: Nat) -> Type:
  Pair(Pair(L.AtMost(a, b), L.AtMost(a, b)), Pair(L.AtMost(c, d), L.AtMost(c, d)))

def near_two(-a: Nat, -b: Nat, -body: Nat, near: L.Near(a, b, body)) -> Pair2(a, Nat.add(b, body), b, Nat.add(a, body)):
  (one, other) = near
  (N.two(Bool, Nat.is_le(a, Nat.add(b, body)), True{}, one), N.two(Bool, Nat.is_le(b, Nat.add(a, body)), True{}, other))

def same_row.at(+b: Nat, +t: Nat, +v: Nat, +half: Nat, +body: Nat, on: L.AtMost(v, Nat.add(half, half)),
    near: Pair2(Nat.add(Nat.mul(t, Nat.add(half, half)), v), Nat.add(Nat.add(Nat.mul(b, Nat.add(half, half)), half), body),
      Nat.add(Nat.mul(b, Nat.add(half, half)), half), Nat.add(Nat.add(Nat.mul(t, Nat.add(half, half)), v), body)),
    fits: Pair(L.AtMost(1n+body, half), L.AtMost(1n+body, half))) ->
    Pair({t == b : Nat}, L.Near(Nat.add(Nat.mul(t, Nat.add(half, half)), v), Nat.add(Nat.mul(b, Nat.add(half, half)), half), body)):
  ((one, one2), (other, other2)) = near
  (fits1, fits2) = fits
  (O.antisym(t, b, upto(b, t, v, half, body, one, fits1), from(b, t, v, half, body, on, other, fits2)), (one2, other2))

def same_row.end(+b: Nat, +t: Nat, +v: Nat, +half: Nat, +body: Nat, same: Pair({t == b : Nat}, {t == b : Nat}),
    near: L.Near(Nat.add(Nat.mul(t, Nat.add(half, half)), v), Nat.add(Nat.mul(b, Nat.add(half, half)), half), body)) ->
    Pair({t == b : Nat}, L.Near(v, half, body)):
  (one, other) = same
  (one, near_cancel(Nat.mul(b, Nat.add(half, half)), v, half, body,
    %other : L.Near(Nat.add(Nat.mul(_, Nat.add(half, half)), v), Nat.add(Nat.mul(b, Nat.add(half, half)), half), body)
      near))

def same_row.on(+b: Nat, +t: Nat, +v: Nat, +half: Nat, +body: Nat,
    found: Pair({t == b : Nat}, L.Near(Nat.add(Nat.mul(t, Nat.add(half, half)), v), Nat.add(Nat.mul(b, Nat.add(half, half)), half), body))) ->
    Pair({t == b : Nat}, L.Near(v, half, body)):
  (same, near) = found
  same_row.end(b, t, v, half, body, N.two(Nat, t, b, same), near)

# The tile is in the row of the walk, and the place is within reach of its center line.
def same_row(+b: Nat, +t: Nat, +v: Nat, +half: Nat, +body: Nat, on: L.AtMost(v, Nat.add(half, half)),
    near: L.Near(Nat.add(Nat.mul(t, Nat.add(half, half)), v), Nat.add(Nat.mul(b, Nat.add(half, half)), half), body),
    fits: Pair(L.AtMost(1n+body, half), L.AtMost(1n+body, half))) -> Pair({t == b : Nat}, L.Near(v, half, body)):
  same_row.on(b, t, v, half, body, same_row.at(b, t, v, half, body, on,
    near_two(Nat.add(Nat.mul(t, Nat.add(half, half)), v), Nat.add(Nat.mul(b, Nat.add(half, half)), half), body, near), fits))

# ---------------- Along the way ----------------

# The two tiles of the way: the first starts at 0 and the second a whole tile later.
def Spots(-a: Nat, -t: Nat, -u: Nat, -m: Nat, -half: Nat, -body: Nat) -> Type:
  Or(Pair({t == a : Nat}, L.Near(u, m, body)), Pair({t == 1n+a : Nat}, L.Near(Nat.add(Nat.add(half, half), u), m, body)))

def first_spot(+a: Nat, +t: Nat, +u: Nat, +m: Nat, +half: Nat, +body: Nat, same: Pair({t == a : Nat}, {t == a : Nat}),
    near: L.Near(Nat.add(Nat.mul(t, Nat.add(half, half)), u), Nat.add(Nat.mul(a, Nat.add(half, half)), m), body)) -> Spots(a, t, u, m, half, body):
  (one, other) = same
  Inl{(one, near_cancel(Nat.mul(a, Nat.add(half, half)), u, m, body,
    %other : L.Near(Nat.add(Nat.mul(_, Nat.add(half, half)), u), Nat.add(Nat.mul(a, Nat.add(half, half)), m), body)
      near))}

def second_spot(+a: Nat, +t: Nat, +u: Nat, +m: Nat, +half: Nat, +body: Nat, same: Pair({t == 1n+a : Nat}, {t == 1n+a : Nat}),
    near: L.Near(Nat.add(Nat.mul(t, Nat.add(half, half)), u), Nat.add(Nat.mul(a, Nat.add(half, half)), m), body)) -> Spots(a, t, u, m, half, body):
  (one, other) = same
  +w = Nat.add(half, half)
  Inr{(one, near_cancel(Nat.mul(a, w), Nat.add(w, u), m, body,
    %G.same_value([w, Nat.mul(a, w), u], G.A{G.A{G.a(), G.b()}, G.c()}, G.A{G.b(), G.A{G.a(), G.c()}}, {==}) :
      L.Near(_, Nat.add(Nat.mul(a, w), m), body)
    %other : L.Near(Nat.add(Nat.mul(_, w), u), Nat.add(Nat.mul(a, w), m), body)
      near))}

def spots.on(+a: Nat, +t: Nat, +u: Nat, +m: Nat, +half: Nat, +body: Nat, low: L.AtMost(a, t), high: L.AtMost(t, 1n+a),
    c: Or(B.Yes(Nat.is_le(t, a)), B.No(Nat.is_le(t, a))),
    near: L.Near(Nat.add(Nat.mul(t, Nat.add(half, half)), u), Nat.add(Nat.mul(a, Nat.add(half, half)), m), body)) -> Spots(a, t, u, m, half, body):
  match c:
    case Inl{yes}:
      first_spot(a, t, u, m, half, body, N.two(Nat, t, a, O.antisym(t, a, yes, low)), near)
    case Inr{no}:
      second_spot(a, t, u, m, half, body, N.two(Nat, t, 1n+a, O.antisym(t, 1n+a, high, N.above(t, a, no))), near)

def spots.at(+a: Nat, +t: Nat, +u: Nat, +m: Nat, +half: Nat, +body: Nat, on: L.AtMost(u, Nat.add(half, half)),
    near: Pair2(Nat.add(Nat.mul(t, Nat.add(half, half)), u), Nat.add(Nat.add(Nat.mul(a, Nat.add(half, half)), m), body),
      Nat.add(Nat.mul(a, Nat.add(half, half)), m), Nat.add(Nat.add(Nat.mul(t, Nat.add(half, half)), u), body)),
    long: L.AtMost(half, m), short: L.AtMost(m, Nat.add(half, Nat.add(half, half))),
    fits: Pair(L.AtMost(1n+body, half), L.AtMost(1n+body, half))) -> Spots(a, t, u, m, half, body):
  ((one, one2), (other, other2)) = near
  (fits1, fits2) = fits
  +w = Nat.add(half, half)
  +aw = Nat.mul(a, w)
  spots.on(a, t, u, m, half, body,
    from(a, t, u, half, body, on, O.trans(Nat.add(aw, half), Nat.add(aw, m), Nat.add(Nat.add(Nat.mul(t, w), u), body), O.add_left(aw, half, m, long), other), fits1),
    upto(1n+a, t, u, half, body,
      O.trans(Nat.add(Nat.mul(t, w), u), Nat.add(Nat.add(aw, m), body), Nat.add(Nat.add(Nat.add(w, aw), half), body), one,
        N.add_both(Nat.add(aw, m), Nat.add(Nat.add(w, aw), half), body, body,
          N.le_as(Nat.add(aw, m), Nat.add(aw, Nat.add(half, w)), Nat.add(aw, m), Nat.add(Nat.add(w, aw), half), {==},
            G.same_value([aw, half, w], G.A{G.a(), G.A{G.b(), G.c()}}, G.A{G.A{G.c(), G.a()}, G.b()}, {==}),
            O.add_left(aw, m, Nat.add(half, w), short)), O.refl(body))), fits2),
    B.either(Nat.is_le(t, a)), (one2, other2))

def spots(+a: Nat, +t: Nat, +u: Nat, +m: Nat, +half: Nat, +body: Nat, on: L.AtMost(u, Nat.add(half, half)),
    near: L.Near(Nat.add(Nat.mul(t, Nat.add(half, half)), u), Nat.add(Nat.mul(a, Nat.add(half, half)), m), body),
    long: L.AtMost(half, m), short: L.AtMost(m, Nat.add(half, Nat.add(half, half))),
    fits: Pair(L.AtMost(1n+body, half), L.AtMost(1n+body, half))) -> Spots(a, t, u, m, half, body):
  spots.at(a, t, u, m, half, body, on,
    near_two(Nat.add(Nat.mul(t, Nat.add(half, half)), u), Nat.add(Nat.mul(a, Nat.add(half, half)), m), body, near), long, short, fits)

# ---------------- Near the center, or on the stretch from the back edge ----------------

def Stretch(-q: Nat, -m: Nat, -body: Nat) -> Type:
  Pair(L.AtMost(Nat.sub(m, body), q), L.AtMost(q, Nat.add(Nat.sub(m, body), Nat.add(body, body))))

def stretch.on(+q: Nat, +back: Nat, +body: Nat, near: L.Near(q, Nat.add(body, back), body)) ->
    Pair(L.AtMost(back, q), L.AtMost(q, Nat.add(back, Nat.add(body, body)))):
  (one, other) = near
  (N.cancel(body, back, q, %G.add_comm(q, body) : L.AtMost(Nat.add(body, back), _)
      other),
    %G.same_value([body, back], G.A{G.A{G.a(), G.b()}, G.a()}, G.A{G.b(), G.A{G.a(), G.a()}}, {==}) : L.AtMost(q, _)
      one)

def stretch(+q: Nat, +m: Nat, +body: Nat, wide: L.AtMost(body, m), near: L.Near(q, m, body)) -> Stretch(q, m, body):
  stretch.on(q, Nat.sub(m, body), body, %Equal.sym(Nat, Nat.add(body, Nat.sub(m, body)), m, N.gap(body, m, wide)) : L.Near(q, _, body)
    near)

def unstretch.on(+q: Nat, +back: Nat, +body: Nat, on: Pair(L.AtMost(back, q), L.AtMost(q, Nat.add(back, Nat.add(body, body))))) ->
    L.Near(q, Nat.add(body, back), body):
  (one, other) = on
  (%G.same_value([body, back], G.A{G.b(), G.A{G.a(), G.a()}}, G.A{G.A{G.a(), G.b()}, G.a()}, {==}) : L.AtMost(q, _)
      other,
    %G.add_comm(body, q) : L.AtMost(Nat.add(body, back), _)
      O.add_left(body, back, q, one))

def unstretch(+q: Nat, +m: Nat, +body: Nat, wide: L.AtMost(body, m), on: Stretch(q, m, body)) -> L.Near(q, m, body):
  %N.gap(body, m, wide) : L.Near(q, _, body)
  unstretch.on(q, Nat.sub(m, body), body, on)

# The body is narrower than the tile it's centered on.
def across_on(+v: Nat, +half: Nat, +body: Nat, near: L.Near(v, half, body), fits: L.AtMost(body, half)) -> L.AtMost(v, Nat.add(half, half)):
  (one, _) = near
  O.trans(v, Nat.add(half, body), Nat.add(half, half), one, O.add_left(half, body, half, fits))
