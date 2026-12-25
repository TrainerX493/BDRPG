import Base
import ../highest-support-162/order.bend as O
import ./map.bend as P
import ./subject.bend as M
import ./statements.bend as L
import ./parts/numbers.bend as N
import ./parts/logic.bend as B
import ./parts/ramps.bend as R
import ./parts/sides.bend as D
import ./parts/kept.bend as X
import ./parts/way.bend as V
import ./parts/stand.bend as C
import ./parts/walk.bend as K
import ./parts/blocked.bend as A

# ---------------- The model's answer is right ----------------

def three_fits(-half: Nat, -body: Nat, fits: Pair(L.AtMost(1n+body, half), L.AtMost(1n+body, half))) ->
    Pair(Pair(L.AtMost(1n+body, half), L.AtMost(1n+body, half)), L.AtMost(1n+body, half)):
  (one, other) = fits
  (N.two(Bool, Nat.is_le(1n+body, half), True{}, one), other)

def four_fits(-half: Nat, -body: Nat, fits: L.AtMost(1n+body, half)) ->
    Pair(Pair(L.AtMost(1n+body, half), L.AtMost(1n+body, half)), Pair(L.AtMost(1n+body, half), L.AtMost(1n+body, half))):
  %fits : Pair(Pair({Nat.is_le(1n+body, half) == _ : Bool}, {Nat.is_le(1n+body, half) == _ : Bool}),
    Pair({Nat.is_le(1n+body, half) == _ : Bool}, {Nat.is_le(1n+body, half) == _ : Bool}))
  (({==}, {==}), ({==}, {==}))

def four(-b: Bool, e: B.Yes(b)) -> Pair(Pair(B.Yes(b), B.Yes(b)), Pair(B.Yes(b), B.Yes(b))):
  %e : Pair(Pair({b == _ : Bool}, {b == _ : Bool}), Pair({b == _ : Bool}, {b == _ : Bool}))
  (({==}, {==}), ({==}, {==}))

def standing.yes(+plan: P.Plan, +s: P.Spot, +half: Nat, +body: Nat, yes: Pair(B.Yes(P.painted(plan, s)), Pair(B.Yes(P.painted(plan, s)), B.Yes(P.painted(plan, s)))),
    fits: Pair(L.AtMost(1n+body, half), L.AtMost(1n+body, half))) ->
    L.Stands(plan, s, P.Standing{}, half, body, Bool.pick(Maybe<&2, Nat>, P.painted(plan, s),
      Some{M.standing(M.profile(plan, M.ramps(plan), s), half, body, P.height(plan, s))}, None{})):
  (one, (two, three)) = yes
  (fits1, fits2) = fits
  %Equal.sym(Bool, P.painted(plan, s), True{}, one) : L.Stands(plan, s, P.Standing{}, half, body, Bool.pick(Maybe<&2, Nat>, _,
    Some{M.standing(M.profile(plan, M.ramps(plan), s), half, body, P.height(plan, s))}, None{}))
  (two, C.standing(plan, s, half, body, three, four_fits(half, body, fits1), four_fits(half, body, fits2)))

def standing.no(+plan: P.Plan, +s: P.Spot, +half: Nat, +body: Nat, no: Pair(B.No(P.painted(plan, s)), B.No(P.painted(plan, s)))) ->
    L.Stands(plan, s, P.Standing{}, half, body, Bool.pick(Maybe<&2, Nat>, P.painted(plan, s),
      Some{M.standing(M.profile(plan, M.ramps(plan), s), half, body, P.height(plan, s))}, None{})):
  (one, other) = no
  %Equal.sym(Bool, P.painted(plan, s), False{}, one) : L.Stands(plan, s, P.Standing{}, half, body, Bool.pick(Maybe<&2, Nat>, _,
    Some{M.standing(M.profile(plan, M.ramps(plan), s), half, body, P.height(plan, s))}, None{}))
  other

