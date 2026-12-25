import Base
import ../highest-support-162/order.bend as O
import ./map.bend as P
import ./subject.bend as M
import ./statements.bend as L
import ./numbers.bend as N
import ./logic.bend as B
import ./ramps.bend as R
import ./listed.bend as I
import ./sides.bend as D

# A list of ramps and a rule for sides agree when every ramp on the list fits the rule from
# both of its ends, and every side that fits the rule has its ramp on the list. The two
# pairs used here are all the ramps with `wanted`, and the kept ones with `ramp`.

def rule(+plan: P.Plan, kept: Bool, +s: P.Spot, +side: P.Side) -> Bool:
  Bool.pick(Bool, kept, L.ramp(plan, s, side), L.wanted(plan, s, side))

def Fits(+plan: P.Plan, +kept: Bool, r: M.Ramp) -> Type:
  M.Ramp{+low, +up} = r
  Pair(B.Yes(rule(plan, kept, low, up)), B.Yes(rule(plan, kept, P.next(low, up), P.opposite(up))))

def OnList(+s: P.Spot, +side: P.Side, +rs: List<&2, M.Ramp>) -> Type:
  Or(I.In(M.Ramp{s, side}, rs), I.In(M.Ramp{P.next(s, side), P.opposite(side)}, rs))

def Agree(+plan: P.Plan, +kept: Bool, +rs: List<&2, M.Ramp>) -> Type:
  Pair(@r: M.Ramp -> I.In(r, rs) -> Fits(plan, kept, r),
    @s: P.Spot -> @side: P.Side -> B.Yes(rule(plan, kept, s, side)) -> OnList(s, side, rs))

# ---------------- Which ramps meet a tile ----------------

def on_axis(side: P.Side, x_axis: Bool) -> Bool:
  M.same(M.along_x(side), x_axis)

def Touches(-low: P.Spot, -up: P.Side, -s: P.Spot) -> Type:
  Or({low == s : P.Spot}, {P.next(low, up) == s : P.Spot})

# A ramp from the list that meets this tile.
def Met(+rs: List<&2, M.Ramp>, +s: P.Spot, +x_axis: Bool) -> Type:
  Exists(P.Spot, low => Exists(P.Side, up =>
    Pair(I.In(M.Ramp{low, up}, rs), Pair(B.Yes(on_axis(up, x_axis)), Touches(low, up, s)))))

def met_later(-r: M.Ramp, -rest: List<&2, M.Ramp>, -s: P.Spot, -x_axis: Bool, met: Met(rest, s, x_axis)) -> Met(r <> rest, s, x_axis):
  (low, (up, (in, more))) = met
  (low, (up, (Inr{in}, more)))

def touches(+low: P.Spot, +up: P.Side, +s: P.Spot, yes: Or(B.Yes(P.same_spot(low, s)), B.Yes(P.same_spot(P.next(low, up), s)))) -> Touches(low, up, s):
  match yes:
    case Inl{e}:
      Inl{B.same_spot(low, s, e)}
    case Inr{e}:
      Inr{B.same_spot(P.next(low, up), s, e)}

def met_here(+low: P.Spot, +up: P.Side, -rest: List<&2, M.Ramp>, +s: P.Spot, +x_axis: Bool,
    yes: Pair(B.Yes(on_axis(up, x_axis) && (P.same_spot(low, s) || P.same_spot(P.next(low, up), s))),
      B.Yes(on_axis(up, x_axis) && (P.same_spot(low, s) || P.same_spot(P.next(low, up), s))))) -> Met(M.Ramp{low, up} <> rest, s, x_axis):
  (one, other) = yes
  (low, (up, (Inl{{==}}, (B.and_left(on_axis(up, x_axis), P.same_spot(low, s) || P.same_spot(P.next(low, up), s), one),
    touches(low, up, s, B.or_either(P.same_spot(low, s), P.same_spot(P.next(low, up), s),
      B.and_right(on_axis(up, x_axis), P.same_spot(low, s) || P.same_spot(P.next(low, up), s), other)))))))

