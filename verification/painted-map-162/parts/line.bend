import Base
import ../../highest-support-162/subject.bend as S
import ../../highest-support-162/statements.bend as H
import ../../highest-support-162/order.bend as O
import ../subject.bend as M
import ../statements.bend as L
import ./algebra.bend as G
import ./numbers.bend as N

# The two halves of a sloped tile, as HS1 pieces, lie on the painted line.

# The painted line `u` steps from the edge, `r` steps short of the center.
def line_back(+u: Nat, +r: Nat, +h: Nat, +back: Nat, +front: Nat) ->
    {L.line(Nat.add(u, r), h, back, front, u) == Nat.add(Nat.mul(h, Nat.add(Nat.add(u, r), u)), Nat.mul(back, r)) : Nat}:
  %Equal.sym(Bool, Nat.is_le(u, Nat.add(u, r)), True{}, O.le_add(u, r)) :
    {Bool.pick(Nat, _,
      Nat.add(Nat.mul(h, Nat.add(Nat.add(u, r), u)), Nat.mul(back, Nat.sub(Nat.add(u, r), u))),
      Nat.add(Nat.mul(h, Nat.sub(Nat.add(Nat.add(Nat.add(u, r), Nat.add(u, r)), Nat.add(u, r)), u)),
        Nat.mul(front, Nat.sub(u, Nat.add(u, r))))) ==
      Nat.add(Nat.mul(h, Nat.add(Nat.add(u, r), u)), Nat.mul(back, r)) : Nat}
  %Equal.sym(Nat, Nat.sub(Nat.add(u, r), u), r, O.add_sub(u, r)) :
    {Nat.add(Nat.mul(h, Nat.add(Nat.add(u, r), u)), Nat.mul(back, _)) ==
      Nat.add(Nat.mul(h, Nat.add(Nat.add(u, r), u)), Nat.mul(back, r)) : Nat}
  {==}

# Three halves less the way past the center.
def past_center(+e: Nat, +k: Nat) ->
    {Nat.sub(Nat.add(Nat.add(Nat.add(e, k), Nat.add(e, k)), Nat.add(e, k)), Nat.add(Nat.add(e, k), e)) ==
      Nat.add(Nat.add(e, k), k) : Nat}:
  %G.same_value([e, k],
    G.A{G.A{G.A{G.a(), G.b()}, G.a()}, G.A{G.A{G.a(), G.b()}, G.b()}},
    G.A{G.A{G.A{G.a(), G.b()}, G.A{G.a(), G.b()}}, G.A{G.a(), G.b()}}, {==}) :
    {Nat.sub(_, Nat.add(Nat.add(e, k), e)) == Nat.add(Nat.add(e, k), k) : Nat}
  O.add_sub(Nat.add(Nat.add(e, k), e), Nat.add(Nat.add(e, k), k))

