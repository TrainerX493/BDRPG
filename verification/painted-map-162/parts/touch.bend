import Base
import ../../highest-support-162/order.bend as O
import ../statements.bend as L
import ./algebra.bend as G
import ./numbers.bend as N
import ./logic.bend as B
import ./under.bend as U
import ./way.bend as V

# ---------------- Where the body comes to a tile, and where it leaves one ----------------

# Steps past the center of the first tile.
def comes(+half: Nat, +body: Nat) -> Nat:
  Nat.sub(half, body)

def leaves(+half: Nat, +body: Nat) -> Nat:
  Nat.add(half, body)

def meet(second: Bool, +half: Nat, +body: Nat) -> Nat:
  Bool.pick(Nat, second, comes(half, body), leaves(half, body))

# The body is narrower than a tile.
def Fit(+half: Nat, +body: Nat) -> Type:
  L.AtMost(1n+body, half)

def comes_far(+half: Nat, +body: Nat, +r: Nat, gap: {Nat.add(body, r) == half : Nat}) -> {Nat.add(Nat.add(half, r), body) == Nat.add(half, half) : Nat}:
  %gap : {Nat.add(Nat.add(half, r), body) == Nat.add(half, _) : Nat}
  G.same_value([half, body, r], G.A{G.A{G.a(), G.c()}, G.b()}, G.A{G.a(), G.A{G.b(), G.c()}}, {==})

def far(+half: Nat, +body: Nat, fits: Fit(half, body)) -> {Nat.add(Nat.add(half, comes(half, body)), body) == Nat.add(half, half) : Nat}:
  comes_far(half, body, Nat.sub(half, body), N.gap(body, half, V.narrow(half, body, fits)))

# ---------------- Where the body only touches a tile of the way ----------------

def take(k: Nat, -a: Nat, -b: Nat, e: {Nat.add(k, a) == Nat.add(k, b) : Nat}) -> {a == b : Nat}:
  match k:
    case 0n:
      e
    case 1n+p:
      take(p, a, b, N.down_one(Nat.add(p, a), Nat.add(p, b), e))

def nothing_left(+half: Nat, +body: Nat, +k: Nat, none: L.AtMost(Nat.add(half, k), 0n), fits: Fit(half, body)) -> Empty:
  O.false_not_true(O.trans(1n+body, Nat.add(half, k), 0n, O.trans(1n+body, half, Nat.add(half, k), fits, O.le_add(half, k)), none))

# Half a tile is less than a whole one and more.
def too_far(+half: Nat, +body: Nat, wide: L.AtMost(Nat.add(Nat.add(half, half), body), half), fits: Fit(half, body)) -> Empty:
  nothing_left(half, body, body, N.cancel(half, Nat.add(half, body), 0n,
    N.le_as(Nat.add(Nat.add(half, half), body), half, Nat.add(half, Nat.add(half, body)), Nat.add(half, 0n),
      G.add_assoc(half, half, body), Equal.sym(Nat, Nat.add(half, 0n), half, G.add_zero(half)), wide)), fits)

def front_second.on(+half: Nat, +body: Nat, +g: Nat, e: {Nat.add(body, g) == half : Nat}) -> {g == Nat.sub(half, body) : Nat}:
  %e : {g == Nat.sub(_, body) : Nat}
  Equal.sym(Nat, Nat.sub(Nat.add(body, g), body), g, O.add_sub(body, g))

# Along the way, the front edge at the start of the second tile.
def front_second(+aw: Nat, +half: Nat, +body: Nat, +g: Nat,
    e: {Nat.add(Nat.add(aw, Nat.add(half, g)), body) == Nat.add(Nat.add(half, half), aw) : Nat}) -> {g == comes(half, body) : Nat}:
  front_second.on(half, body, g, take(Nat.add(aw, half), Nat.add(body, g), half,
    Equal.trans(Nat, Nat.add(Nat.add(aw, half), Nat.add(body, g)), Nat.add(Nat.add(aw, Nat.add(half, g)), body), Nat.add(Nat.add(aw, half), half),
      G.same_value([aw, half, body, g], G.A{G.A{G.a(), G.b()}, G.A{G.c(), G.d()}}, G.A{G.A{G.a(), G.A{G.b(), G.d()}}, G.c()}, {==}),
      Equal.trans(Nat, Nat.add(Nat.add(aw, Nat.add(half, g)), body), Nat.add(Nat.add(half, half), aw), Nat.add(Nat.add(aw, half), half), e,
        G.same_value([aw, half], G.A{G.A{G.b(), G.b()}, G.a()}, G.A{G.A{G.a(), G.b()}, G.b()}, {==})))))

