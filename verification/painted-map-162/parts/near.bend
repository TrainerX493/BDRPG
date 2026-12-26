import Base
import ../../highest-support-162/order.bend as O
import ../map.bend as P
import ../subject.bend as M
import ../statements.bend as L
import ./facts.bend as F
import ./linear.bend as A
import ./algebra.bend as G
import ./numbers.bend as N
import ./logic.bend as B
import ./sides.bend as D
import ./ramps.bend as R
import ./kept.bend as E
import ./lines.bend as I
import ./paint.bend as C
import ./corner.bend as K

# How far apart joined tiles, and tiles with a ramp between them, can be.

def reach_of(plan: P.Plan) -> Nat:
  P.Plan{_, _, _, reach, _} = plan
  reach

# The most that a ramp rises.
def most(+plan: P.Plan) -> Nat:
  Nat.min(reach_of(plan), C.steep_of(plan))

def Within(+h: Nat, +k: Nat, +d: Nat) -> Data:
  F.Both(F.Le(h, Nat.add(k, d)), F.Le(k, Nat.add(h, d)))

def joined_near.end(plan: P.Plan, +h: Nat, +k: Nat, one: B.Yes(D.close(plan, h, k)), other: B.Yes(D.close(plan, k, h))) -> Within(h, k, reach_of(plan)):
  match plan:
    case P.Plan{_, _, _, +reach, _}:
      (F.yes(Nat.is_le(h, Nat.add(k, reach)), one), F.yes(Nat.is_le(k, Nat.add(h, reach)), other))

def joined_near.on(+plan: P.Plan, +s: P.Spot, +n: P.Spot, -inside: Bool, -wall: Bool, parts: D.Joined(plan, s, n, inside, wall)) -> Within(P.height(plan, s), P.height(plan, n), reach_of(plan)):
  (_, (_, (_, (_, (one, other))))) = parts
  joined_near.end(plan, P.height(plan, s), P.height(plan, n), one, other)

def joined_near(+plan: P.Plan, +s: P.Spot, +side: P.Side, +yes: F.Yes(L.joined(plan, s, side))) -> Within(P.height(plan, s), P.height(plan, P.next(s, side)), reach_of(plan)):
  joined_near.on(plan, s, P.next(s, side), P.inside(s, side), P.walled(plan, s, side), D.joined_parts(plan, s, side, F.true(L.joined(plan, s, side), yes)))

# ---------------- A ramp ----------------

def low_end(plan: P.Plan, +s: P.Spot, +side: P.Side, yes: B.Yes(R.low_enough(plan, s, side))) -> F.Le(P.height(plan, P.next(s, side)), Nat.add(P.height(plan, s), C.steep_of(plan))):
  match plan:
    case P.Plan{+tiles, +walls, +finishes, +reach, +steep}:
      +plan = {P.Plan{tiles, walls, finishes, reach, steep} : P.Plan}
      F.yes(Nat.is_le(P.height(plan, P.next(s, side)), Nat.add(P.height(plan, s), steep)), yes)

def asks_near.end(+plan: P.Plan, +s: P.Spot, +side: P.Side, parts: B.And4(P.smooth(plan, s), L.uphill(plan, s, side), Nat.is_eq(L.ways_up(plan, s), 1n), R.low_enough(plan, s, side))) ->
    Within(P.height(plan, s), P.height(plan, P.next(s, side)), C.steep_of(plan)):
  (_, (up, (_, low))) = parts
  +h = P.height(plan, s)
  +k = P.height(plan, P.next(s, side))
  +d = C.steep_of(plan)
  +less = F.yes(Nat.is_le(1n+h, k), N.lt_le(h, k, B.and_right(L.joined(plan, s, side), R.higher(plan, s, side), up)))
  (A.le([k, d, h], [A.Hint{G.L{1n}, G.A{G.L{1n}, G.V{2n}}, G.V{0n}}], G.V{2n}, G.A{G.V{0n}, G.V{1n}}, 0n, G.A{G.L{1n}, G.V{1n}}, (less, Unit{}), {==}),
    low_end(plan, s, side, low))

def asks_near(+plan: P.Plan, +s: P.Spot, +side: P.Side, asks: B.Yes(L.asks(plan, s, side))) -> Within(P.height(plan, s), P.height(plan, P.next(s, side)), C.steep_of(plan)):
  asks_near.end(plan, s, side, R.parts(plan, s, side, asks))