# The painted line `e` steps past the center, `k` steps short of the far edge.
def line_front.on(+e: Nat, +k: Nat, +h: Nat, +back: Nat, +front: Nat, b: Bool,
    eq: {Nat.is_le(Nat.add(Nat.add(e, k), e), Nat.add(e, k)) == b : Bool}) ->
    {Bool.pick(Nat, b,
      Nat.add(Nat.mul(h, Nat.add(Nat.add(e, k), Nat.add(Nat.add(e, k), e))),
        Nat.mul(back, Nat.sub(Nat.add(e, k), Nat.add(Nat.add(e, k), e)))),
      Nat.add(Nat.mul(h, Nat.sub(Nat.add(Nat.add(Nat.add(e, k), Nat.add(e, k)), Nat.add(e, k)), Nat.add(Nat.add(e, k), e))),
        Nat.mul(front, Nat.sub(Nat.add(Nat.add(e, k), e), Nat.add(e, k))))) ==
      Nat.add(Nat.mul(h, Nat.add(Nat.add(e, k), k)), Nat.mul(front, e)) : Nat}:
  match e b:
    case 0n True{}:
      %Equal.sym(Nat, Nat.add(k, 0n), k, G.add_zero(k)) :
        {Nat.add(Nat.mul(h, Nat.add(k, _)), Nat.mul(back, Nat.sub(k, _))) ==
          Nat.add(Nat.mul(h, Nat.add(k, k)), Nat.mul(front, 0n)) : Nat}
      %Equal.sym(Nat, Nat.sub(k, k), 0n, N.sub_self(k)) :
        {Nat.add(Nat.mul(h, Nat.add(k, k)), Nat.mul(back, _)) ==
          Nat.add(Nat.mul(h, Nat.add(k, k)), Nat.mul(front, 0n)) : Nat}
      Equal.cong(Nat, Nat, x => Nat.add(Nat.mul(h, Nat.add(k, k)), x), Nat.mul(back, 0n), Nat.mul(front, 0n),
        Equal.trans(Nat, Nat.mul(back, 0n), 0n, Nat.mul(front, 0n), G.mul_zero(back),
          Equal.sym(Nat, Nat.mul(front, 0n), 0n, G.mul_zero(front))))
    case 1n+p True{}:
      Empty.absurd({Nat.add(Nat.mul(h, Nat.add(Nat.add(1n+p, k), Nat.add(Nat.add(1n+p, k), 1n+p))),
          Nat.mul(back, Nat.sub(Nat.add(1n+p, k), Nat.add(Nat.add(1n+p, k), 1n+p)))) ==
          Nat.add(Nat.mul(h, Nat.add(Nat.add(1n+p, k), k)), Nat.mul(front, 1n+p)) : Nat}, N.no_room(Nat.add(1n+p, k), p, eq))
    case +e False{}:
      %Equal.sym(Nat, Nat.sub(Nat.add(Nat.add(Nat.add(e, k), Nat.add(e, k)), Nat.add(e, k)), Nat.add(Nat.add(e, k), e)),
        Nat.add(Nat.add(e, k), k), past_center(e, k)) :
        {Nat.add(Nat.mul(h, _), Nat.mul(front, Nat.sub(Nat.add(Nat.add(e, k), e), Nat.add(e, k)))) ==
          Nat.add(Nat.mul(h, Nat.add(Nat.add(e, k), k)), Nat.mul(front, e)) : Nat}
      %Equal.sym(Nat, Nat.sub(Nat.add(Nat.add(e, k), e), Nat.add(e, k)), e, O.add_sub(Nat.add(e, k), e)) :
        {Nat.add(Nat.mul(h, Nat.add(Nat.add(e, k), k)), Nat.mul(front, _)) ==
          Nat.add(Nat.mul(h, Nat.add(Nat.add(e, k), k)), Nat.mul(front, e)) : Nat}
      {==}

def line_front(+e: Nat, +k: Nat, +h: Nat, +back: Nat, +front: Nat) ->
    {L.line(Nat.add(e, k), h, back, front, Nat.add(Nat.add(e, k), e)) ==
      Nat.add(Nat.mul(h, Nat.add(Nat.add(e, k), k)), Nat.mul(front, e)) : Nat}:
  line_front.on(e, k, h, back, front, Nat.is_le(Nat.add(Nat.add(e, k), e), Nat.add(e, k)), {==})

# ---------------- The back half: `u` steps from the edge, `r` short of the center ----------------