def standing.on(+plan: P.Plan, +s: P.Spot, +half: Nat, +body: Nat, painted: Or(B.Yes(P.painted(plan, s)), B.No(P.painted(plan, s))),
    fits: Pair(L.AtMost(1n+body, half), L.AtMost(1n+body, half))) ->
    L.Stands(plan, s, P.Standing{}, half, body, Bool.pick(Maybe<&2, Nat>, P.painted(plan, s),
      Some{M.standing(M.profile(plan, M.ramps(plan), s), half, body, P.height(plan, s))}, None{})):
  match painted:
    case Inl{yes}:
      standing.yes(plan, s, half, body, B.three(P.painted(plan, s), True{}, yes), fits)
    case Inr{no}:
      standing.no(plan, s, half, body, N.two(Bool, P.painted(plan, s), False{}, no))

def walking.some(+plan: P.Plan, +s: P.Spot, +ahead: P.Side, +gone: Nat, +half: Nat, +body: Nat, y: Maybe<&2, Nat>,
    there: B.Yes(L.there(plan, s, half, P.Walking{ahead, gone})), right: K.Is(plan, half, body, L.center(s, half, P.Walking{ahead, gone}), y)) ->
    L.Stands(plan, s, P.Walking{ahead, gone}, half, body, y):
  match y:
    case None{}:
      Empty.absurd(L.Stands(plan, s, P.Walking{ahead, gone}, half, body, None{}), right)
    case Some{y}:
      (there, right)

def Way(+plan: P.Plan, +s: P.Spot, +ahead: P.Side, +gone: Nat, +half: Nat) -> Type:
  B.Yes(L.there(plan, s, half, P.Walking{ahead, gone}))

def way_joined(+plan: P.Plan, +s: P.Spot, +ahead: P.Side, +gone: Nat, +half: Nat, yes: Way(plan, s, ahead, gone, half)) -> B.Yes(L.joined(plan, s, ahead)):
  B.and_left(L.joined(plan, s, ahead), Nat.is_le(gone, Nat.add(half, half)), yes)

def walking.right(+plan: P.Plan, +s: P.Spot, +ahead: P.Side, +gone: Nat, +half: Nat, +body: Nat,
    joined: Pair(Pair(B.Yes(L.joined(plan, s, ahead)), B.Yes(L.joined(plan, s, ahead))), Pair(B.Yes(L.joined(plan, s, ahead)), B.Yes(L.joined(plan, s, ahead)))),
    on: L.AtMost(gone, Nat.add(half, half)), fits: Pair(L.AtMost(1n+body, half), L.AtMost(1n+body, half))) ->
    K.Is(plan, half, body, L.center(s, half, P.Walking{ahead, gone}), K.walk_height(plan, s, ahead, gone, half, body)):
  (one, (two, three)) = joined
  K.walk.on(plan, s, ahead, gone, half, body, K.painted(plan, s, ahead, one),
    (N.two(Bool, P.inside(s, ahead), True{}, D.inside_of(plan, s, ahead, two)), D.inside_of(plan, s, ahead, three)),
    N.two(Bool, Nat.is_le(gone, Nat.add(half, half)), True{}, on), three_fits(half, body, fits))

def walking.yes(+plan: P.Plan, +s: P.Spot, +ahead: P.Side, +gone: Nat, +half: Nat, +body: Nat,
    yes: Pair(Pair(Way(plan, s, ahead, gone, half), Way(plan, s, ahead, gone, half)), Pair(Way(plan, s, ahead, gone, half), Way(plan, s, ahead, gone, half))),
    fits: Pair(L.AtMost(1n+body, half), L.AtMost(1n+body, half))) ->
    L.Stands(plan, s, P.Walking{ahead, gone}, half, body,
      Bool.pick(Maybe<&2, Nat>, L.there(plan, s, half, P.Walking{ahead, gone}), K.walk_height(plan, s, ahead, gone, half, body), None{})):
  ((one, two), (three, last)) = yes
  %Equal.sym(Bool, L.there(plan, s, half, P.Walking{ahead, gone}), True{}, one) : L.Stands(plan, s, P.Walking{ahead, gone}, half, body,
    Bool.pick(Maybe<&2, Nat>, _, K.walk_height(plan, s, ahead, gone, half, body), None{}))
  walking.some(plan, s, ahead, gone, half, body, K.walk_height(plan, s, ahead, gone, half, body), two,
    walking.right(plan, s, ahead, gone, half, body, four(L.joined(plan, s, ahead), way_joined(plan, s, ahead, gone, half, three)),
      B.and_right(L.joined(plan, s, ahead), Nat.is_le(gone, Nat.add(half, half)), last), fits))

