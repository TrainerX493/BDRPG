import Base
import ../../highest-support-162/order.bend as O
import ../map.bend as P
import ../statements.bend as L
import ./numbers.bend as N
import ./logic.bend as B

# A way is joined, and a ramp on it wanted, the same from both ends.

def And6(-a: Bool, -b: Bool, -c: Bool, -d: Bool, -e: Bool, -f: Bool) -> Type:
  Pair(B.Yes(a), Pair(B.Yes(b), Pair(B.Yes(c), Pair(B.Yes(d), Pair(B.Yes(e), B.Yes(f))))))

def and6(a: Bool, b: Bool, c: Bool, d: Bool, e: Bool, f: Bool, all: B.Yes(a && b && c && d && e && f)) -> And6(a, b, c, d, e, f):
  match a b c d e f:
    case True{} True{} True{} True{} True{} True{}:
      ({==}, ({==}, ({==}, ({==}, ({==}, {==})))))
    case True{} True{} True{} True{} True{} False{}:
      Empty.absurd(And6(True{}, True{}, True{}, True{}, True{}, False{}), O.false_not_true(all))
    case True{} True{} True{} True{} False{} f:
      Empty.absurd(And6(True{}, True{}, True{}, True{}, False{}, f), O.false_not_true(all))
    case True{} True{} True{} False{} e f:
      Empty.absurd(And6(True{}, True{}, True{}, False{}, e, f), O.false_not_true(all))
    case True{} True{} False{} d e f:
      Empty.absurd(And6(True{}, True{}, False{}, d, e, f), O.false_not_true(all))
    case True{} False{} c d e f:
      Empty.absurd(And6(True{}, False{}, c, d, e, f), O.false_not_true(all))
    case False{} b c d e f:
      Empty.absurd(And6(False{}, b, c, d, e, f), O.false_not_true(all))

def six(-a: Bool, -b: Bool, -c: Bool, -d: Bool, -e: Bool, -f: Bool, all: And6(a, b, c, d, e, f)) -> B.Yes(a && b && c && d && e && f):
  (one, (two, (three, (four, (five, last))))) = all
  %Equal.sym(Bool, a, True{}, one) : B.Yes(_ && b && c && d && e && f)
  %Equal.sym(Bool, b, True{}, two) : B.Yes(_ && c && d && e && f)
  %Equal.sym(Bool, c, True{}, three) : B.Yes(_ && d && e && f)
  %Equal.sym(Bool, d, True{}, four) : B.Yes(_ && e && f)
  %Equal.sym(Bool, e, True{}, five) : B.Yes(_ && f)
  last

def close(+plan: P.Plan, h: Nat, k: Nat) -> Bool:
  P.Plan{_, _, _, reach, _} = plan
  Nat.is_le(h, Nat.add(k, reach))

def Joined(-plan: P.Plan, -s: P.Spot, -n: P.Spot, -in: Bool, -wall: Bool) -> Type:
  And6(in, P.painted(plan, s), P.painted(plan, n), Bool.not(wall),
    close(plan, P.height(plan, s), P.height(plan, n)), close(plan, P.height(plan, n), P.height(plan, s)))

def joined_parts(+plan: P.Plan, +s: P.Spot, +side: P.Side, yes: B.Yes(L.joined(plan, s, side))) ->
    Joined(plan, s, P.next(s, side), P.inside(s, side), P.walled(plan, s, side)):
  match plan:
    case P.Plan{+tiles, +walls, +finishes, +reach, +steep}:
      +plan = {P.Plan{tiles, walls, finishes, reach, steep} : P.Plan}
      +n = P.next(s, side)
      and6(P.inside(s, side), P.painted(plan, s), P.painted(plan, n), Bool.not(P.walled(plan, s, side)),
        close(plan, P.height(plan, s), P.height(plan, n)), close(plan, P.height(plan, n), P.height(plan, s)), yes)

def joined_from(plan: P.Plan, -s: P.Spot, -side: P.Side,
    all: Joined(plan, s, P.next(s, side), P.inside(s, side), P.walled(plan, s, side))) -> B.Yes(L.joined(plan, s, side)):
  match plan:
    case P.Plan{+tiles, +walls, +finishes, +reach, +steep}:
      -plan = {P.Plan{tiles, walls, finishes, reach, steep} : P.Plan}
      -n = P.next(s, side)
      six(P.inside(s, side), P.painted(plan, s), P.painted(plan, n), Bool.not(P.walled(plan, s, side)),
        close(plan, P.height(plan, s), P.height(plan, n)), close(plan, P.height(plan, n), P.height(plan, s)), all)

