import Base
import ../highest-support-162/subject.bend as S
import ../highest-support-162/order.bend as O
import ./map.bend as P
import ./subject.bend as M
import ./statements.bend as L
import ./numbers.bend as N
import ./logic.bend as B
import ./ramps.bend as R
import ./sides.bend as Z
import ./face.bend as F
import ./way.bend as V
import ./walk.bend as K
import ./sudden.bend as D
import ./high.bend as H

# ---------------- A ramp on either tile ----------------

def any_profile(rx: Bool, rz: Bool, -west: Nat, -east: Nat, -north: Nat, -south: Nat) ->
    {Maybe.is_some(&2, M.Profile, F.profile_of(rx, rz, west, east, north, south)) == rx || rz : Bool}:
  match rx rz:
    case True{} _:
      {==}
    case False{} True{}:
      {==}
    case False{} False{}:
      {==}

def four_sides(e: Bool, s: Bool, w: Bool, n: Bool) -> {(e || w) || (s || n) == e || s || w || n : Bool}:
  match e s w n:
    case True{} _ _ _:
      {==}
    case False{} True{} True{} _:
      {==}
    case False{} True{} False{} _:
      {==}
    case False{} False{} True{} _:
      {==}
    case False{} False{} False{} _:
      {==}

def on_ramp(+plan: P.Plan, +s: P.Spot) -> {Maybe.is_some(&2, M.Profile, M.profile(plan, M.ramps(plan), s)) == L.on_ramp(plan, s) : Bool}:
  %Equal.sym(Maybe<&2, M.Profile>, M.profile(plan, M.ramps(plan), s), F.painted_profile(plan, s), F.profile(plan, s)) :
    {Maybe.is_some(&2, M.Profile, _) == L.on_ramp(plan, s) : Bool}
  Equal.trans(Bool, Maybe.is_some(&2, M.Profile, F.painted_profile(plan, s)), F.ramp_x(plan, s) || F.ramp_z(plan, s), L.on_ramp(plan, s),
    any_profile(F.ramp_x(plan, s), F.ramp_z(plan, s), L.toward(plan, s, P.West{}), L.toward(plan, s, P.East{}), L.toward(plan, s, P.North{}), L.toward(plan, s, P.South{})),
    four_sides(L.ramp(plan, s, P.East{}), L.ramp(plan, s, P.South{}), L.ramp(plan, s, P.West{}), L.ramp(plan, s, P.North{})))

# ---------------- The model's jumps are the ones of the two tiles ----------------

def jumps_of(+one: List<&2, S.Patch>, +two: List<&2, S.Patch>, +half: Nat, +body: Nat, +limit: Nat, +both_comes: Maybe<&2, Nat>, +both_leaves: Maybe<&2, Nat>) -> Bool:
  M.too_high(M.base(one, half, body, D.comes(half, body)), both_comes, limit) || M.too_high(both_leaves, M.base(two, half, body, D.leaves(half, body)), limit)

def base_both(+one: List<&2, S.Patch>, +two: List<&2, S.Patch>, +half: Nat, +body: Nat, +at: Nat) ->
    {M.base(List.append(&2, S.Patch, one, two), half, body, at) == S.higher(M.base(one, half, body, at), M.base(two, half, body, at)) : Maybe<&2, Nat>}:
  +back = Nat.sub(Nat.add(half, at), body)
  V.scan_append(one, two, back, Nat.add(back, Nat.add(body, body)))

def jumps_split(+one: List<&2, S.Patch>, +two: List<&2, S.Patch>, +half: Nat, +body: Nat, +limit: Nat) ->
    {M.jumps(one, two, half, body, limit) == jumps_of(one, two, half, body, limit,
      S.higher(M.base(one, half, body, D.comes(half, body)), M.base(two, half, body, D.comes(half, body))),
      S.higher(M.base(one, half, body, D.leaves(half, body)), M.base(two, half, body, D.leaves(half, body)))) : Bool}:
  %base_both(one, two, half, body, D.comes(half, body)) : {M.jumps(one, two, half, body, limit) == jumps_of(one, two, half, body, limit, _,
      S.higher(M.base(one, half, body, D.leaves(half, body)), M.base(two, half, body, D.leaves(half, body)))) : Bool}
  %base_both(one, two, half, body, D.leaves(half, body)) : {M.jumps(one, two, half, body, limit) == jumps_of(one, two, half, body, limit,
      M.base(List.append(&2, S.Patch, one, two), half, body, D.comes(half, body)), _) : Bool}
  {==}

