import Base
import ../../highest-support-162/order.bend as O
import ../map.bend as P
import ../subject.bend as M
import ../statements.bend as L
import ./numbers.bend as N
import ./logic.bend as B
import ./listed.bend as I
import ./sides.bend as D
import ./meets.bend as E
import ./kept.bend as K

# A ramp is found on the model's list by the line that it goes across. Before the painted
# finishes, that gives what Smooth uphill makes.

def same_line.at(-s: P.Spot, -e: Bool, -t: P.Spot, -f: Bool, st: {s == t : P.Spot}, ef: {e == f : Bool}) -> {P.Line{s, e} == P.Line{t, f} : P.Line}:
  %st : {P.Line{s, e} == P.Line{_, f} : P.Line}
  %ef : {P.Line{s, e} == P.Line{s, _} : P.Line}
  {==}

def same_east(e: Bool, f: Bool, yes: B.Yes(Bool.not(Bool.xor(e, f)))) -> {e == f : Bool}:
  match e f:
    case True{} True{}:
      {==}
    case False{} False{}:
      {==}
    case True{} False{}:
      Empty.absurd({True{} == False{} : Bool}, O.false_not_true(yes))
    case False{} True{}:
      Empty.absurd({False{} == True{} : Bool}, O.false_not_true(yes))

def same_line.two(+s: P.Spot, +e: Bool, +t: P.Spot, +f: Bool,
    yes: Pair(B.Yes(P.same_spot(s, t) && Bool.not(Bool.xor(e, f))), B.Yes(P.same_spot(s, t) && Bool.not(Bool.xor(e, f))))) -> {P.Line{s, e} == P.Line{t, f} : P.Line}:
  (one, other) = yes
  same_line.at(s, e, t, f, B.same_spot(s, t, B.and_left(P.same_spot(s, t), Bool.not(Bool.xor(e, f)), one)),
    same_east(e, f, B.and_right(P.same_spot(s, t), Bool.not(Bool.xor(e, f)), other)))

def same_line(a: P.Line, b: P.Line, yes: B.Yes(P.same_line(a, b))) -> {a == b : P.Line}:
  match a b:
    case P.Line{+s, +e} P.Line{+t, +f}:
      same_line.two(s, e, t, f, N.two(Bool, P.same_spot(s, t) && Bool.not(Bool.xor(e, f)), True{}, yes))

def line_refl(a: P.Line) -> B.Yes(P.same_line(a, a)):
  match a:
    case P.Line{+s, True{}}:
      B.and_both(P.same_spot(s, s), True{}, B.spot_same(s), {==})
    case P.Line{+s, False{}}:
      B.and_both(P.same_spot(s, s), True{}, B.spot_same(s), {==})

def lines_same(+a: P.Line, -b: P.Line, e: {a == b : P.Line}) -> B.Yes(P.same_line(a, b)):
  %e : B.Yes(P.same_line(a, _))
  line_refl(a)

# The line is the same one from both of its tiles.
def line_back(+s: P.Spot, side: P.Side, home: K.Home(s, side)) -> {P.line(P.next(s, side), P.opposite(side)) == P.line(s, side) : P.Line}:
  match side:
    case P.East{}:
      Equal.cong(P.Spot, P.Line, at => P.Line{at, True{}}, P.next(P.next(s, P.East{}), P.West{}), s, home)
    case P.South{}:
      Equal.cong(P.Spot, P.Line, at => P.Line{at, False{}}, P.next(P.next(s, P.South{}), P.North{}), s, home)
    case P.West{}:
      {==}
    case P.North{}:
      {==}

# Two ways across the same line start on the same side of it or on the two sides of it.
def Ends(-a: P.Spot, -x: P.Side, -s: P.Spot, -y: P.Side) -> Type:
  Or(Pair({a == s : P.Spot}, {x == y : P.Side}), Pair({a == P.next(s, y) : P.Spot}, {x == P.opposite(y) : P.Side}))

def spot_of(l: P.Line) -> P.Spot:
  P.Line{s, _} = l
  s

def east_of(l: P.Line) -> Bool:
  P.Line{_, e} = l
  e

def spots(-a: P.Line, -b: P.Line, e: {a == b : P.Line}) -> {spot_of(a) == spot_of(b) : P.Spot}:
  Equal.cong(P.Line, P.Spot, l => spot_of(l), a, b, e)