def walled_back(plan: P.Plan, +s: P.Spot, side: P.Side, home: {P.next(P.next(s, side), P.opposite(side)) == s : P.Spot}) ->
    {P.walled(plan, P.next(s, side), P.opposite(side)) == P.walled(plan, s, side) : Bool}:
  match plan side:
    case P.Plan{_, +walls, _, _, _} P.East{}:
      Equal.cong(P.Spot, Bool, at => P.has_wall(walls, P.Line{at, True{}}), P.next(P.next(s, P.East{}), P.West{}), s, home)
    case P.Plan{_, +walls, _, _, _} P.South{}:
      Equal.cong(P.Spot, Bool, at => P.has_wall(walls, P.Line{at, False{}}), P.next(P.next(s, P.South{}), P.North{}), s, home)
    case P.Plan{_, _, _, _, _} P.West{}:
      {==}
    case P.Plan{_, _, _, _, _} P.North{}:
      {==}

def joined_back.at(+plan: P.Plan, +s: P.Spot, +side: P.Side,
    home: Pair({P.next(P.next(s, side), P.opposite(side)) == s : P.Spot}, {P.next(P.next(s, side), P.opposite(side)) == s : P.Spot}),
    parts: Joined(plan, s, P.next(s, side), P.inside(s, side), P.walled(plan, s, side))) ->
    B.Yes(L.joined(plan, P.next(s, side), P.opposite(side))):
  (one, other) = home
  (_, (here, (there, (open, (down, up))))) = parts
  +n = P.next(s, side)
  joined_from(plan, n, P.opposite(side),
    %Equal.sym(P.Spot, P.next(n, P.opposite(side)), s, one) : Joined(plan, n, _, P.inside(n, P.opposite(side)), P.walled(plan, n, P.opposite(side)))
    %Equal.sym(Bool, P.walled(plan, n, P.opposite(side)), P.walled(plan, s, side), walled_back(plan, s, side, other)) :
      Joined(plan, n, s, P.inside(n, P.opposite(side)), _)
      (B.inside_back(s, side), (there, (here, (open, (up, down))))))

def inside_of(+plan: P.Plan, +s: P.Spot, +side: P.Side, joined: B.Yes(L.joined(plan, s, side))) -> B.Yes(P.inside(s, side)):
  +n = P.next(s, side)
  Pair.fst(B.Yes(P.inside(s, side)), Pair(B.Yes(P.painted(plan, s)), Pair(B.Yes(P.painted(plan, n)), Pair(B.Yes(Bool.not(P.walled(plan, s, side))),
    Pair(B.Yes(close(plan, P.height(plan, s), P.height(plan, n))), B.Yes(close(plan, P.height(plan, n), P.height(plan, s))))))),
    joined_parts(plan, s, side, joined))

def home(+plan: P.Plan, +s: P.Spot, +side: P.Side, joined: B.Yes(L.joined(plan, s, side))) ->
    {P.next(P.next(s, side), P.opposite(side)) == s : P.Spot}:
  B.home(s, side, inside_of(plan, s, side, joined))

def joined_back.two(+plan: P.Plan, +s: P.Spot, +side: P.Side, joined: Pair(B.Yes(L.joined(plan, s, side)), B.Yes(L.joined(plan, s, side)))) ->
    B.Yes(L.joined(plan, P.next(s, side), P.opposite(side))):
  (one, other) = joined
  joined_back.at(plan, s, side, N.two(P.Spot, P.next(P.next(s, side), P.opposite(side)), s, home(plan, s, side, one)),
    joined_parts(plan, s, side, other))

def joined_back(+plan: P.Plan, +s: P.Spot, +side: P.Side, joined: B.Yes(L.joined(plan, s, side))) ->
    B.Yes(L.joined(plan, P.next(s, side), P.opposite(side))):
  joined_back.two(plan, s, side, N.two(Bool, L.joined(plan, s, side), True{}, joined))