# The back edge at the end of the second tile: too far.
def back_second(+aw: Nat, +half: Nat, +body: Nat, +g: Nat, on: L.AtMost(g, Nat.add(half, half)), fits: Fit(half, body),
    e: {Nat.add(aw, Nat.add(half, g)) == Nat.add(Nat.add(Nat.add(Nat.add(half, half), aw), Nat.add(half, half)), body) : Nat}) -> Empty:
  +w = Nat.add(half, half)
  too_far(half, body, N.cancel(Nat.add(aw, w), Nat.add(w, body), half,
    N.le_as(Nat.add(Nat.add(Nat.add(w, aw), w), body), Nat.add(aw, Nat.add(half, w)), Nat.add(Nat.add(aw, w), Nat.add(w, body)), Nat.add(Nat.add(aw, w), half),
      G.same_value([aw, w, body], G.A{G.A{G.A{G.b(), G.a()}, G.b()}, G.c()}, G.A{G.A{G.a(), G.b()}, G.A{G.b(), G.c()}}, {==}),
      G.same_value([aw, w, half], G.A{G.a(), G.A{G.c(), G.b()}}, G.A{G.A{G.a(), G.b()}, G.c()}, {==}),
      %e : L.AtMost(_, Nat.add(aw, Nat.add(half, w)))
        O.add_left(aw, Nat.add(half, g), Nat.add(half, w), O.add_left(half, g, w, on)))), fits)

# The front edge at the start of the first tile: too far back.
def front_first(+aw: Nat, +half: Nat, +body: Nat, +g: Nat, fits: Fit(half, body),
    e: {Nat.add(Nat.add(aw, Nat.add(half, g)), body) == aw : Nat}) -> Empty:
  nothing_left(half, body, Nat.add(g, body), N.same_le(Nat.add(half, Nat.add(g, body)), 0n, take(aw, Nat.add(half, Nat.add(g, body)), 0n,
    Equal.trans(Nat, Nat.add(aw, Nat.add(half, Nat.add(g, body))), Nat.add(Nat.add(aw, Nat.add(half, g)), body), Nat.add(aw, 0n),
      G.same_value([aw, half, g, body], G.A{G.a(), G.A{G.b(), G.A{G.c(), G.d()}}}, G.A{G.A{G.a(), G.A{G.b(), G.c()}}, G.d()}, {==}),
      Equal.trans(Nat, Nat.add(Nat.add(aw, Nat.add(half, g)), body), aw, Nat.add(aw, 0n), e, Equal.sym(Nat, Nat.add(aw, 0n), aw, G.add_zero(aw)))))), fits)

# The back edge at the end of the first tile.
def back_first(+aw: Nat, +half: Nat, +body: Nat, +g: Nat,
    e: {Nat.add(aw, Nat.add(half, g)) == Nat.add(Nat.add(aw, Nat.add(half, half)), body) : Nat}) -> {g == leaves(half, body) : Nat}:
  take(Nat.add(aw, half), g, Nat.add(half, body),
    Equal.trans(Nat, Nat.add(Nat.add(aw, half), g), Nat.add(aw, Nat.add(half, g)), Nat.add(Nat.add(aw, half), Nat.add(half, body)), G.add_assoc(aw, half, g),
      Equal.trans(Nat, Nat.add(aw, Nat.add(half, g)), Nat.add(Nat.add(aw, Nat.add(half, half)), body), Nat.add(Nat.add(aw, half), Nat.add(half, body)), e,
        G.same_value([aw, half, body], G.A{G.A{G.a(), G.A{G.b(), G.b()}}, G.c()}, G.A{G.A{G.a(), G.b()}, G.A{G.b(), G.c()}}, {==}))))

# Across the way the body never reaches an edge of the tile.
def side_low(+bw: Nat, +half: Nat, +body: Nat, fits: Fit(half, body), e: {Nat.add(Nat.add(bw, half), body) == bw : Nat}) -> Empty:
  nothing_left(half, body, body, N.same_le(Nat.add(half, body), 0n, take(bw, Nat.add(half, body), 0n,
    Equal.trans(Nat, Nat.add(bw, Nat.add(half, body)), Nat.add(Nat.add(bw, half), body), Nat.add(bw, 0n), Equal.sym(Nat, Nat.add(Nat.add(bw, half), body), Nat.add(bw, Nat.add(half, body)), G.add_assoc(bw, half, body)),
      Equal.trans(Nat, Nat.add(Nat.add(bw, half), body), bw, Nat.add(bw, 0n), e, Equal.sym(Nat, Nat.add(bw, 0n), bw, G.add_zero(bw)))))), fits)