def way_jumps(+plan: P.Plan, +s: P.Spot, +ahead: P.Side, +half: Nat, +body: Nat, +limit: Nat) -> Bool:
  M.jumps(M.first(plan, M.ramps(plan), s, ahead, half, body), M.second(plan, M.ramps(plan), s, ahead, half, body), half, body, limit)

def jumps_is(+plan: P.Plan, +s: P.Spot, +ahead: P.Side, +half: Nat, +body: Nat, +limit: Nat, insides: D.Twice(B.Yes(P.inside(s, ahead)))) ->
    {way_jumps(plan, s, ahead, half, body, limit) == D.jumps(plan, M.along_x(ahead), K.count(s, ahead), K.line_of(s, ahead), half, body, limit) : Bool}:
  (one, other) = insides
  +x = M.along_x(ahead)
  +a = K.count(s, ahead)
  +b = K.line_of(s, ahead)
  +w = Nat.add(half, half)
  %jumps_split(V.floors(plan, x, False{}, a, b, half, body), V.floors(plan, x, True{}, a, b, half, body), half, body, limit) :
    {way_jumps(plan, s, ahead, half, body, limit) == _ : Bool}
  %K.first_is(s, ahead, one) : {way_jumps(plan, s, ahead, half, body, limit) ==
    M.jumps(K.tile_at(plan, _, x, 0n, half, body), V.floors(plan, x, True{}, a, b, half, body), half, body, limit) : Bool}
  %K.second_is(s, ahead, other) : {way_jumps(plan, s, ahead, half, body, limit) ==
    M.jumps(K.tile_at(plan, K.first_spot(s, ahead), x, 0n, half, body), K.tile_at(plan, _, x, w, half, body), half, body, limit) : Bool}
  {==}

# ---------------- The verdict ----------------

def jumps_high.on(+plan: P.Plan, +s: P.Spot, +ahead: P.Side, +half: Nat, +body: Nat, +step: Nat,
    painted: K.Painted(plan, V.tile_spot(M.along_x(ahead), False{}, K.count(s, ahead), K.line_of(s, ahead)), V.tile_spot(M.along_x(ahead), True{}, K.count(s, ahead), K.line_of(s, ahead))),
    insides: D.Twice(D.Twice(B.Yes(P.inside(s, ahead)))), fits: D.Twice(D.Twice(D.Fit(half, body)))) ->
    L.Exactly(B.Yes(way_jumps(plan, s, ahead, half, body, Nat.mul(step, Nat.add(half, half)))), L.HighStep(plan, s, ahead, half, body, step)):
  (p, q) = painted
  (in, (in3, in4)) = insides
  ((fit, fit2), (fit3, fit4)) = fits
  +x = M.along_x(ahead)
  +a = K.count(s, ahead)
  +b = K.line_of(s, ahead)
  +limit = Nat.mul(step, Nat.add(half, half))
  %Equal.sym(Bool, way_jumps(plan, s, ahead, half, body, limit), D.jumps(plan, x, a, b, half, body, limit), jumps_is(plan, s, ahead, half, body, limit, in)) :
    L.Exactly(B.Yes(_), L.HighStep(plan, s, ahead, half, body, step))
  D.then(B.Yes(D.jumps(plan, x, a, b, half, body, limit)), D.Steps(plan, x, a, b, half, body, limit), L.HighStep(plan, s, ahead, half, body, step),
    D.jumps_exact.on(plan, x, a, b, half, body, limit, N.two(Bool, P.painted(plan, V.tile_spot(x, False{}, a, b)), True{}, p),
      N.two(Bool, P.painted(plan, V.tile_spot(x, True{}, a, b)), True{}, q), D.fits16(half, body, fit), D.fits4(half, body, fit2)),
    (steps => H.steps_high(plan, s, ahead, half, body, step, in3, D.fits4(half, body, fit3), steps), high => H.high_steps(plan, s, ahead, half, body, step, in4, D.fits4(half, body, fit4), high)))

