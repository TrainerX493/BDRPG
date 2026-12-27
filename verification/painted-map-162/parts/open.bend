import Base
import ../map.bend as P
import ../subject.bend as M
import ../statements.bend as L
import ./facts.bend as F
import ./logic.bend as B
import ./sides.bend as I
import ./ramps.bend as R
import ./way.bend as V
import ./walk.bend as K
import ./linear.bend as A
import ./clear.bend as C
import ./sweep.bend as W

# The model finds a way open exactly when the two tiles are joined.

def body_sweep(+plan: P.Plan, +s: P.Spot, +ahead: P.Side, +half: Nat, +body: Nat, +tall: Nat) -> Bool:
  M.sweep(Nat.add(half, half), plan, M.ramps(plan), K.first_spot(s, ahead), M.along_x(ahead), M.first(plan, M.ramps(plan), s, ahead, half, body), M.second(plan, M.ramps(plan), s, ahead, half, body), half, body, tall)

def swept(+plan: P.Plan, +s: P.Spot, +ahead: P.Side, +half: Nat, +body: Nat, +tall: Nat, +fits: F.Le(1n+body, half), +inside: F.Yes(P.inside(s, ahead))) -> F.Yes(body_sweep(plan, s, ahead, half, body, tall)):
  +x = M.along_x(ahead)
  +a = K.count(s, ahead)
  +b = K.line_of(s, ahead)
  +w = Nat.add(half, half)
  %Equal.sym(P.Spot, K.first_spot(s, ahead), V.tile_spot(x, False{}, a, b), K.first_is(s, ahead, F.true(P.inside(s, ahead), inside))) :
    F.Yes(M.sweep(w, plan, M.ramps(plan), _, x, K.tile_at(plan, _, x, 0n, half, body), K.tile_at(plan, K.second_spot(s, ahead), x, w, half, body), half, body, tall))
  %Equal.sym(P.Spot, K.second_spot(s, ahead), V.tile_spot(x, True{}, a, b), K.second_is(s, ahead, F.true(P.inside(s, ahead), inside))) :
    F.Yes(M.sweep(w, plan, M.ramps(plan), V.tile_spot(x, False{}, a, b), x, K.tile_at(plan, V.tile_spot(x, False{}, a, b), x, 0n, half, body), K.tile_at(plan, _, x, w, half, body), half, body, tall))
  W.sweep(w, plan, x, a, b, half, body, tall, fits, A.refl(w))

def linked(b: Bool, -plan: P.Plan, -s: P.Spot, -ahead: P.Side, -half: Nat, -body: Nat, -tall: Nat, open: B.Yes(M.open_way(b, plan, M.ramps(plan), s, ahead, half, body, tall))) -> B.Yes(b):
  match b:
    case True{}:
      {==}
    case False{}:
      open

def open_joined(+plan: P.Plan, +s: P.Spot, +ahead: P.Side, +half: Nat, +body: Nat, +tall: Nat, open: B.Yes(M.open(plan, s, ahead, half, body, tall))) -> B.Yes(L.joined(plan, s, ahead)):
  %R.link(plan, s, ahead) : B.Yes(_)
  linked(M.link(plan, s, ahead), plan, s, ahead, half, body, tall, open)

def joined_open(+plan: P.Plan, +s: P.Spot, +ahead: P.Side, +half: Nat, +body: Nat, +tall: Nat, +fits: F.Le(1n+body, half), +joined: F.Yes(L.joined(plan, s, ahead))) -> B.Yes(M.open(plan, s, ahead, half, body, tall)):
  +inside = F.yes(P.inside(s, ahead), I.inside_of(plan, s, ahead, F.true(L.joined(plan, s, ahead), joined)))
  %Equal.sym(Bool, M.link(plan, s, ahead), L.joined(plan, s, ahead), R.link(plan, s, ahead)) : B.Yes(M.open_way(_, plan, M.ramps(plan), s, ahead, half, body, tall))
  %Equal.sym(Bool, L.joined(plan, s, ahead), True{}, F.true(L.joined(plan, s, ahead), joined)) : B.Yes(M.open_way(_, plan, M.ramps(plan), s, ahead, half, body, tall))
  F.true(body_sweep(plan, s, ahead, half, body, tall), swept(plan, s, ahead, half, body, tall, fits, inside))

# The second law.
def ways(+plan: P.Plan, +s: P.Spot, +ahead: P.Side, +half: Nat, +body: Nat, +fits: F.Le(1n+body, half), +tall: Nat) ->
    Pair(L.Exactly({M.open(plan, s, ahead, half, body, tall) == True{} : Bool}, {L.joined(plan, s, ahead) == True{} : Bool}),
      {L.joined(plan, s, ahead) == True{} : Bool} -> L.Clear(plan, s, ahead, half, body, tall)):
  ((open => open_joined(plan, s, ahead, half, body, tall, open), joined => joined_open(plan, s, ahead, half, body, tall, fits, F.yes(L.joined(plan, s, ahead), joined))),
    _ => C.clear(plan, s, ahead, half, body, tall))