def side_high(+bw: Nat, +half: Nat, +body: Nat, fits: Fit(half, body), e: {Nat.add(bw, half) == Nat.add(Nat.add(bw, Nat.add(half, half)), body) : Nat}) -> Empty:
  +w = Nat.add(half, half)
  too_far(half, body, N.same_le(Nat.add(w, body), half, take(bw, Nat.add(w, body), half,
    Equal.trans(Nat, Nat.add(bw, Nat.add(w, body)), Nat.add(Nat.add(bw, w), body), Nat.add(bw, half),
      Equal.sym(Nat, Nat.add(Nat.add(bw, w), body), Nat.add(bw, Nat.add(w, body)), G.add_assoc(bw, w, body)),
      Equal.sym(Nat, Nat.add(bw, half), Nat.add(Nat.add(bw, w), body), e)))), fits)

# ---------------- In the words of the law ----------------

def One(-a: Bool, -b: Bool, -c: Bool, -d: Bool) -> Type:
  Or(B.Yes(a), Or(B.Yes(b), Or(B.Yes(c), B.Yes(d))))

def one_of(a: Bool, b: Bool, c: Bool, d: Bool, some: B.Yes(a || b || c || d)) -> One(a, b, c, d):
  match a b c d:
    case True{} _ _ _:
      Inl{{==}}
    case False{} True{} _ _:
      Inr{Inl{{==}}}
    case False{} False{} True{} _:
      Inr{Inr{Inl{{==}}}}
    case False{} False{} False{} True{}:
      Inr{Inr{Inr{{==}}}}
    case False{} False{} False{} False{}:
      Empty.absurd(One(False{}, False{}, False{}, False{}), O.false_not_true(some))

# The four edges of a tile that starts at `aw` along the way and at `bw` across it.
def ends(second: Bool, +aw: Nat, +half: Nat) -> Nat:
  Bool.pick(Nat, second, Nat.add(Nat.add(half, half), aw), aw)

def along(second: Bool, +aw: Nat, +half: Nat, +body: Nat, +g: Nat, on: L.AtMost(g, Nat.add(half, half)), fits: Fit(half, body),
    some: Or(B.Yes(Nat.is_eq(Nat.add(Nat.add(aw, Nat.add(half, g)), body), ends(second, aw, half))),
      B.Yes(Nat.is_eq(Nat.add(aw, Nat.add(half, g)), Nat.add(Nat.add(ends(second, aw, half), Nat.add(half, half)), body))))) ->
    {g == meet(second, half, body) : Nat}:
  match second some:
    case True{} Inl{e}:
      front_second(aw, half, body, g, N.eq_same(Nat.add(Nat.add(aw, Nat.add(half, g)), body), Nat.add(Nat.add(half, half), aw), e))
    case True{} Inr{e}:
      Empty.absurd({g == comes(half, body) : Nat}, back_second(aw, half, body, g, on, fits,
        N.eq_same(Nat.add(aw, Nat.add(half, g)), Nat.add(Nat.add(Nat.add(Nat.add(half, half), aw), Nat.add(half, half)), body), e)))
    case False{} Inl{e}:
      Empty.absurd({g == leaves(half, body) : Nat}, front_first(aw, half, body, g, fits, N.eq_same(Nat.add(Nat.add(aw, Nat.add(half, g)), body), aw, e)))
    case False{} Inr{e}:
      back_first(aw, half, body, g, N.eq_same(Nat.add(aw, Nat.add(half, g)), Nat.add(Nat.add(aw, Nat.add(half, half)), body), e))

def across(+bw: Nat, +half: Nat, +body: Nat, fits: Fit(half, body),
    some: Or(B.Yes(Nat.is_eq(Nat.add(Nat.add(bw, half), body), bw)), B.Yes(Nat.is_eq(Nat.add(bw, half), Nat.add(Nat.add(bw, Nat.add(half, half)), body))))) -> Empty:
  match some:
    case Inl{e}:
      side_low(bw, half, body, fits, N.eq_same(Nat.add(Nat.add(bw, half), body), bw, e))
    case Inr{e}:
      side_high(bw, half, body, fits, N.eq_same(Nat.add(bw, half), Nat.add(Nat.add(bw, Nat.add(half, half)), body), e))