def not_same(-goal: Type, -a: P.Line, -b: P.Line, e: {a == b : P.Line}, no: {east_of(a) == east_of(b) : Bool} -> Empty) -> goal:
  Empty.absurd(goal, no(Equal.cong(P.Line, Bool, l => east_of(l), a, b, e)))

def true_not_false(e: {True{} == False{} : Bool}) -> Empty:
  O.false_not_true(Equal.sym(Bool, True{}, False{}, e))

# From `next(a, x) = s` to `a = next(s, opposite of x)`.
def turn(+a: P.Spot, +x: P.Side, -s: P.Spot, inside: B.Yes(P.inside(a, x)), e: {P.next(a, x) == s : P.Spot}) -> {a == P.next(s, P.opposite(x)) : P.Spot}:
  %e : {a == P.next(_, P.opposite(x)) : P.Spot}
  Equal.sym(P.Spot, P.next(P.next(a, x), P.opposite(x)), a, B.home(a, x, inside))

# From `next(a, x) = next(s, x)` to `a = s`.
def back(+a: P.Spot, +s: P.Spot, +x: P.Side, one: B.Yes(P.inside(a, x)), other: B.Yes(P.inside(s, x)), e: {P.next(a, x) == P.next(s, x) : P.Spot}) -> {a == s : P.Spot}:
  Equal.trans(P.Spot, a, P.next(P.next(a, x), P.opposite(x)), s, Equal.sym(P.Spot, P.next(P.next(a, x), P.opposite(x)), a, B.home(a, x, one)),
    %Equal.sym(P.Spot, P.next(a, x), P.next(s, x), e) : {P.next(_, P.opposite(x)) == s : P.Spot}
      B.home(s, x, other))

def ends(+a: P.Spot, x: P.Side, +s: P.Spot, y: P.Side, one: B.Yes(P.inside(a, x)), other: B.Yes(P.inside(s, y)), e: {P.line(a, x) == P.line(s, y) : P.Line}) -> Ends(a, x, s, y):
  match x y:
    case P.East{} P.East{}:
      Inl{(spots(P.Line{a, True{}}, P.Line{s, True{}}, e), {==})}
    case P.South{} P.South{}:
      Inl{(spots(P.Line{a, False{}}, P.Line{s, False{}}, e), {==})}
    case P.West{} P.West{}:
      Inl{(back(a, s, P.West{}, one, other, spots(P.Line{P.next(a, P.West{}), True{}}, P.Line{P.next(s, P.West{}), True{}}, e)), {==})}
    case P.North{} P.North{}:
      Inl{(back(a, s, P.North{}, one, other, spots(P.Line{P.next(a, P.North{}), False{}}, P.Line{P.next(s, P.North{}), False{}}, e)), {==})}
    case P.East{} P.West{}:
      Inr{(spots(P.Line{a, True{}}, P.Line{P.next(s, P.West{}), True{}}, e), {==})}
    case P.South{} P.North{}:
      Inr{(spots(P.Line{a, False{}}, P.Line{P.next(s, P.North{}), False{}}, e), {==})}
    case P.West{} P.East{}:
      Inr{(turn(a, P.West{}, s, one, spots(P.Line{P.next(a, P.West{}), True{}}, P.Line{s, True{}}, e)), {==})}
    case P.North{} P.South{}:
      Inr{(turn(a, P.North{}, s, one, spots(P.Line{P.next(a, P.North{}), False{}}, P.Line{s, False{}}, e)), {==})}
    case P.East{} P.South{}:
      not_same(Ends(a, P.East{}, s, P.South{}), P.Line{a, True{}}, P.Line{s, False{}}, e, e => true_not_false(e))
    case P.East{} P.North{}:
      not_same(Ends(a, P.East{}, s, P.North{}), P.Line{a, True{}}, P.Line{P.next(s, P.North{}), False{}}, e, e => true_not_false(e))
    case P.South{} P.East{}:
      not_same(Ends(a, P.South{}, s, P.East{}), P.Line{a, False{}}, P.Line{s, True{}}, e, e => O.false_not_true(e))
    case P.South{} P.West{}:
      not_same(Ends(a, P.South{}, s, P.West{}), P.Line{a, False{}}, P.Line{P.next(s, P.West{}), True{}}, e, e => O.false_not_true(e))
    case P.West{} P.South{}:
      not_same(Ends(a, P.West{}, s, P.South{}), P.Line{P.next(a, P.West{}), True{}}, P.Line{s, False{}}, e, e => true_not_false(e))
    case P.West{} P.North{}:
      not_same(Ends(a, P.West{}, s, P.North{}), P.Line{P.next(a, P.West{}), True{}}, P.Line{P.next(s, P.North{}), False{}}, e, e => true_not_false(e))
    case P.North{} P.East{}:
      not_same(Ends(a, P.North{}, s, P.East{}), P.Line{P.next(a, P.North{}), False{}}, P.Line{s, True{}}, e, e => O.false_not_true(e))
    case P.North{} P.West{}:
      not_same(Ends(a, P.North{}, s, P.West{}), P.Line{P.next(a, P.North{}), False{}}, P.Line{P.next(s, P.West{}), True{}}, e, e => O.false_not_true(e))