def walking.no(+plan: P.Plan, +s: P.Spot, +ahead: P.Side, +gone: Nat, +half: Nat, +body: Nat,
    no: Pair(B.No(L.there(plan, s, half, P.Walking{ahead, gone})), B.No(L.there(plan, s, half, P.Walking{ahead, gone})))) ->
    L.Stands(plan, s, P.Walking{ahead, gone}, half, body,
      Bool.pick(Maybe<&2, Nat>, L.there(plan, s, half, P.Walking{ahead, gone}), K.walk_height(plan, s, ahead, gone, half, body), None{})):
  (one, other) = no
  %Equal.sym(Bool, L.there(plan, s, half, P.Walking{ahead, gone}), False{}, one) : L.Stands(plan, s, P.Walking{ahead, gone}, half, body,
    Bool.pick(Maybe<&2, Nat>, _, K.walk_height(plan, s, ahead, gone, half, body), None{}))
  other

def walking.on(+plan: P.Plan, +s: P.Spot, +ahead: P.Side, +gone: Nat, +half: Nat, +body: Nat,
    there: Or(B.Yes(L.there(plan, s, half, P.Walking{ahead, gone})), B.No(L.there(plan, s, half, P.Walking{ahead, gone}))),
    fits: Pair(L.AtMost(1n+body, half), L.AtMost(1n+body, half))) ->
    L.Stands(plan, s, P.Walking{ahead, gone}, half, body,
      Bool.pick(Maybe<&2, Nat>, L.there(plan, s, half, P.Walking{ahead, gone}), K.walk_height(plan, s, ahead, gone, half, body), None{})):
  match there:
    case Inl{yes}:
      walking.yes(plan, s, ahead, gone, half, body, four(L.there(plan, s, half, P.Walking{ahead, gone}), yes), fits)
    case Inr{no}:
      walking.no(plan, s, ahead, gone, half, body, N.two(Bool, L.there(plan, s, half, P.Walking{ahead, gone}), False{}, no))

def right(+plan: P.Plan, +s: P.Spot, place: P.Place, +half: Nat, +body: Nat, fits: Pair(L.AtMost(1n+body, half), L.AtMost(1n+body, half))) ->
    L.Stands(plan, s, place, half, body, M.player(plan, s, place, half, body)):
  match place:
    case P.Standing{}:
      standing.on(plan, s, half, body, B.either(P.painted(plan, s)), fits)
    case P.Walking{+ahead, +gone}:
      %Equal.sym(Bool, M.link(plan, s, ahead), L.joined(plan, s, ahead), R.link(plan, s, ahead)) :
        L.Stands(plan, s, P.Walking{ahead, gone}, half, body,
          Bool.pick(Maybe<&2, Nat>, _ && Nat.is_le(gone, Nat.add(half, half)), K.walk_height(plan, s, ahead, gone, half, body), None{}))
      walking.on(plan, s, ahead, gone, half, body, B.either(L.there(plan, s, half, P.Walking{ahead, gone})), fits)

# ---------------- And the only right one ----------------

def no_lower(+plan: P.Plan, +half: Nat, +body: Nat, -c: P.Spot, +y: Nat, +z: Nat, some: V.Found(plan, half, body, c, y),
    above: @t: P.Spot -> @p: Nat -> @q: Nat -> L.Under(plan, half, body, c, t, p, q) -> L.AtMost(L.floor(plan, t, half, p, q), z)) -> L.AtMost(y, z):
  (t, (p, (q, (under, high)))) = some
  %high : L.AtMost(_, z)
  above(t, p, q, under)

def only_height(+plan: P.Plan, +half: Nat, +body: Nat, -c: P.Spot, +y: Nat, +z: Nat, one: L.Highest(plan, half, body, c, y),
    other: L.Highest(plan, half, body, c, z)) -> {y == z : Nat}:
  (some, above) = one
  (some2, above2) = other
  O.antisym(y, z, no_lower(plan, half, body, c, y, z, some, above2), no_lower(plan, half, body, c, z, y, some2, above))

