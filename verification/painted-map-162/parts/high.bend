import Base
import ../../highest-support-162/order.bend as O
import ../map.bend as P
import ../subject.bend as M
import ../statements.bend as L
import ./algebra.bend as G
import ./numbers.bend as N
import ./logic.bend as B
import ./under.bend as U
import ./way.bend as V
import ./walk.bend as K
import ./jump.bend as J
import ./step.bend as X
import ./sudden.bend as D
import ./touch.bend as C

# The law's high step is the step at one of the two places where the body touches a tile.

# What the law says about one place `p`, `q` of tile `t`, with the player's center at `c`.
def Facts(+plan: P.Plan, +half: Nat, +body: Nat, +limit: Nat, +c: P.Spot, +t: P.Spot, +p: Nat, +q: Nat) -> Type:
  Pair(B.Yes(L.touches(half, body, c, t)), Pair(L.Under(plan, half, body, c, t, p, q),
    @u: P.Spot -> @i: Nat -> @j: Nat -> B.No(P.same_spot(u, t)) -> L.Under(plan, half, body, c, u, i, j) ->
      J.Over(L.floor(plan, u, half, i, j), L.floor(plan, t, half, p, q), limit)))

def again.on(+w: Nat, +g: Nat, +r: Nat, gap: Pair({Nat.add(g, r) == w : Nat}, {Nat.add(g, r) == w : Nat})) -> {Nat.sub(w, r) == g : Nat}:
  (one, _) = gap
  %one : {Nat.sub(_, r) == g : Nat}
  %G.add_comm(r, g) : {Nat.sub(_, r) == g : Nat}
  O.add_sub(r, g)

def again(+w: Nat, +g: Nat, on: L.AtMost(g, w)) -> {Nat.sub(w, Nat.sub(w, g)) == g : Nat}:
  again.on(w, g, Nat.sub(w, g), N.two(Nat, Nat.add(g, Nat.sub(w, g)), w, N.gap(g, w, on)))

def past_again(ahead: P.Side, +half: Nat, +g: Nat, on: L.AtMost(g, Nat.add(half, half))) -> {K.past(ahead, half, K.past(ahead, half, g)) == g : Nat}:
  match ahead:
    case P.East{}:
      {==}
    case P.South{}:
      {==}
    case P.West{}:
      again(Nat.add(half, half), g, on)
    case P.North{}:
      again(Nat.add(half, half), g, on)

def center_at(+s: P.Spot, +ahead: P.Side, +half: Nat, +g: Nat, inside: B.Yes(P.inside(s, ahead)), on: Pair(L.AtMost(g, Nat.add(half, half)), L.AtMost(g, Nat.add(half, half)))) ->
    {U.center(M.along_x(ahead), K.count(s, ahead), K.line_of(s, ahead), half, Nat.add(half, g)) ==
      L.center(s, half, P.Walking{ahead, K.past(ahead, half, g)}) : P.Spot}:
  (one, other) = on
  %past_again(ahead, half, g, one) : {U.center(M.along_x(ahead), K.count(s, ahead), K.line_of(s, ahead), half, Nat.add(half, _)) ==
    L.center(s, half, P.Walking{ahead, K.past(ahead, half, g)}) : P.Spot}
  K.center_is(s, ahead, half, K.past(ahead, half, g), inside, K.past_on(ahead, half, g, other))

def meet_on(second: Bool, +half: Nat, +body: Nat, fits: D.Fit(half, body)) -> L.AtMost(D.meet(second, half, body), Nat.add(half, half)):
  match second:
    case True{}:
      D.comes_on(half, body)
    case False{}:
      D.leaves_on(half, body, fits)

def step_high(+plan: P.Plan, +s: P.Spot, +ahead: P.Side, +second: Bool, +half: Nat, +body: Nat, +step: Nat, inside: B.Yes(P.inside(s, ahead)),
    fits: D.Twice(D.Twice(D.Fit(half, body))),
    found: X.Step(plan, M.along_x(ahead), second, K.count(s, ahead), K.line_of(s, ahead), half, body, Nat.add(half, D.meet(second, half, body)), Nat.mul(step, Nat.add(half, half)))) ->
    L.HighStep(plan, s, ahead, half, body, step):
  ((fit1, fit2), (fit3, _)) = fits
  (+p, (+q, (under, others))) = found
  +g = D.meet(second, half, body)
  +x = M.along_x(ahead)
  +t = V.tile_spot(x, second, K.count(s, ahead), K.line_of(s, ahead))
  (K.past(ahead, half, g), (t, (p, (q, (K.past_on(ahead, half, g, meet_on(second, half, body, fit1)),
    %center_at(s, ahead, half, g, inside, N.two(Bool, Nat.is_le(g, Nat.add(half, half)), True{}, meet_on(second, half, body, fit2))) :
      Facts(plan, half, body, Nat.mul(step, Nat.add(half, half)), _, t, p, q)
      (C.touching(x, second, K.count(s, ahead), K.line_of(s, ahead), half, body, fit3), (under, others)))))))