def four_yes(-b: Bool, yes: B.Yes(b)) -> D.Twice(D.Twice(B.Yes(b))):
  %yes : Pair(Pair({b == _ : Bool}, {b == _ : Bool}), Pair({b == _ : Bool}, {b == _ : Bool}))
  (({==}, {==}), ({==}, {==}))

def jumps_high.two(+plan: P.Plan, +s: P.Spot, +ahead: P.Side, +half: Nat, +body: Nat, +step: Nat, joined: D.Twice(D.Twice(B.Yes(L.joined(plan, s, ahead)))),
    fits: D.Fit(half, body)) -> L.Exactly(B.Yes(way_jumps(plan, s, ahead, half, body, Nat.mul(step, Nat.add(half, half)))), L.HighStep(plan, s, ahead, half, body, step)):
  (one, (two, _)) = joined
  jumps_high.on(plan, s, ahead, half, body, step, K.painted(plan, s, ahead, one), four_yes(P.inside(s, ahead), Z.inside_of(plan, s, ahead, two)), D.fits4(half, body, fits))

# On a joined way, the model finds a jump exactly when there is a high step.
def jumps_high(+plan: P.Plan, +s: P.Spot, +ahead: P.Side, +half: Nat, +body: Nat, +step: Nat, joined: B.Yes(L.joined(plan, s, ahead)), fits: D.Fit(half, body)) ->
    L.Exactly(B.Yes(way_jumps(plan, s, ahead, half, body, Nat.mul(step, Nat.add(half, half)))), L.HighStep(plan, s, ahead, half, body, step)):
  jumps_high.two(plan, s, ahead, half, body, step, four_yes(L.joined(plan, s, ahead), joined), fits)

def beside(+plan: P.Plan, +s: P.Spot, +ahead: P.Side) -> Bool:
  L.on_ramp(plan, s) || L.on_ramp(plan, P.next(s, ahead))

def beside_is(+plan: P.Plan, +s: P.Spot, +ahead: P.Side) ->
    {Maybe.is_some(&2, M.Profile, M.profile(plan, M.ramps(plan), s)) || Maybe.is_some(&2, M.Profile, M.profile(plan, M.ramps(plan), P.next(s, ahead))) == beside(plan, s, ahead) : Bool}:
  %on_ramp(plan, s) : {Maybe.is_some(&2, M.Profile, M.profile(plan, M.ramps(plan), s)) || Maybe.is_some(&2, M.Profile, M.profile(plan, M.ramps(plan), P.next(s, ahead)))
    == _ || L.on_ramp(plan, P.next(s, ahead)) : Bool}
  %on_ramp(plan, P.next(s, ahead)) : {Maybe.is_some(&2, M.Profile, M.profile(plan, M.ramps(plan), s)) || Maybe.is_some(&2, M.Profile, M.profile(plan, M.ramps(plan), P.next(s, ahead)))
    == Maybe.is_some(&2, M.Profile, M.profile(plan, M.ramps(plan), s)) || _ : Bool}
  {==}

def verdict_to(+plan: P.Plan, +s: P.Spot, +ahead: P.Side, +half: Nat, +body: Nat, +step: Nat,
    yes: D.Twice(B.Yes(L.joined(plan, s, ahead) && beside(plan, s, ahead))), jump: B.Yes(way_jumps(plan, s, ahead, half, body, Nat.mul(step, Nat.add(half, half)))), fits: D.Fit(half, body)) ->
    L.Blocked(plan, s, ahead, half, body, step):
  (one, other) = yes
  (one, Pair.fst(B.Yes(way_jumps(plan, s, ahead, half, body, Nat.mul(step, Nat.add(half, half)))) -> L.HighStep(plan, s, ahead, half, body, step),
    L.HighStep(plan, s, ahead, half, body, step) -> B.Yes(way_jumps(plan, s, ahead, half, body, Nat.mul(step, Nat.add(half, half)))),
    jumps_high(plan, s, ahead, half, body, step, B.and_left(L.joined(plan, s, ahead), beside(plan, s, ahead), other), fits))(jump))