def along_first(second: Bool, +aw: Nat, +bw: Nat, +half: Nat, +body: Nat, +g: Nat, on: L.AtMost(g, Nat.add(half, half)), fits: Fit(half, body),
    some: One(Nat.is_eq(Nat.add(Nat.add(aw, Nat.add(half, g)), body), ends(second, aw, half)),
      Nat.is_eq(Nat.add(aw, Nat.add(half, g)), Nat.add(Nat.add(ends(second, aw, half), Nat.add(half, half)), body)),
      Nat.is_eq(Nat.add(Nat.add(bw, half), body), bw), Nat.is_eq(Nat.add(bw, half), Nat.add(Nat.add(bw, Nat.add(half, half)), body)))) ->
    {g == meet(second, half, body) : Nat}:
  match some:
    case Inl{e}:
      along(second, aw, half, body, g, on, fits, Inl{e})
    case Inr{Inl{e}}:
      along(second, aw, half, body, g, on, fits, Inr{e})
    case Inr{Inr{e}}:
      Empty.absurd({g == meet(second, half, body) : Nat}, across(bw, half, body, fits, e))

def across_first(second: Bool, +aw: Nat, +bw: Nat, +half: Nat, +body: Nat, +g: Nat, on: L.AtMost(g, Nat.add(half, half)), fits: Fit(half, body),
    some: One(Nat.is_eq(Nat.add(Nat.add(bw, half), body), bw), Nat.is_eq(Nat.add(bw, half), Nat.add(Nat.add(bw, Nat.add(half, half)), body)),
      Nat.is_eq(Nat.add(Nat.add(aw, Nat.add(half, g)), body), ends(second, aw, half)),
      Nat.is_eq(Nat.add(aw, Nat.add(half, g)), Nat.add(Nat.add(ends(second, aw, half), Nat.add(half, half)), body)))) ->
    {g == meet(second, half, body) : Nat}:
  match some:
    case Inl{e}:
      Empty.absurd({g == meet(second, half, body) : Nat}, across(bw, half, body, fits, Inl{e}))
    case Inr{Inl{e}}:
      Empty.absurd({g == meet(second, half, body) : Nat}, across(bw, half, body, fits, Inr{e}))
    case Inr{Inr{e}}:
      along(second, aw, half, body, g, on, fits, e)

def touched.x(+second: Bool, +aw: Nat, +bw: Nat, +half: Nat, +body: Nat, +g: Nat, on: L.AtMost(g, Nat.add(half, half)), fits: Fit(half, body),
    yes: B.Yes(Nat.is_eq(Nat.add(Nat.add(aw, Nat.add(half, g)), body), ends(second, aw, half))
      || Nat.is_eq(Nat.add(aw, Nat.add(half, g)), Nat.add(Nat.add(ends(second, aw, half), Nat.add(half, half)), body))
      || Nat.is_eq(Nat.add(Nat.add(bw, half), body), bw)
      || Nat.is_eq(Nat.add(bw, half), Nat.add(Nat.add(bw, Nat.add(half, half)), body)))) -> {g == meet(second, half, body) : Nat}:
  along_first(second, aw, bw, half, body, g, on, fits, one_of(Nat.is_eq(Nat.add(Nat.add(aw, Nat.add(half, g)), body), ends(second, aw, half)),
    Nat.is_eq(Nat.add(aw, Nat.add(half, g)), Nat.add(Nat.add(ends(second, aw, half), Nat.add(half, half)), body)),
    Nat.is_eq(Nat.add(Nat.add(bw, half), body), bw), Nat.is_eq(Nat.add(bw, half), Nat.add(Nat.add(bw, Nat.add(half, half)), body)), yes))

def touched.z(+second: Bool, +aw: Nat, +bw: Nat, +half: Nat, +body: Nat, +g: Nat, on: L.AtMost(g, Nat.add(half, half)), fits: Fit(half, body),
    yes: B.Yes(Nat.is_eq(Nat.add(Nat.add(bw, half), body), bw)
      || Nat.is_eq(Nat.add(bw, half), Nat.add(Nat.add(bw, Nat.add(half, half)), body))
      || Nat.is_eq(Nat.add(Nat.add(aw, Nat.add(half, g)), body), ends(second, aw, half))
      || Nat.is_eq(Nat.add(aw, Nat.add(half, g)), Nat.add(Nat.add(ends(second, aw, half), Nat.add(half, half)), body)))) -> {g == meet(second, half, body) : Nat}:
  across_first(second, aw, bw, half, body, g, on, fits, one_of(Nat.is_eq(Nat.add(Nat.add(bw, half), body), bw),
    Nat.is_eq(Nat.add(bw, half), Nat.add(Nat.add(bw, Nat.add(half, half)), body)),
    Nat.is_eq(Nat.add(Nat.add(aw, Nat.add(half, g)), body), ends(second, aw, half)), Nat.is_eq(Nat.add(aw, Nat.add(half, g)), Nat.add(Nat.add(ends(second, aw, half), Nat.add(half, half)), body)), yes))