def turned(+h: Nat, +k: Nat, +d: Nat, near: Within(h, k, d)) -> Within(k, h, d):
  (one, other) = near
  (other, one)

def wanted_near.on(+plan: P.Plan, +s: P.Spot, +side: P.Side, home: E.Home(s, side), some: Or(B.Yes(L.asks(plan, s, side)), B.Yes(L.asks(plan, P.next(s, side), P.opposite(side))))) ->
    Within(P.height(plan, s), P.height(plan, P.next(s, side)), C.steep_of(plan)):
  match some:
    case Inl{asks}:
      asks_near(plan, s, side, asks)
    case Inr{asks}:
      +n = P.next(s, side)
      %home : Within(P.height(plan, _), P.height(plan, n), C.steep_of(plan))
      turned(P.height(plan, n), P.height(plan, P.next(n, P.opposite(side))), C.steep_of(plan), asks_near(plan, n, P.opposite(side), asks))

def wanted_near(+plan: P.Plan, +s: P.Spot, +side: P.Side, wanted: Pair(B.Yes(L.wanted(plan, s, side)), B.Yes(L.wanted(plan, s, side)))) ->
    Within(P.height(plan, s), P.height(plan, P.next(s, side)), C.steep_of(plan)):
  (one, other) = wanted
  +asks = L.asks(plan, s, side)
  +back = L.asks(plan, P.next(s, side), P.opposite(side))
  wanted_near.on(plan, s, side, D.home(plan, s, side, B.and_left(L.joined(plan, s, side), asks || back, one)), B.or_either(asks, back, B.and_right(L.joined(plan, s, side), asks || back, other)))

def smoothed_near(+plan: P.Plan, +s: P.Spot, +side: P.Side, yes: B.Yes(L.smoothed(plan, s, side))) -> Within(P.height(plan, s), P.height(plan, P.next(s, side)), C.steep_of(plan)):
  +a = L.wanted(plan, s, side)
  +b = Bool.not(L.crossed(plan, s))
  +c = Bool.not(L.crossed(plan, P.next(s, side)))
  wanted_near(plan, s, side, N.two(Bool, a, True{}, B.and_left(a, b, B.and_left(a && b, c, yes))))

def slopes_near.end(-j: Bool, -e: Bool, -h: Nat, -k: Nat, +d: Nat, parts: B.And4(j, e, Nat.is_le(h, Nat.add(k, d)), Nat.is_le(k, Nat.add(h, d)))) -> Pair(L.AtMost(h, Nat.add(k, d)), L.AtMost(k, Nat.add(h, d))):
  (_, (_, (one, other))) = parts
  (one, other)

def data_near(+h: Nat, +k: Nat, +d: Nat, both: Pair(L.AtMost(h, Nat.add(k, d)), L.AtMost(k, Nat.add(h, d)))) -> Within(h, k, d):
  (one, other) = both
  (F.yes(Nat.is_le(h, Nat.add(k, d)), one), F.yes(Nat.is_le(k, Nat.add(h, d)), other))

def slopes_near(plan: P.Plan, +s: P.Spot, +side: P.Side, yes: B.Yes(L.slopes(plan, s, side))) -> Within(P.height(plan, s), P.height(plan, P.next(s, side)), C.steep_of(plan)):
  match plan:
    case P.Plan{+tiles, +walls, +finishes, +reach, +steep}:
      +plan = {P.Plan{tiles, walls, finishes, reach, steep} : P.Plan}
      +h = P.height(plan, s)
      +k = P.height(plan, P.next(s, side))
      data_near(h, k, steep, slopes_near.end(L.joined(plan, s, side), Bool.not(Nat.is_eq(h, k)), h, k, steep,
        B.and4(L.joined(plan, s, side), Bool.not(Nat.is_eq(h, k)), Nat.is_le(h, Nat.add(k, steep)), Nat.is_le(k, Nat.add(h, steep)), yes)))

def ramp_near.on(f: Maybe<&2, Bool>, +plan: P.Plan, +s: P.Spot, +side: P.Side, yes: B.Yes(L.chosen(f, L.slopes(plan, s, side), L.smoothed(plan, s, side)))) ->
    Within(P.height(plan, s), P.height(plan, P.next(s, side)), C.steep_of(plan)):
  match f:
    case None{}:
      smoothed_near(plan, s, side, yes)
    case Some{True{}}:
      slopes_near(plan, s, side, yes)
    case Some{False{}}:
      Empty.absurd(Within(P.height(plan, s), P.height(plan, P.next(s, side)), C.steep_of(plan)), O.false_not_true(yes))