def verdict_from(+plan: P.Plan, +s: P.Spot, +ahead: P.Side, +half: Nat, +body: Nat, +step: Nat,
    yes: D.Twice(B.Yes(L.joined(plan, s, ahead) && beside(plan, s, ahead))), high: L.HighStep(plan, s, ahead, half, body, step), fits: D.Fit(half, body)) ->
    B.Yes(L.joined(plan, s, ahead) && beside(plan, s, ahead) && way_jumps(plan, s, ahead, half, body, Nat.mul(step, Nat.add(half, half)))):
  (one, other) = yes
  B.and_both(L.joined(plan, s, ahead) && beside(plan, s, ahead), way_jumps(plan, s, ahead, half, body, Nat.mul(step, Nat.add(half, half))), one,
    Pair.snd(B.Yes(way_jumps(plan, s, ahead, half, body, Nat.mul(step, Nat.add(half, half)))) -> L.HighStep(plan, s, ahead, half, body, step),
      L.HighStep(plan, s, ahead, half, body, step) -> B.Yes(way_jumps(plan, s, ahead, half, body, Nat.mul(step, Nat.add(half, half)))),
      jumps_high(plan, s, ahead, half, body, step, B.and_left(L.joined(plan, s, ahead), beside(plan, s, ahead), other), fits))(high))

def verdict_split(+plan: P.Plan, +s: P.Spot, +ahead: P.Side, +half: Nat, +body: Nat, +step: Nat,
    yes: D.Twice(B.Yes(L.joined(plan, s, ahead) && beside(plan, s, ahead) && way_jumps(plan, s, ahead, half, body, Nat.mul(step, Nat.add(half, half))))), fits: D.Fit(half, body)) ->
    L.Blocked(plan, s, ahead, half, body, step):
  (one, other) = yes
  +j = way_jumps(plan, s, ahead, half, body, Nat.mul(step, Nat.add(half, half)))
  verdict_to(plan, s, ahead, half, body, step, N.two(Bool, L.joined(plan, s, ahead) && beside(plan, s, ahead), True{}, B.and_left(L.joined(plan, s, ahead) && beside(plan, s, ahead), j, one)),
    B.and_right(L.joined(plan, s, ahead) && beside(plan, s, ahead), j, other), fits)

def verdict_back(+plan: P.Plan, +s: P.Spot, +ahead: P.Side, +half: Nat, +body: Nat, +step: Nat, blocked: L.Blocked(plan, s, ahead, half, body, step), fits: D.Fit(half, body)) ->
    B.Yes(L.joined(plan, s, ahead) && beside(plan, s, ahead) && way_jumps(plan, s, ahead, half, body, Nat.mul(step, Nat.add(half, half)))):
  (yes, high) = blocked
  verdict_from(plan, s, ahead, half, body, step, N.two(Bool, L.joined(plan, s, ahead) && beside(plan, s, ahead), True{}, yes), high, fits)

def verdict(+plan: P.Plan, +s: P.Spot, +ahead: P.Side, +half: Nat, +body: Nat, +step: Nat, fits: D.Twice(D.Fit(half, body))) ->
    L.Exactly(B.Yes(M.blocked(plan, s, ahead, half, body, step)), L.Blocked(plan, s, ahead, half, body, step)):
  (one, other) = fits
  +r = Maybe.is_some(&2, M.Profile, M.profile(plan, M.ramps(plan), s)) || Maybe.is_some(&2, M.Profile, M.profile(plan, M.ramps(plan), P.next(s, ahead)))
  +j = way_jumps(plan, s, ahead, half, body, Nat.mul(step, Nat.add(half, half)))
  %Equal.sym(Bool, M.link(plan, s, ahead), L.joined(plan, s, ahead), R.link(plan, s, ahead)) :
    L.Exactly(B.Yes(_ && r && j), L.Blocked(plan, s, ahead, half, body, step))
  %Equal.sym(Bool, r, beside(plan, s, ahead), beside_is(plan, s, ahead)) :
    L.Exactly(B.Yes(L.joined(plan, s, ahead) && _ && j), L.Blocked(plan, s, ahead, half, body, step))
  (yes => verdict_split(plan, s, ahead, half, body, step, N.two(Bool, L.joined(plan, s, ahead) && beside(plan, s, ahead) && j, True{}, yes), one),
    blocked => verdict_back(plan, s, ahead, half, body, step, blocked, other))