# When the body only touches one of the two tiles, it's just coming to the second or just leaving the first.
def touched(x_axis: Bool, second: Bool, +a: Nat, +b: Nat, +half: Nat, +body: Nat, +g: Nat, on: L.AtMost(g, Nat.add(half, half)), fits: Fit(half, body),
    yes: B.Yes(L.touches(half, body, U.center(x_axis, a, b, half, Nat.add(half, g)), V.tile_spot(x_axis, second, a, b)))) -> {g == meet(second, half, body) : Nat}:
  match x_axis second:
    case True{} True{}:
      touched.x(True{}, Nat.mul(a, Nat.add(half, half)), Nat.mul(b, Nat.add(half, half)), half, body, g, on, fits, yes)
    case True{} False{}:
      touched.x(False{}, Nat.mul(a, Nat.add(half, half)), Nat.mul(b, Nat.add(half, half)), half, body, g, on, fits, yes)
    case False{} True{}:
      touched.z(True{}, Nat.mul(a, Nat.add(half, half)), Nat.mul(b, Nat.add(half, half)), half, body, g, on, fits, yes)
    case False{} False{}:
      touched.z(False{}, Nat.mul(a, Nat.add(half, half)), Nat.mul(b, Nat.add(half, half)), half, body, g, on, fits, yes)

# And there it does.
def touch_second(+aw: Nat, +half: Nat, +body: Nat, fits: Fit(half, body)) ->
    B.Yes(Nat.is_eq(Nat.add(Nat.add(aw, Nat.add(half, comes(half, body))), body), Nat.add(Nat.add(half, half), aw))):
  +r = comes(half, body)
  N.same_eq(Nat.add(Nat.add(aw, Nat.add(half, r)), body), Nat.add(Nat.add(half, half), aw),
    Equal.trans(Nat, Nat.add(Nat.add(aw, Nat.add(half, r)), body), Nat.add(aw, Nat.add(Nat.add(half, r), body)), Nat.add(Nat.add(half, half), aw),
      G.add_assoc(aw, Nat.add(half, r), body),
      %Equal.sym(Nat, Nat.add(Nat.add(half, r), body), Nat.add(half, half), far(half, body, fits)) :
        {Nat.add(aw, _) == Nat.add(Nat.add(half, half), aw) : Nat}
        G.add_comm(aw, Nat.add(half, half))))

def touch_first(+aw: Nat, +half: Nat, +body: Nat) ->
    B.Yes(Nat.is_eq(Nat.add(aw, Nat.add(half, leaves(half, body))), Nat.add(Nat.add(aw, Nat.add(half, half)), body))):
  N.same_eq(Nat.add(aw, Nat.add(half, Nat.add(half, body))), Nat.add(Nat.add(aw, Nat.add(half, half)), body),
    G.same_value([aw, half, body], G.A{G.a(), G.A{G.b(), G.A{G.b(), G.c()}}}, G.A{G.A{G.a(), G.A{G.b(), G.b()}}, G.c()}, {==}))

def yes1(-a: Bool, -b: Bool, -c: Bool, -d: Bool, yes: B.Yes(a)) -> B.Yes(a || b || c || d):
  B.or_left(a || b || c, d, B.or_left(a || b, c, B.or_left(a, b, yes)))

def yes2(a: Bool, -b: Bool, -c: Bool, -d: Bool, yes: B.Yes(b)) -> B.Yes(a || b || c || d):
  B.or_left(a || b || c, d, B.or_left(a || b, c, B.or_right(a, b, yes)))

def yes3(a: Bool, b: Bool, -c: Bool, -d: Bool, yes: B.Yes(c)) -> B.Yes(a || b || c || d):
  B.or_left(a || b || c, d, B.or_right(a || b, c, yes))