def met.either(+low: P.Spot, +up: P.Side, +rest: List<&2, M.Ramp>, +s: P.Spot, +x_axis: Bool,
    yes: Or(B.Yes(on_axis(up, x_axis) && (P.same_spot(low, s) || P.same_spot(P.next(low, up), s))), B.Yes(M.meets(rest, s, x_axis))),
    later: B.Yes(M.meets(rest, s, x_axis)) -> Met(rest, s, x_axis)) -> Met(M.Ramp{low, up} <> rest, s, x_axis):
  match yes:
    case Inl{e}:
      met_here(low, up, rest, s, x_axis, N.two(Bool, on_axis(up, x_axis) && (P.same_spot(low, s) || P.same_spot(P.next(low, up), s)), True{}, e))
    case Inr{e}:
      met_later(M.Ramp{low, up}, rest, s, x_axis, later(e))

def met(rs: List<&2, M.Ramp>, +s: P.Spot, +x_axis: Bool, yes: B.Yes(M.meets(rs, s, x_axis))) -> Met(rs, s, x_axis):
  match rs:
    case Nil{}:
      Empty.absurd(Met(Nil{}, s, x_axis), O.false_not_true(yes))
    case Con{M.Ramp{+low, +up}, +rest}:
      met.either(low, up, rest, s, x_axis, B.or_either(on_axis(up, x_axis) && (P.same_spot(low, s) || P.same_spot(P.next(low, up), s)),
        M.meets(rest, s, x_axis), yes), met(rest, s, x_axis))

def touching(+low: P.Spot, +up: P.Side, +s: P.Spot, touch: Touches(low, up, s)) -> B.Yes(P.same_spot(low, s) || P.same_spot(P.next(low, up), s)):
  match touch:
    case Inl{e}:
      B.or_left(P.same_spot(low, s), P.same_spot(P.next(low, up), s), B.spots_same(low, s, e))
    case Inr{e}:
      B.or_right(P.same_spot(low, s), P.same_spot(P.next(low, up), s), B.spots_same(P.next(low, up), s, e))

def first_meets(r: M.Ramp, +s: P.Spot, +x_axis: Bool) -> Bool:
  M.Ramp{+low, +up} = r
  on_axis(up, x_axis) && (P.same_spot(low, s) || P.same_spot(P.next(low, up), s))

def meets(rs: List<&2, M.Ramp>, +low: P.Spot, +up: P.Side, +s: P.Spot, +x_axis: Bool, in: I.In(M.Ramp{low, up}, rs),
    axis: B.Yes(on_axis(up, x_axis)), touch: Touches(low, up, s)) -> B.Yes(M.meets(rs, s, x_axis)):
  match rs:
    case Nil{}:
      Empty.absurd(B.Yes(M.meets(Nil{}, s, x_axis)), in)
    case Con{M.Ramp{+a, +b}, +rest}:
      match in:
        case Inl{e}:
          B.or_left(first_meets(M.Ramp{a, b}, s, x_axis), M.meets(rest, s, x_axis),
            %Equal.sym(M.Ramp, M.Ramp{a, b}, M.Ramp{low, up}, e) : B.Yes(first_meets(_, s, x_axis))
              B.and_both(on_axis(up, x_axis), P.same_spot(low, s) || P.same_spot(P.next(low, up), s), axis, touching(low, up, s, touch)))
        case Inr{later}:
          B.or_right(first_meets(M.Ramp{a, b}, s, x_axis), M.meets(rest, s, x_axis), meets(rest, low, up, s, x_axis, later, axis, touch))

# ---------------- The same answer as the rule ----------------

def rule_joined(+plan: P.Plan, kept: Bool, +s: P.Spot, +side: P.Side, yes: B.Yes(rule(plan, kept, s, side))) -> B.Yes(L.joined(plan, s, side)):
  match kept:
    case True{}:
      B.and_left(L.joined(plan, s, side), L.asks(plan, s, side) || L.asks(plan, P.next(s, side), P.opposite(side)),
        B.and_left(L.wanted(plan, s, side), Bool.not(L.crossed(plan, s)),
          B.and_left(L.wanted(plan, s, side) && Bool.not(L.crossed(plan, s)), Bool.not(L.crossed(plan, P.next(s, side))), yes)))
    case False{}:
      B.and_left(L.joined(plan, s, side), L.asks(plan, s, side) || L.asks(plan, P.next(s, side), P.opposite(side)), yes)