# ---------------- On the list and across the line ----------------

def Crossed(+rs: List<&2, M.Ramp>, +at: P.Line) -> Type:
  Exists(P.Spot, low => Exists(P.Side, up => Pair(I.In(M.Ramp{low, up}, rs), {P.line(low, up) == at : P.Line})))

def crossed_later(-r: M.Ramp, -rest: List<&2, M.Ramp>, -at: P.Line, more: Crossed(rest, at)) -> Crossed(r <> rest, at):
  (low, (up, (in, e))) = more
  (low, (up, (Inr{in}, e)))

def crossed.or(+low: P.Spot, +up: P.Side, +rest: List<&2, M.Ramp>, +at: P.Line, some: Or(B.Yes(P.same_line(P.line(low, up), at)), B.Yes(M.crossing(rest, at))),
    later: B.Yes(M.crossing(rest, at)) -> Crossed(rest, at)) -> Crossed(M.Ramp{low, up} <> rest, at):
  match some:
    case Inl{yes}:
      (low, (up, (Inl{{==}}, same_line(P.line(low, up), at, yes))))
    case Inr{yes}:
      crossed_later(M.Ramp{low, up}, rest, at, later(yes))

def crossed(rs: List<&2, M.Ramp>, +at: P.Line, yes: B.Yes(M.crossing(rs, at))) -> Crossed(rs, at):
  match rs:
    case Nil{}:
      Empty.absurd(Crossed(Nil{}, at), O.false_not_true(yes))
    case Con{M.Ramp{+low, +up}, +rest}:
      crossed.or(low, up, rest, at, B.or_either(P.same_line(P.line(low, up), at), M.crossing(rest, at), yes), crossed(rest, at))

def crossing(rs: List<&2, M.Ramp>, +low: P.Spot, +up: P.Side, +at: P.Line, in: I.In(M.Ramp{low, up}, rs), e: {P.line(low, up) == at : P.Line}) -> B.Yes(M.crossing(rs, at)):
  match rs:
    case Nil{}:
      Empty.absurd(B.Yes(M.crossing(Nil{}, at)), in)
    case Con{+r, +rest}:
      match in:
        case Inl{same}:
          B.or_left(P.same_line(M.crosses(r), at), M.crossing(rest, at),
            %Equal.sym(M.Ramp, r, M.Ramp{low, up}, same) : B.Yes(P.same_line(M.crosses(_), at))
              lines_same(P.line(low, up), at, e))
        case Inr{more}:
          B.or_right(P.same_line(M.crosses(r), at), M.crossing(rest, at), crossing(rest, low, up, at, more, e))

# ---------------- What Smooth uphill makes ----------------

def Here(+plan: P.Plan, +low: P.Spot, +up: P.Side) -> Type:
  B.Yes(L.smoothed(plan, low, up))

def There(+plan: P.Plan, +low: P.Spot, +up: P.Side) -> Type:
  B.Yes(L.smoothed(plan, P.next(low, up), P.opposite(up)))