def yes4(a: Bool, b: Bool, c: Bool, -d: Bool, yes: B.Yes(d)) -> B.Yes(a || b || c || d):
  B.or_right(a || b || c, d, yes)

def touching(x_axis: Bool, second: Bool, +a: Nat, +b: Nat, +half: Nat, +body: Nat, fits: Fit(half, body)) ->
    B.Yes(L.touches(half, body, U.center(x_axis, a, b, half, Nat.add(half, meet(second, half, body))), V.tile_spot(x_axis, second, a, b))):
  match x_axis second:
    case True{} True{}:
      yes1(Nat.is_eq(Nat.add(Nat.add(Nat.mul(a, Nat.add(half, half)), Nat.add(half, comes(half, body))), body), Nat.add(Nat.add(half, half), Nat.mul(a, Nat.add(half, half)))),
        Nat.is_eq(Nat.add(Nat.mul(a, Nat.add(half, half)), Nat.add(half, comes(half, body))), Nat.add(Nat.add(Nat.add(Nat.add(half, half), Nat.mul(a, Nat.add(half, half))), Nat.add(half, half)), body)),
        Nat.is_eq(Nat.add(Nat.add(Nat.mul(b, Nat.add(half, half)), half), body), Nat.mul(b, Nat.add(half, half))),
        Nat.is_eq(Nat.add(Nat.mul(b, Nat.add(half, half)), half), Nat.add(Nat.add(Nat.mul(b, Nat.add(half, half)), Nat.add(half, half)), body)), touch_second(Nat.mul(a, Nat.add(half, half)), half, body, fits))
    case True{} False{}:
      yes2(Nat.is_eq(Nat.add(Nat.add(Nat.mul(a, Nat.add(half, half)), Nat.add(half, leaves(half, body))), body), Nat.mul(a, Nat.add(half, half))),
        Nat.is_eq(Nat.add(Nat.mul(a, Nat.add(half, half)), Nat.add(half, leaves(half, body))), Nat.add(Nat.add(Nat.mul(a, Nat.add(half, half)), Nat.add(half, half)), body)),
        Nat.is_eq(Nat.add(Nat.add(Nat.mul(b, Nat.add(half, half)), half), body), Nat.mul(b, Nat.add(half, half))),
        Nat.is_eq(Nat.add(Nat.mul(b, Nat.add(half, half)), half), Nat.add(Nat.add(Nat.mul(b, Nat.add(half, half)), Nat.add(half, half)), body)), touch_first(Nat.mul(a, Nat.add(half, half)), half, body))
    case False{} True{}:
      yes3(Nat.is_eq(Nat.add(Nat.add(Nat.mul(b, Nat.add(half, half)), half), body), Nat.mul(b, Nat.add(half, half))),
        Nat.is_eq(Nat.add(Nat.mul(b, Nat.add(half, half)), half), Nat.add(Nat.add(Nat.mul(b, Nat.add(half, half)), Nat.add(half, half)), body)),
        Nat.is_eq(Nat.add(Nat.add(Nat.mul(a, Nat.add(half, half)), Nat.add(half, comes(half, body))), body), Nat.add(Nat.add(half, half), Nat.mul(a, Nat.add(half, half)))),
        Nat.is_eq(Nat.add(Nat.mul(a, Nat.add(half, half)), Nat.add(half, comes(half, body))), Nat.add(Nat.add(Nat.add(Nat.add(half, half), Nat.mul(a, Nat.add(half, half))), Nat.add(half, half)), body)), touch_second(Nat.mul(a, Nat.add(half, half)), half, body, fits))
    case False{} False{}:
      yes4(Nat.is_eq(Nat.add(Nat.add(Nat.mul(b, Nat.add(half, half)), half), body), Nat.mul(b, Nat.add(half, half))),
        Nat.is_eq(Nat.add(Nat.mul(b, Nat.add(half, half)), half), Nat.add(Nat.add(Nat.mul(b, Nat.add(half, half)), Nat.add(half, half)), body)),
        Nat.is_eq(Nat.add(Nat.add(Nat.mul(a, Nat.add(half, half)), Nat.add(half, leaves(half, body))), body), Nat.mul(a, Nat.add(half, half))),
        Nat.is_eq(Nat.add(Nat.mul(a, Nat.add(half, half)), Nat.add(half, leaves(half, body))), Nat.add(Nat.add(Nat.mul(a, Nat.add(half, half)), Nat.add(half, half)), body)), touch_first(Nat.mul(a, Nat.add(half, half)), half, body))