def only(+plan: P.Plan, +s: P.Spot, +place: P.Place, +half: Nat, +body: Nat, a: Maybe<&2, Nat>, b: Maybe<&2, Nat>,
    one: L.Stands(plan, s, place, half, body, a), other: L.Stands(plan, s, place, half, body, b)) -> {a == b : Maybe<&2, Nat>}:
  match a b:
    case None{} None{}:
      {==}
    case None{} Some{z}:
      (yes, _) = other
      Empty.absurd({None{} == Some{z} : Maybe<&2, Nat>}, O.clash(L.there(plan, s, half, place), one, yes))
    case Some{y} None{}:
      (yes, _) = one
      Empty.absurd({Some{y} == None{} : Maybe<&2, Nat>}, O.clash(L.there(plan, s, half, place), other, yes))
    case Some{+y} Some{+z}:
      (_, high) = one
      (_, high2) = other
      Equal.cong(Nat, Maybe<&2, Nat>, h => Some{h}, y, z, only_height(plan, half, body, L.center(s, half, place), y, z, high, high2))

def height_law(+plan: P.Plan, +s: P.Spot, +place: P.Place, +half: Nat, +body: Nat, +answer: Maybe<&2, Nat>,
    fits: Pair(Pair(L.AtMost(1n+body, half), L.AtMost(1n+body, half)), Pair(L.AtMost(1n+body, half), L.AtMost(1n+body, half)))) ->
    L.Exactly({M.player(plan, s, place, half, body) == answer : Maybe<&2, Nat>}, L.Stands(plan, s, place, half, body, answer)):
  (one, other) = fits
  (same => %same : L.Stands(plan, s, place, half, body, _)
      right(plan, s, place, half, body, one),
    stands => only(plan, s, place, half, body, M.player(plan, s, place, half, body), answer, right(plan, s, place, half, body, other), stands))

def L.player_stands_on_the_highest_floor(plan, s, place, half, body, fits, answer):
  height_law(plan, s, place, half, body, answer, four_fits(half, body, fits))

# ---------------- The second law ----------------

def L.way_is_blocked_by_a_high_step(plan, s, ahead, half, body, fits, step):
  A.verdict(plan, s, ahead, half, body, step, N.two(Bool, Nat.is_le(1n+body, half), True{}, fits))

# ---------------- Two things the pages say ----------------

def asked_for.on(-plan: P.Plan, -s: P.Spot, -side: P.Side,
    parts: Pair(Pair(B.Yes(L.wanted(plan, s, side)), B.Yes(L.wanted(plan, s, side))), Pair(B.No(L.crossed(plan, s)), B.No(L.crossed(plan, P.next(s, side)))))) ->
    Pair(B.Yes(L.wanted(plan, s, side)), B.No(L.crossed(plan, s))):
  ((yes, _), (no, _)) = parts
  (yes, no)

def asked_for(+plan: P.Plan, +s: P.Spot, +side: P.Side, ramp: B.Yes(L.ramp(plan, s, side))) -> Pair(B.Yes(L.wanted(plan, s, side)), B.No(L.crossed(plan, s))):
  asked_for.on(plan, s, side, X.three_of(L.wanted(plan, s, side), L.crossed(plan, s), L.crossed(plan, P.next(s, side)), ramp))

def on_axis.left(+plan: P.Plan, +s: P.Spot, +one: P.Side, +other: P.Side, found: Pair(B.Yes(L.wanted(plan, s, one)), B.No(L.crossed(plan, s)))) ->
    Pair(B.Yes(L.wanted(plan, s, one) || L.wanted(plan, s, other)), B.No(L.crossed(plan, s))):
  (yes, no) = found
  (B.or_left(L.wanted(plan, s, one), L.wanted(plan, s, other), yes), no)

def on_axis.right(+plan: P.Plan, +s: P.Spot, +one: P.Side, +other: P.Side, found: Pair(B.Yes(L.wanted(plan, s, other)), B.No(L.crossed(plan, s)))) ->
    Pair(B.Yes(L.wanted(plan, s, one) || L.wanted(plan, s, other)), B.No(L.crossed(plan, s))):
  (yes, no) = found
  (B.or_right(L.wanted(plan, s, one), L.wanted(plan, s, other), yes), no)