def back_up(+start: Nat, +back: Nat, +d: Nat, +u: Nat, +r: Nat, +front: Nat) ->
    {H.surface(S.Rising{start, Nat.add(u, r), Nat.mul(Nat.add(Nat.add(back, d), back), Nat.add(u, r)), d}, Nat.add(start, u)) ==
      L.line(Nat.add(u, r), Nat.add(back, d), back, front, u) : Nat}:
  %Equal.sym(Nat, L.line(Nat.add(u, r), Nat.add(back, d), back, front, u),
    Nat.add(Nat.mul(Nat.add(back, d), Nat.add(Nat.add(u, r), u)), Nat.mul(back, r)), line_back(u, r, Nat.add(back, d), back, front)) :
    {Nat.add(Nat.mul(Nat.add(Nat.add(back, d), back), Nat.add(u, r)), Nat.mul(Nat.sub(Nat.add(start, u), start), d)) == _ : Nat}
  %Equal.sym(Nat, Nat.sub(Nat.add(start, u), start), u, O.add_sub(start, u)) :
    {Nat.add(Nat.mul(Nat.add(Nat.add(back, d), back), Nat.add(u, r)), Nat.mul(_, d)) ==
      Nat.add(Nat.mul(Nat.add(back, d), Nat.add(Nat.add(u, r), u)), Nat.mul(back, r)) : Nat}
  G.same_value([back, d, u, r],
    G.A{G.M{G.A{G.A{G.a(), G.b()}, G.a()}, G.A{G.c(), G.d()}}, G.M{G.c(), G.b()}},
    G.A{G.M{G.A{G.a(), G.b()}, G.A{G.A{G.c(), G.d()}, G.c()}}, G.M{G.a(), G.d()}}, {==})

# The far end of a piece less a place on it.
def left_over(+start: Nat, +u: Nat, +r: Nat) ->
    {Nat.sub(Nat.add(start, Nat.add(u, r)), Nat.add(start, u)) == r : Nat}:
  %G.add_assoc(start, u, r) : {Nat.sub(_, Nat.add(start, u)) == r : Nat}
  O.add_sub(Nat.add(start, u), r)

def back_down(+start: Nat, +h: Nat, +d: Nat, +u: Nat, +r: Nat, +front: Nat) ->
    {H.surface(S.Falling{start, Nat.add(u, r), M.level(Nat.add(u, r), h), d}, Nat.add(start, u)) ==
      L.line(Nat.add(u, r), h, Nat.add(h, d), front, u) : Nat}:
  %Equal.sym(Nat, L.line(Nat.add(u, r), h, Nat.add(h, d), front, u),
    Nat.add(Nat.mul(h, Nat.add(Nat.add(u, r), u)), Nat.mul(Nat.add(h, d), r)), line_back(u, r, h, Nat.add(h, d), front)) :
    {Nat.add(Nat.mul(h, Nat.add(Nat.add(u, r), Nat.add(u, r))),
      Nat.mul(Nat.sub(Nat.add(start, Nat.add(u, r)), Nat.add(start, u)), d)) == _ : Nat}
  %Equal.sym(Nat, Nat.sub(Nat.add(start, Nat.add(u, r)), Nat.add(start, u)), r, left_over(start, u, r)) :
    {Nat.add(Nat.mul(h, Nat.add(Nat.add(u, r), Nat.add(u, r))), Nat.mul(_, d)) ==
      Nat.add(Nat.mul(h, Nat.add(Nat.add(u, r), u)), Nat.mul(Nat.add(h, d), r)) : Nat}
  G.same_value([h, d, u, r],
    G.A{G.M{G.a(), G.A{G.A{G.c(), G.d()}, G.A{G.c(), G.d()}}}, G.M{G.d(), G.b()}},
    G.A{G.M{G.a(), G.A{G.A{G.c(), G.d()}, G.c()}}, G.M{G.A{G.a(), G.b()}, G.d()}}, {==})