def made.ends(+plan: P.Plan, +low: P.Spot, +up: P.Side, +s: P.Spot, +side: P.Side, here: Here(plan, low, up), there: There(plan, low, up), home: K.Home(s, side), ends: Ends(low, up, s, side)) ->
    B.Yes(L.smoothed(plan, s, side)):
  match ends:
    case Inl{(ls, us)}:
      %ls : B.Yes(L.smoothed(plan, _, side))
      %us : B.Yes(L.smoothed(plan, low, _))
      here
    case Inr{(ls, us)}:
      %home : B.Yes(L.smoothed(plan, _, side))
      %B.opposite_twice(side) : B.Yes(L.smoothed(plan, P.next(P.next(s, side), P.opposite(side)), _))
      %ls : B.Yes(L.smoothed(plan, P.next(_, P.opposite(side)), P.opposite(P.opposite(side))))
      %us : B.Yes(L.smoothed(plan, P.next(low, _), P.opposite(_)))
      there

def made.at(+plan: P.Plan, +low: P.Spot, +up: P.Side, +s: P.Spot, +side: P.Side, here: Pair(Here(plan, low, up), Here(plan, low, up)), there: There(plan, low, up),
    inside: Pair(B.Yes(P.inside(s, side)), B.Yes(P.inside(s, side))), e: {P.line(low, up) == P.line(s, side) : P.Line}) -> B.Yes(L.smoothed(plan, s, side)):
  (one, two) = here
  (in1, in2) = inside
  made.ends(plan, low, up, s, side, one, there, B.home(s, side, in1),
    ends(low, up, s, side, D.inside_of(plan, low, up, E.rule_joined(plan, True{}, low, up, two)), in2, e))

def made.fits(+plan: P.Plan, +low: P.Spot, +up: P.Side, +s: P.Spot, +side: P.Side, fits: E.Fits(plan, True{}, M.Ramp{low, up}),
    inside: B.Yes(P.inside(s, side)), e: {P.line(low, up) == P.line(s, side) : P.Line}) -> B.Yes(L.smoothed(plan, s, side)):
  (here, there) = fits
  made.at(plan, low, up, s, side, N.two(Bool, L.smoothed(plan, low, up), True{}, here), there, N.two(Bool, P.inside(s, side), True{}, inside), e)

def made.on(+plan: P.Plan, +s: P.Spot, +side: P.Side, inside: B.Yes(P.inside(s, side)), found: Crossed(M.smoothed(plan), P.line(s, side))) -> B.Yes(L.smoothed(plan, s, side)):
  (+low, (+up, (in, e))) = found
  made.fits(plan, low, up, s, side, K.kept_fits(plan, M.Ramp{low, up}, in), inside, e)

def listed.on(+plan: P.Plan, +s: P.Spot, +side: P.Side, home: K.Home(s, side), on: E.OnList(s, side, M.smoothed(plan))) -> B.Yes(M.crossing(M.smoothed(plan), P.line(s, side))):
  match on:
    case Inl{in}:
      crossing(M.smoothed(plan), s, side, P.line(s, side), in, {==})
    case Inr{in}:
      crossing(M.smoothed(plan), P.next(s, side), P.opposite(side), P.line(s, side), in, line_back(s, side, home))

def listed.two(+plan: P.Plan, +s: P.Spot, +side: P.Side, inside: B.Yes(P.inside(s, side)), yes: B.Yes(L.smoothed(plan, s, side))) -> B.Yes(M.crossing(M.smoothed(plan), P.line(s, side))):
  listed.on(plan, s, side, B.home(s, side, inside), K.kept_lists(plan, s, side, yes))

# For a side inside the map, twice, because each half of the answer needs it.
def made.two(+plan: P.Plan, +s: P.Spot, +side: P.Side, inside: Pair(B.Yes(P.inside(s, side)), B.Yes(P.inside(s, side)))) ->
    {M.crossing(M.smoothed(plan), P.line(s, side)) == L.smoothed(plan, s, side) : Bool}:
  (in1, in2) = inside
  B.agree(M.crossing(M.smoothed(plan), P.line(s, side)), L.smoothed(plan, s, side),
    yes => made.on(plan, s, side, in1, crossed(M.smoothed(plan), P.line(s, side), yes)),
    yes => listed.two(plan, s, side, in2, yes))

def made(+plan: P.Plan, +s: P.Spot, +side: P.Side, inside: B.Yes(P.inside(s, side))) -> {M.crossing(M.smoothed(plan), P.line(s, side)) == L.smoothed(plan, s, side) : Bool}:
  made.two(plan, s, side, N.two(Bool, P.inside(s, side), True{}, inside))