def pick_le(+x: Nat, +y: Nat, +c: Nat, +d: Nat, +xc: F.Le(x, Nat.add(y, c)), +xd: F.Le(x, Nat.add(y, d)), e: Or({Nat.min(c, d) == c : Nat}, {Nat.min(c, d) == d : Nat})) -> F.Le(x, Nat.add(y, Nat.min(c, d))):
  match e:
    case Inl{e}:
      %Equal.sym(Nat, Nat.min(c, d), c, e) : F.Le(x, Nat.add(y, _))
      xc
    case Inr{e}:
      %Equal.sym(Nat, Nat.min(c, d), d, e) : F.Le(x, Nat.add(y, _))
      xd

def min_step(-m: Nat, -a: Nat, -b: Nat, r: Or({m == a : Nat}, {m == b : Nat})) -> Or({1n+m == 1n+a : Nat}, {1n+m == 1n+b : Nat}):
  match r:
    case Inl{e}:
      Inl{Equal.cong(Nat, Nat, x => 1n+x, m, a, e)}
    case Inr{e}:
      Inr{Equal.cong(Nat, Nat, x => 1n+x, m, b, e)}

def min_pick(+c: Nat, +d: Nat) -> Or({Nat.min(c, d) == c : Nat}, {Nat.min(c, d) == d : Nat}):
  match c d:
    case 0n _:
      Inl{{==}}
    case 1n+p 0n:
      Inr{{==}}
    case 1n+p 1n+q:
      min_step(Nat.min(p, q), p, q, min_pick(p, q))

def both_near.on(+h: Nat, +k: Nat, +c: Nat, +d: Nat, +a: F.Le(h, Nat.add(k, c)), +b: F.Le(k, Nat.add(h, c)), other: Within(h, k, d)) -> Within(h, k, Nat.min(c, d)):
  (+e, +f) = other
  (pick_le(h, k, c, d, a, e, min_pick(c, d)), pick_le(k, h, c, d, b, f, min_pick(c, d)))

def both_near(+h: Nat, +k: Nat, +c: Nat, +d: Nat, one: Within(h, k, c), other: Within(h, k, d)) -> Within(h, k, Nat.min(c, d)):
  (+a, +b) = one
  both_near.on(h, k, c, d, a, b, other)

# From tile to tile a ramp goes up or down by at most `most`.
def ramp_near(+plan: P.Plan, +s: P.Spot, +side: P.Side, +yes: F.Yes(L.ramp(plan, s, side))) -> Within(P.height(plan, s), P.height(plan, P.next(s, side)), most(plan)):
  +ramp = L.ramp(plan, s, side)
  both_near(P.height(plan, s), P.height(plan, P.next(s, side)), reach_of(plan), C.steep_of(plan),
    joined_near(plan, s, side, F.yes(L.joined(plan, s, side), C.ramp_joined(plan, s, side, F.true(ramp, yes)))),
    ramp_near.on(P.finish(plan, s, side), plan, s, side, F.true(ramp, yes)))

# The two tiles agree that there is a ramp between them.
def ramp_back(+plan: P.Plan, +s: P.Spot, +side: P.Side, +inside: F.Yes(P.inside(s, side))) -> {L.ramp(plan, P.next(s, side), P.opposite(side)) == L.ramp(plan, s, side) : Bool}:
  +n = P.next(s, side)
  +o = P.opposite(side)
  %C.ramp(plan, s, side) : {L.ramp(plan, n, o) == _ : Bool}
  %C.ramp(plan, n, o) : {_ == M.rises(M.ramps(plan), s, side) : Bool}
  %Equal.sym(P.Line, P.line(n, o), P.line(s, side), I.line_back(s, side, B.home(s, side, F.true(P.inside(s, side), inside)))) :
    {P.inside(n, o) && M.crossing(M.ramps(plan), _) == M.rises(M.ramps(plan), s, side) : Bool}
  %Equal.sym(Bool, P.inside(n, o), True{}, B.inside_back(s, side)) : {_ && M.crossing(M.ramps(plan), P.line(s, side)) == M.rises(M.ramps(plan), s, side) : Bool}
  %Equal.sym(Bool, P.inside(s, side), True{}, F.true(P.inside(s, side), inside)) : {M.crossing(M.ramps(plan), P.line(s, side)) == _ && M.crossing(M.ramps(plan), P.line(s, side)) : Bool}
  {==}