def back_half.on(+start: Nat, +u: Nat, +r: Nat, +h: Nat, +back: Nat, +front: Nat, c: Bool,
    e: {Nat.is_le(back, h) == c : Bool}) ->
    {H.surface(Bool.pick(S.Patch, c,
        S.Rising{start, Nat.add(u, r), Nat.mul(Nat.add(h, back), Nat.add(u, r)), Nat.sub(h, back)},
        S.Falling{start, Nat.add(u, r), M.level(Nat.add(u, r), h), Nat.sub(back, h)}), Nat.add(start, u)) ==
      L.line(Nat.add(u, r), h, back, front, u) : Nat}:
  match c:
    case True{}:
      %N.gap(back, h, e) :
        {H.surface(S.Rising{start, Nat.add(u, r), Nat.mul(Nat.add(_, back), Nat.add(u, r)), Nat.sub(h, back)}, Nat.add(start, u)) ==
          L.line(Nat.add(u, r), _, back, front, u) : Nat}
      back_up(start, back, Nat.sub(h, back), u, r, front)
    case False{}:
      %N.gap(h, back, O.total(back, h, e)) :
        {H.surface(S.Falling{start, Nat.add(u, r), M.level(Nat.add(u, r), h), Nat.sub(back, h)}, Nat.add(start, u)) ==
          L.line(Nat.add(u, r), h, _, front, u) : Nat}
      back_down(start, h, Nat.sub(back, h), u, r, front)

def back_half(+start: Nat, +half: Nat, +h: Nat, +back: Nat, +front: Nat, +u: Nat, short: L.AtMost(u, half)) ->
    {H.surface(M.back_half(start, half, h, back), Nat.add(start, u)) == L.line(half, h, back, front, u) : Nat}:
  %N.gap(u, half, short) :
    {H.surface(M.back_half(start, _, h, back), Nat.add(start, u)) == L.line(_, h, back, front, u) : Nat}
  back_half.on(start, u, Nat.sub(half, u), h, back, front, Nat.is_le(back, h), {==})

# ---------------- The front half: `e` steps past the center, `k` short of the edge ----------------

def front_up(+from: Nat, +h: Nat, +d: Nat, +e: Nat, +k: Nat, +back: Nat) ->
    {H.surface(S.Rising{from, Nat.add(e, k), M.level(Nat.add(e, k), h), d}, Nat.add(from, e)) ==
      L.line(Nat.add(e, k), h, back, Nat.add(h, d), Nat.add(Nat.add(e, k), e)) : Nat}:
  %Equal.sym(Nat, L.line(Nat.add(e, k), h, back, Nat.add(h, d), Nat.add(Nat.add(e, k), e)),
    Nat.add(Nat.mul(h, Nat.add(Nat.add(e, k), k)), Nat.mul(Nat.add(h, d), e)), line_front(e, k, h, back, Nat.add(h, d))) :
    {Nat.add(Nat.mul(h, Nat.add(Nat.add(e, k), Nat.add(e, k))), Nat.mul(Nat.sub(Nat.add(from, e), from), d)) == _ : Nat}
  %Equal.sym(Nat, Nat.sub(Nat.add(from, e), from), e, O.add_sub(from, e)) :
    {Nat.add(Nat.mul(h, Nat.add(Nat.add(e, k), Nat.add(e, k))), Nat.mul(_, d)) ==
      Nat.add(Nat.mul(h, Nat.add(Nat.add(e, k), k)), Nat.mul(Nat.add(h, d), e)) : Nat}
  G.same_value([h, d, e, k],
    G.A{G.M{G.a(), G.A{G.A{G.c(), G.d()}, G.A{G.c(), G.d()}}}, G.M{G.c(), G.b()}},
    G.A{G.M{G.a(), G.A{G.A{G.c(), G.d()}, G.d()}}, G.M{G.A{G.a(), G.b()}, G.c()}}, {==})