def steps_high(+plan: P.Plan, +s: P.Spot, +ahead: P.Side, +half: Nat, +body: Nat, +step: Nat, inside: B.Yes(P.inside(s, ahead)), fits: D.Twice(D.Twice(D.Fit(half, body))),
    steps: D.Steps(plan, M.along_x(ahead), K.count(s, ahead), K.line_of(s, ahead), half, body, Nat.mul(step, Nat.add(half, half)))) -> L.HighStep(plan, s, ahead, half, body, step):
  match steps:
    case Inl{found}:
      step_high(plan, s, ahead, True{}, half, body, step, inside, fits, found)
    case Inr{found}:
      step_high(plan, s, ahead, False{}, half, body, step, inside, fits, found)

# ---------------- And back ----------------

def two_near.on(-a: Nat, -b: Nat, -body: Nat, one: D.Twice(L.AtMost(a, Nat.add(b, body))), other: D.Twice(L.AtMost(b, Nat.add(a, body)))) -> D.Twice(L.Near(a, b, body)):
  (a1, a2) = one
  (b1, b2) = other
  ((a1, b1), (a2, b2))

def two_near(-a: Nat, -b: Nat, -body: Nat, near: L.Near(a, b, body)) -> D.Twice(L.Near(a, b, body)):
  (one, other) = near
  two_near.on(a, b, body, N.two(Bool, Nat.is_le(a, Nat.add(b, body)), True{}, one), N.two(Bool, Nat.is_le(b, Nat.add(a, body)), True{}, other))

def Parts(-painted: Bool, -on: Bool, -across: Bool, -near: Type, -beside: Type) -> Type:
  Pair(B.Yes(painted), Pair(Pair(B.Yes(on), B.Yes(across)), Pair(near, beside)))

def two_parts(-painted: Bool, -on: Bool, -across: Bool, -near: Type, -beside: Type, a: D.Twice(B.Yes(painted)), b: D.Twice(B.Yes(on)), c: D.Twice(B.Yes(across)),
    d: D.Twice(near), e: D.Twice(beside)) -> D.Twice(Parts(painted, on, across, near, beside)):
  (a1, a2) = a
  (b1, b2) = b
  (c1, c2) = c
  (d1, d2) = d
  (e1, e2) = e
  ((a1, ((b1, c1), (d1, e1))), (a2, ((b2, c2), (d2, e2))))

def two_unders(+plan: P.Plan, +half: Nat, +body: Nat, c: P.Spot, t: P.Spot, +p: Nat, +q: Nat, under: L.Under(plan, half, body, c, t, p, q)) ->
    D.Twice(L.Under(plan, half, body, c, t, p, q)):
  match c t:
    case P.Spot{+cx, +cz} P.Spot{+x, +z}:
      (painted, ((on, across), (near, beside))) = under
      +w = Nat.add(half, half)
      two_parts(P.painted(plan, P.Spot{x, z}), Nat.is_le(p, w), Nat.is_le(q, w), L.Near(Nat.add(Nat.mul(x, w), p), cx, body), L.Near(Nat.add(Nat.mul(z, w), q), cz, body),
        N.two(Bool, P.painted(plan, P.Spot{x, z}), True{}, painted), N.two(Bool, Nat.is_le(p, w), True{}, on), N.two(Bool, Nat.is_le(q, w), True{}, across),
        two_near(Nat.add(Nat.mul(x, w), p), cx, body, near), two_near(Nat.add(Nat.mul(z, w), q), cz, body, beside))

def found_step(+plan: P.Plan, +x_axis: Bool, +second: Bool, +a: Nat, +b: Nat, +half: Nat, +body: Nat, +g: Nat, +limit: Nat, +p: Nat, +q: Nat,
    on: L.AtMost(g, Nat.add(half, half)), fits: D.Fit(half, body), facts: Facts(plan, half, body, limit, U.center(x_axis, a, b, half, Nat.add(half, g)), V.tile_spot(x_axis, second, a, b), p, q)) ->
    X.Step(plan, x_axis, second, a, b, half, body, Nat.add(half, D.meet(second, half, body)), limit):
  (touch, (under, others)) = facts
  %C.touched(x_axis, second, a, b, half, body, g, on, fits, touch) : X.Step(plan, x_axis, second, a, b, half, body, Nat.add(half, _), limit)
  (p, (q, (under, others)))

def high_steps.seen(+plan: P.Plan, +x_axis: Bool, +a: Nat, +b: Nat, +half: Nat, +body: Nat, +g: Nat, +limit: Nat, +t: P.Spot, +p: Nat, +q: Nat,
    seen: U.Seen(x_axis, half, body, a, b, Nat.add(half, g), t, p, q), on: L.AtMost(g, Nat.add(half, half)), fits: D.Fit(half, body),
    facts: Facts(plan, half, body, limit, U.center(x_axis, a, b, half, Nat.add(half, g)), t, p, q)) -> D.Steps(plan, x_axis, a, b, half, body, limit):
  match seen:
    case Inl{(same, _)}:
      Inr{found_step(plan, x_axis, False{}, a, b, half, body, g, limit, p, q, on, fits,
        %same : Facts(plan, half, body, limit, U.center(x_axis, a, b, half, Nat.add(half, g)), _, p, q)
          facts)}
    case Inr{(same, _)}:
      Inl{found_step(plan, x_axis, True{}, a, b, half, body, g, limit, p, q, on, fits,
        %same : Facts(plan, half, body, limit, U.center(x_axis, a, b, half, Nat.add(half, g)), _, p, q)
          facts)}