def axis_rule(+plan: P.Plan, +kept: Bool, +s: P.Spot, x_axis: Bool) -> Bool:
  Bool.pick(Bool, x_axis, rule(plan, kept, s, P.East{}) || rule(plan, kept, s, P.West{}),
    rule(plan, kept, s, P.South{}) || rule(plan, kept, s, P.North{}))

def axis_from(+plan: P.Plan, +kept: Bool, +s: P.Spot, side: P.Side, x_axis: Bool, axis: B.Yes(on_axis(side, x_axis)),
    yes: B.Yes(rule(plan, kept, s, side))) -> B.Yes(axis_rule(plan, kept, s, x_axis)):
  match side x_axis:
    case P.East{} True{}:
      B.or_left(rule(plan, kept, s, P.East{}), rule(plan, kept, s, P.West{}), yes)
    case P.West{} True{}:
      B.or_right(rule(plan, kept, s, P.East{}), rule(plan, kept, s, P.West{}), yes)
    case P.South{} False{}:
      B.or_left(rule(plan, kept, s, P.South{}), rule(plan, kept, s, P.North{}), yes)
    case P.North{} False{}:
      B.or_right(rule(plan, kept, s, P.South{}), rule(plan, kept, s, P.North{}), yes)
    case P.East{} False{}:
      Empty.absurd(B.Yes(axis_rule(plan, kept, s, False{})), O.false_not_true(axis))
    case P.West{} False{}:
      Empty.absurd(B.Yes(axis_rule(plan, kept, s, False{})), O.false_not_true(axis))
    case P.South{} True{}:
      Empty.absurd(B.Yes(axis_rule(plan, kept, s, True{})), O.false_not_true(axis))
    case P.North{} True{}:
      Empty.absurd(B.Yes(axis_rule(plan, kept, s, True{})), O.false_not_true(axis))

def AxisSide(+plan: P.Plan, +kept: Bool, +s: P.Spot, +x_axis: Bool) -> Type:
  Exists(P.Side, side => Pair(B.Yes(on_axis(side, x_axis)), B.Yes(rule(plan, kept, s, side))))

def pick_side(+plan: P.Plan, +kept: Bool, +s: P.Spot, +x_axis: Bool, +a: P.Side, +b: P.Side,
    on_a: B.Yes(on_axis(a, x_axis)), on_b: B.Yes(on_axis(b, x_axis)),
    yes: Or(B.Yes(rule(plan, kept, s, a)), B.Yes(rule(plan, kept, s, b)))) -> AxisSide(plan, kept, s, x_axis):
  match yes:
    case Inl{e}:
      (a, (on_a, e))
    case Inr{e}:
      (b, (on_b, e))

def axis_side(+plan: P.Plan, +kept: Bool, +s: P.Spot, x_axis: Bool, yes: B.Yes(axis_rule(plan, kept, s, x_axis))) -> AxisSide(plan, kept, s, x_axis):
  match x_axis:
    case True{}:
      pick_side(plan, kept, s, True{}, P.East{}, P.West{}, {==}, {==}, B.or_either(rule(plan, kept, s, P.East{}), rule(plan, kept, s, P.West{}), yes))
    case False{}:
      pick_side(plan, kept, s, False{}, P.South{}, P.North{}, {==}, {==}, B.or_either(rule(plan, kept, s, P.South{}), rule(plan, kept, s, P.North{}), yes))

def turn_axis(side: P.Side, x_axis: Bool, axis: B.Yes(on_axis(side, x_axis))) -> B.Yes(on_axis(P.opposite(side), x_axis)):
  match side:
    case P.East{}:
      axis
    case P.South{}:
      axis
    case P.West{}:
      axis
    case P.North{}:
      axis