def front_down(+from: Nat, +front: Nat, +d: Nat, +e: Nat, +k: Nat, +back: Nat) ->
    {H.surface(S.Falling{from, Nat.add(e, k), Nat.mul(Nat.add(Nat.add(front, d), front), Nat.add(e, k)), d}, Nat.add(from, e)) ==
      L.line(Nat.add(e, k), Nat.add(front, d), back, front, Nat.add(Nat.add(e, k), e)) : Nat}:
  %Equal.sym(Nat, L.line(Nat.add(e, k), Nat.add(front, d), back, front, Nat.add(Nat.add(e, k), e)),
    Nat.add(Nat.mul(Nat.add(front, d), Nat.add(Nat.add(e, k), k)), Nat.mul(front, e)), line_front(e, k, Nat.add(front, d), back, front)) :
    {Nat.add(Nat.mul(Nat.add(Nat.add(front, d), front), Nat.add(e, k)),
      Nat.mul(Nat.sub(Nat.add(from, Nat.add(e, k)), Nat.add(from, e)), d)) == _ : Nat}
  %Equal.sym(Nat, Nat.sub(Nat.add(from, Nat.add(e, k)), Nat.add(from, e)), k, left_over(from, e, k)) :
    {Nat.add(Nat.mul(Nat.add(Nat.add(front, d), front), Nat.add(e, k)), Nat.mul(_, d)) ==
      Nat.add(Nat.mul(Nat.add(front, d), Nat.add(Nat.add(e, k), k)), Nat.mul(front, e)) : Nat}
  G.same_value([front, d, e, k],
    G.A{G.M{G.A{G.A{G.a(), G.b()}, G.a()}, G.A{G.c(), G.d()}}, G.M{G.d(), G.b()}},
    G.A{G.M{G.A{G.a(), G.b()}, G.A{G.A{G.c(), G.d()}, G.d()}}, G.M{G.a(), G.c()}}, {==})

def front_half.on(+from: Nat, +e: Nat, +k: Nat, +h: Nat, +back: Nat, +front: Nat, c: Bool,
    eq: {Nat.is_le(h, front) == c : Bool}) ->
    {H.surface(Bool.pick(S.Patch, c,
        S.Rising{from, Nat.add(e, k), M.level(Nat.add(e, k), h), Nat.sub(front, h)},
        S.Falling{from, Nat.add(e, k), Nat.mul(Nat.add(h, front), Nat.add(e, k)), Nat.sub(h, front)}), Nat.add(from, e)) ==
      L.line(Nat.add(e, k), h, back, front, Nat.add(Nat.add(e, k), e)) : Nat}:
  match c:
    case True{}:
      %N.gap(h, front, eq) :
        {H.surface(S.Rising{from, Nat.add(e, k), M.level(Nat.add(e, k), h), Nat.sub(front, h)}, Nat.add(from, e)) ==
          L.line(Nat.add(e, k), h, back, _, Nat.add(Nat.add(e, k), e)) : Nat}
      front_up(from, h, Nat.sub(front, h), e, k, back)
    case False{}:
      %N.gap(front, h, O.total(h, front, eq)) :
        {H.surface(S.Falling{from, Nat.add(e, k), Nat.mul(Nat.add(_, front), Nat.add(e, k)), Nat.sub(h, front)}, Nat.add(from, e)) ==
          L.line(Nat.add(e, k), _, back, front, Nat.add(Nat.add(e, k), e)) : Nat}
      front_down(from, front, Nat.sub(h, front), e, k, back)

def front_half(+start: Nat, +half: Nat, +h: Nat, +back: Nat, +front: Nat, +e: Nat, short: L.AtMost(e, half)) ->
    {H.surface(M.front_half(start, half, h, front), Nat.add(Nat.add(start, half), e)) ==
      L.line(half, h, back, front, Nat.add(half, e)) : Nat}:
  %N.gap(e, half, short) :
    {H.surface(Bool.pick(S.Patch, Nat.is_le(h, front),
        S.Rising{Nat.add(start, half), _, M.level(_, h), Nat.sub(front, h)},
        S.Falling{Nat.add(start, half), _, Nat.mul(Nat.add(h, front), _), Nat.sub(h, front)}), Nat.add(Nat.add(start, half), e)) ==
      L.line(_, h, back, front, Nat.add(_, e)) : Nat}
  front_half.on(Nat.add(start, half), e, Nat.sub(half, e), h, back, front, Nat.is_le(h, front), {==})