def high_steps.on(+plan: P.Plan, +x_axis: Bool, +a: Nat, +b: Nat, +half: Nat, +body: Nat, +g: Nat, +limit: Nat, +t: P.Spot, +p: Nat, +q: Nat,
    unders: D.Twice(L.Under(plan, half, body, U.center(x_axis, a, b, half, Nat.add(half, g)), t, p, q)), touch: B.Yes(L.touches(half, body, U.center(x_axis, a, b, half, Nat.add(half, g)), t)),
    others: @u: P.Spot -> @i: Nat -> @j: Nat -> B.No(P.same_spot(u, t)) -> L.Under(plan, half, body, U.center(x_axis, a, b, half, Nat.add(half, g)), u, i, j) ->
      J.Over(L.floor(plan, u, half, i, j), L.floor(plan, t, half, p, q), limit),
    on: D.Twice(L.AtMost(g, Nat.add(half, half))), fits: D.Twice(D.Twice(D.Fit(half, body)))) -> D.Steps(plan, x_axis, a, b, half, body, limit):
  (one, other) = unders
  (on1, on2) = on
  (fits1, (fit, _)) = fits
  high_steps.seen(plan, x_axis, a, b, half, body, g, limit, t, p, q,
    V.seen(plan, x_axis, half, body, a, b, Nat.add(half, g), t, p, q, K.room_at(half, body, g, on1, fits1), one), on2, fit, (touch, (other, others)))

def high_steps.facts(+plan: P.Plan, +x_axis: Bool, +a: Nat, +b: Nat, +half: Nat, +body: Nat, +g: Nat, +limit: Nat, +t: P.Spot, +p: Nat, +q: Nat,
    facts: Facts(plan, half, body, limit, U.center(x_axis, a, b, half, Nat.add(half, g)), t, p, q),
    on: D.Twice(L.AtMost(g, Nat.add(half, half))), fits: D.Twice(D.Twice(D.Fit(half, body)))) -> D.Steps(plan, x_axis, a, b, half, body, limit):
  (touch, (under, others)) = facts
  high_steps.on(plan, x_axis, a, b, half, body, g, limit, t, p, q, two_unders(plan, half, body, U.center(x_axis, a, b, half, Nat.add(half, g)), t, p, q, under), touch, others, on, fits)

def high_steps.gone(+plan: P.Plan, +s: P.Spot, +ahead: P.Side, +half: Nat, +body: Nat, +step: Nat, +gone: Nat, +t: P.Spot, +p: Nat, +q: Nat,
    inside: B.Yes(P.inside(s, ahead)), fits: D.Twice(D.Twice(D.Fit(half, body))), on: D.Twice(L.AtMost(gone, Nat.add(half, half))),
    facts: Facts(plan, half, body, Nat.mul(step, Nat.add(half, half)), L.center(s, half, P.Walking{ahead, gone}), t, p, q)) ->
    D.Steps(plan, M.along_x(ahead), K.count(s, ahead), K.line_of(s, ahead), half, body, Nat.mul(step, Nat.add(half, half))):
  (on1, on2) = on
  +g = K.past(ahead, half, gone)
  +c = U.center(M.along_x(ahead), K.count(s, ahead), K.line_of(s, ahead), half, Nat.add(half, g))
  high_steps.facts(plan, M.along_x(ahead), K.count(s, ahead), K.line_of(s, ahead), half, body, g, Nat.mul(step, Nat.add(half, half)), t, p, q,
    %Equal.sym(P.Spot, c, L.center(s, half, P.Walking{ahead, gone}), K.center_is(s, ahead, half, gone, inside, on1)) :
      Facts(plan, half, body, Nat.mul(step, Nat.add(half, half)), _, t, p, q)
      facts,
    N.two(Bool, Nat.is_le(g, Nat.add(half, half)), True{}, K.past_on(ahead, half, gone, on2)), fits)

def high_steps(+plan: P.Plan, +s: P.Spot, +ahead: P.Side, +half: Nat, +body: Nat, +step: Nat, inside: B.Yes(P.inside(s, ahead)), fits: D.Twice(D.Twice(D.Fit(half, body))),
    high: L.HighStep(plan, s, ahead, half, body, step)) ->
    D.Steps(plan, M.along_x(ahead), K.count(s, ahead), K.line_of(s, ahead), half, body, Nat.mul(step, Nat.add(half, half))):
  (+gone, (+t, (+p, (+q, (on, facts))))) = high
  high_steps.gone(plan, s, ahead, half, body, step, gone, t, p, q, inside, fits, N.two(Bool, Nat.is_le(gone, Nat.add(half, half)), True{}, on), facts)