def met_rule.at(+plan: P.Plan, +kept: Bool, +low: P.Spot, +up: P.Side, +s: P.Spot, +x_axis: Bool, touch: Touches(low, up, s),
    axis: B.Yes(on_axis(up, x_axis)), fits: Fits(plan, kept, M.Ramp{low, up})) -> B.Yes(axis_rule(plan, kept, s, x_axis)):
  match touch:
    case Inl{e}:
      match fits:
        case (one, _):
          axis_from(plan, kept, s, up, x_axis, axis, %e : B.Yes(rule(plan, kept, _, up))
            one)
    case Inr{e}:
      match fits:
        case (_, other):
          axis_from(plan, kept, s, P.opposite(up), x_axis, turn_axis(up, x_axis, axis), %e : B.Yes(rule(plan, kept, _, P.opposite(up)))
            other)

def met_rule(+plan: P.Plan, +kept: Bool, -rs: List<&2, M.Ramp>, +s: P.Spot, +x_axis: Bool, met: Met(rs, s, x_axis),
    fits: @r: M.Ramp -> I.In(r, rs) -> Fits(plan, kept, r)) -> B.Yes(axis_rule(plan, kept, s, x_axis)):
  (+low, (+up, (in, (axis, touch)))) = met
  met_rule.at(plan, kept, low, up, s, x_axis, touch, axis, fits(M.Ramp{low, up}, in))

def rule_meets.at(+rs: List<&2, M.Ramp>, +s: P.Spot, +side: P.Side, +x_axis: Bool, on: OnList(s, side, rs),
    axis: B.Yes(on_axis(side, x_axis)), home: {P.next(P.next(s, side), P.opposite(side)) == s : P.Spot}) -> B.Yes(M.meets(rs, s, x_axis)):
  match on:
    case Inl{in}:
      meets(rs, s, side, s, x_axis, in, axis, Inl{{==}})
    case Inr{in}:
      meets(rs, P.next(s, side), P.opposite(side), s, x_axis, in, turn_axis(side, x_axis, axis), Inr{home})

def rule_meets.two(+plan: P.Plan, +kept: Bool, +rs: List<&2, M.Ramp>, +s: P.Spot, +side: P.Side, +x_axis: Bool,
    axis: B.Yes(on_axis(side, x_axis)), yes: Pair(B.Yes(rule(plan, kept, s, side)), B.Yes(rule(plan, kept, s, side))),
    lists: @s: P.Spot -> @side: P.Side -> B.Yes(rule(plan, kept, s, side)) -> OnList(s, side, rs)) -> B.Yes(M.meets(rs, s, x_axis)):
  (one, other) = yes
  rule_meets.at(rs, s, side, x_axis, lists(s, side, one), axis, D.home(plan, s, side, rule_joined(plan, kept, s, side, other)))

def rule_meets(+plan: P.Plan, +kept: Bool, +rs: List<&2, M.Ramp>, +s: P.Spot, +x_axis: Bool, side: AxisSide(plan, kept, s, x_axis),
    lists: @s: P.Spot -> @side: P.Side -> B.Yes(rule(plan, kept, s, side)) -> OnList(s, side, rs)) -> B.Yes(M.meets(rs, s, x_axis)):
  (+side, (axis, yes)) = side
  rule_meets.two(plan, kept, rs, s, side, x_axis, axis, N.two(Bool, rule(plan, kept, s, side), True{}, yes), lists)

def meets_rule(+plan: P.Plan, +kept: Bool, +rs: List<&2, M.Ramp>, +s: P.Spot, +x_axis: Bool, agree: Agree(plan, kept, rs)) ->
    {M.meets(rs, s, x_axis) == axis_rule(plan, kept, s, x_axis) : Bool}:
  (fits, lists) = agree
  B.agree(M.meets(rs, s, x_axis), axis_rule(plan, kept, s, x_axis),
    yes => met_rule(plan, kept, rs, s, x_axis, met(rs, s, x_axis, yes), fits),
    yes => rule_meets(plan, kept, rs, s, x_axis, axis_side(plan, kept, s, x_axis, yes), lists))