def on_axis(+plan: P.Plan, +s: P.Spot, +one: P.Side, +other: P.Side, some: Or(B.Yes(L.ramp(plan, s, one)), B.Yes(L.ramp(plan, s, other)))) ->
    Pair(B.Yes(L.wanted(plan, s, one) || L.wanted(plan, s, other)), B.No(L.crossed(plan, s))):
  match some:
    case Inl{yes}:
      on_axis.left(plan, s, one, other, asked_for(plan, s, one, yes))
    case Inr{yes}:
      on_axis.right(plan, s, one, other, asked_for(plan, s, other, yes))

def crossing(+plan: P.Plan, +s: P.Spot, x: Pair(B.Yes(L.wanted(plan, s, P.East{}) || L.wanted(plan, s, P.West{})), B.No(L.crossed(plan, s))),
    z: Pair(B.Yes(L.wanted(plan, s, P.South{}) || L.wanted(plan, s, P.North{})), B.No(L.crossed(plan, s)))) -> Empty:
  (along_x, no) = x
  (along_z, _) = z
  O.clash(L.crossed(plan, s), no, B.and_both(L.wanted(plan, s, P.East{}) || L.wanted(plan, s, P.West{}),
    L.wanted(plan, s, P.South{}) || L.wanted(plan, s, P.North{}), along_x, along_z))

# No tile has ramps along both x and z, so `floor` in the statements never leaves one out.
def ramps_never_cross(+plan: P.Plan, +s: P.Spot, x: B.Yes(L.ramp(plan, s, P.East{}) || L.ramp(plan, s, P.West{})),
    z: B.Yes(L.ramp(plan, s, P.South{}) || L.ramp(plan, s, P.North{}))) -> Empty:
  crossing(plan, s, on_axis(plan, s, P.East{}, P.West{}, B.or_either(L.ramp(plan, s, P.East{}), L.ramp(plan, s, P.West{}), x)),
    on_axis(plan, s, P.South{}, P.North{}, B.or_either(L.ramp(plan, s, P.South{}), L.ramp(plan, s, P.North{}), z)))

def Beside(+plan: P.Plan, +s: P.Spot, +ahead: P.Side) -> Bool:
  L.on_ramp(plan, s) || L.on_ramp(plan, P.next(s, ahead))

def plain.not(+plan: P.Plan, +s: P.Spot, +ahead: P.Side, +half: Nat, +body: Nat, +step: Nat, plain: B.No(Beside(plan, s, ahead)),
    blocked: L.Blocked(plan, s, ahead, half, body, step)) -> Empty:
  (yes, _) = blocked
  O.clash(Beside(plan, s, ahead), plain, B.and_right(L.joined(plan, s, ahead), Beside(plan, s, ahead), yes))

def plain.on(+plan: P.Plan, +s: P.Spot, +ahead: P.Side, +half: Nat, +body: Nat, +step: Nat, plain: B.No(Beside(plan, s, ahead)),
    exact: L.Exactly(B.Yes(M.blocked(plan, s, ahead, half, body, step)), L.Blocked(plan, s, ahead, half, body, step)),
    verdict: Or(B.Yes(M.blocked(plan, s, ahead, half, body, step)), B.No(M.blocked(plan, s, ahead, half, body, step)))) -> B.No(M.blocked(plan, s, ahead, half, body, step)):
  match verdict:
    case Inl{yes}:
      Empty.absurd(B.No(M.blocked(plan, s, ahead, half, body, step)), plain.not(plan, s, ahead, half, body, step, plain, Pair.fst(
        B.Yes(M.blocked(plan, s, ahead, half, body, step)) -> L.Blocked(plan, s, ahead, half, body, step),
        L.Blocked(plan, s, ahead, half, body, step) -> B.Yes(M.blocked(plan, s, ahead, half, body, step)), exact)(yes)))
    case Inr{no}:
      no

# A plain step has no limit of its own: without a ramp on either tile the way is never blocked.
def plain_way_is_open(+plan: P.Plan, +s: P.Spot, +ahead: P.Side, +half: Nat, +body: Nat, fits: L.AtMost(1n+body, half), +step: Nat,
    plain: B.No(Beside(plan, s, ahead))) -> B.No(M.blocked(plan, s, ahead, half, body, step)):
  plain.on(plan, s, ahead, half, body, step, plain, L.way_is_blocked_by_a_high_step(plan, s, ahead, half, body, fits, step),
    B.either(M.blocked(plan, s, ahead, half, body, step)))
