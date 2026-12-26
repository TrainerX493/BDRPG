import Base
import ../../highest-support-162/order.bend as O
import ../map.bend as P
import ../subject.bend as M
import ../statements.bend as L
import ./numbers.bend as N
import ./logic.bend as B
import ./ramps.bend as R
import ./sides.bend as D
import ./meets.bend as E
import ./kept.bend as K
import ./lines.bend as I

# What the painted finishes make of the list of ramps: the rule in the statements.

# ---------------- One line at a time ----------------

def or_off(b: Bool, more: Bool) -> {more && Bool.not(b) == (b || more) && Bool.not(b) : Bool}:
  match b:
    case True{}:
      R.and_false(more)
    case False{}:
      {==}

def off_false.on(c: Bool, b: Bool, more: Bool, clash: B.Yes(b) -> B.Yes(c) -> Empty) -> {c || (more && Bool.not(b)) == (c || more) && Bool.not(b) : Bool}:
  match c b:
    case True{} True{}:
      Empty.absurd({True{} == False{} : Bool}, clash({==}, {==}))
    case True{} False{}:
      {==}
    case False{} True{}:
      {==}
    case False{} False{}:
      {==}

def apart(+a: P.Line, +x: P.Line, +at: P.Line, no: B.No(P.same_line(a, x)), xt: B.Yes(P.same_line(x, at)), ar: B.Yes(P.same_line(a, at))) -> Empty:
  O.clash(P.same_line(a, x), no, I.lines_same(a, x, Equal.trans(P.Line, a, at, x, I.same_line(a, at, ar), Equal.sym(P.Line, x, at, I.same_line(x, at, xt)))))

def drop.step(+r: M.Ramp, +kept: List<&2, M.Ramp>, +x: P.Line, +at: P.Line, +more: Bool, same: Bool, e: {P.same_line(M.crosses(r), x) == same : Bool},
    later: {M.crossing(kept, at) == more && Bool.not(P.same_line(x, at)) : Bool}) ->
    {M.crossing(Bool.pick(List<&2, M.Ramp>, same, kept, r <> kept), at) == (P.same_line(M.crosses(r), at) || more) && Bool.not(P.same_line(x, at)) : Bool}:
  match same:
    case True{}:
      %Equal.sym(P.Line, M.crosses(r), x, I.same_line(M.crosses(r), x, e)) : {M.crossing(kept, at) == (P.same_line(_, at) || more) && Bool.not(P.same_line(x, at)) : Bool}
      Equal.trans(Bool, M.crossing(kept, at), more && Bool.not(P.same_line(x, at)), (P.same_line(x, at) || more) && Bool.not(P.same_line(x, at)), later,
        or_off(P.same_line(x, at), more))
    case False{}:
      %Equal.sym(Bool, M.crossing(kept, at), more && Bool.not(P.same_line(x, at)), later) :
        {P.same_line(M.crosses(r), at) || _ == (P.same_line(M.crosses(r), at) || more) && Bool.not(P.same_line(x, at)) : Bool}
      off_false.on(P.same_line(M.crosses(r), at), P.same_line(x, at), more, xt => ar => apart(M.crosses(r), x, at, e, xt, ar))

# Taking the ramps across line `x` off the list changes nothing on the others.
def drop(rs: List<&2, M.Ramp>, +x: P.Line, +at: P.Line) -> {M.crossing(M.without(rs, x), at) == M.crossing(rs, at) && Bool.not(P.same_line(x, at)) : Bool}:
  match rs:
    case Nil{}:
      {==}
    case Con{+r, +rest}:
      drop.step(r, M.without(rest, x), x, at, M.crossing(rest, at), P.same_line(M.crosses(r), x), {==}, drop(rest, x, at))

# ---------------- A painted Ramp ----------------

def or_false(b: Bool) -> {b || False{} == b : Bool}:
  match b:
    case True{}:
      {==}
    case False{}:
      {==}

def two_ways.up(a: Bool, -b: Bool, e: {a == True{} : Bool}) -> {b == a && b : Bool}:
  %Equal.sym(Bool, a, True{}, e) : {b == _ && b : Bool}
  {==}

# Up from either end.
def two_ways(+h: Nat, +k: Nat, +steep: Nat) ->
    {(Nat.is_lt(h, k) && Nat.is_le(Nat.sub(k, h), steep)) || (Nat.is_lt(k, h) && Nat.is_le(Nat.sub(h, k), steep)) ==
      Bool.not(Nat.is_eq(h, k)) && Nat.is_le(h, Nat.add(k, steep)) && Nat.is_le(k, Nat.add(h, steep)) : Bool}:
  match h k:
    case 0n 0n:
      {==}
    case 0n 1n+q:
      or_false(Nat.is_le(1n+q, steep))
    case 1n+p 0n:
      %Equal.sym(Bool, Nat.is_le(0n, Nat.add(1n+p, steep)), True{}, O.zero_le(Nat.add(1n+p, steep))) : {Nat.is_le(1n+p, steep) == Nat.is_le(1n+p, steep) && _ : Bool}
      Equal.sym(Bool, Nat.is_le(1n+p, steep) && True{}, Nat.is_le(1n+p, steep), R.and_true(Nat.is_le(1n+p, steep)))
    case 1n+p 1n+q:
      two_ways(p, q, steep)

def spread(j: Bool, a: Bool, b: Bool, c: Bool, d: Bool, -e: Bool, -f: Bool, -g: Bool, all: {(a && b) || (c && d) == e && f && g : Bool}) ->
    {(j && a && b) || (j && c && d) == j && e && f && g : Bool}:
  match j a b c d:
    case True{} _ _ _ _:
      all
    case False{} _ _ _ _:
      {==}

def steep_of(plan: P.Plan) -> Nat:
  P.Plan{_, _, _, _, steep} = plan
  steep

def up(+plan: P.Plan, +s: P.Spot, +side: P.Side) -> Bool:
  M.link(plan, s, side) && Nat.is_lt(P.height(plan, s), P.height(plan, P.next(s, side))) && Nat.is_le(Nat.sub(P.height(plan, P.next(s, side)), P.height(plan, s)), steep_of(plan))

def down(+plan: P.Plan, +s: P.Spot, +side: P.Side) -> Bool:
  M.link(plan, s, side) && Nat.is_lt(P.height(plan, P.next(s, side)), P.height(plan, s)) && Nat.is_le(Nat.sub(P.height(plan, s), P.height(plan, P.next(s, side))), steep_of(plan))

def slopes(plan: P.Plan, +s: P.Spot, +side: P.Side) -> {up(plan, s, side) || down(plan, s, side) == L.slopes(plan, s, side) : Bool}:
  match plan:
    case P.Plan{+tiles, +walls, +finishes, +reach, +steep}:
      +plan = {P.Plan{tiles, walls, finishes, reach, steep} : P.Plan}
      +h = P.height(plan, s)
      +k = P.height(plan, P.next(s, side))
      %R.link(plan, s, side) : {up(plan, s, side) || down(plan, s, side) == _ && Bool.not(Nat.is_eq(h, k)) && Nat.is_le(h, Nat.add(k, steep)) && Nat.is_le(k, Nat.add(h, steep)) : Bool}
      spread(M.link(plan, s, side), Nat.is_lt(h, k), Nat.is_le(Nat.sub(k, h), steep), Nat.is_lt(k, h), Nat.is_le(Nat.sub(h, k), steep),
        Bool.not(Nat.is_eq(h, k)), Nat.is_le(h, Nat.add(k, steep)), Nat.is_le(k, Nat.add(h, steep)), two_ways(h, k, steep))

def two_picks(-a: List<&2, M.Ramp>, -b: List<&2, M.Ramp>, -c: List<&2, M.Ramp>, +at: P.Line, one: Bool, other: Bool, -hit: Bool, -rest: Bool,
    first: {M.crossing(a, at) == hit || rest : Bool}, second: {M.crossing(b, at) == hit || rest : Bool}, third: {M.crossing(c, at) == rest : Bool}) ->
    {M.crossing(Bool.pick(List<&2, M.Ramp>, one, a, Bool.pick(List<&2, M.Ramp>, other, b, c)), at) == ((one || other) && hit) || rest : Bool}:
  match one other:
    case True{} _:
      first
    case False{} True{}:
      second
    case False{} False{}:
      third

def painted_is(plan: P.Plan, +s: P.Spot, +side: P.Side, -rest: List<&2, M.Ramp>) ->
    {M.painted_ramp(plan, s, side, rest) == Bool.pick(List<&2, M.Ramp>, up(plan, s, side), M.Ramp{s, side} <> rest,
      Bool.pick(List<&2, M.Ramp>, down(plan, s, side), M.Ramp{P.next(s, side), P.opposite(side)} <> rest, rest)) : List<&2, M.Ramp>}:
  match plan:
    case P.Plan{_, _, _, _, _}:
      {==}

# It adds the ramp on its own line if the two tiles allow one, and nothing else.
def painted(+plan: P.Plan, +s: P.Spot, +side: P.Side, +rest: List<&2, M.Ramp>, +at: P.Line, home: K.Home(s, side)) ->
    {M.crossing(M.painted_ramp(plan, s, side, rest), at) == (L.slopes(plan, s, side) && P.same_line(P.line(s, side), at)) || M.crossing(rest, at) : Bool}:
  +hit = P.same_line(P.line(s, side), at)
  %slopes(plan, s, side) : {M.crossing(M.painted_ramp(plan, s, side, rest), at) == (_ && P.same_line(P.line(s, side), at)) || M.crossing(rest, at) : Bool}
  %Equal.sym(List<&2, M.Ramp>, M.painted_ramp(plan, s, side, rest), Bool.pick(List<&2, M.Ramp>, up(plan, s, side), M.Ramp{s, side} <> rest,
      Bool.pick(List<&2, M.Ramp>, down(plan, s, side), M.Ramp{P.next(s, side), P.opposite(side)} <> rest, rest)), painted_is(plan, s, side, rest)) :
    {M.crossing(_, at) == ((up(plan, s, side) || down(plan, s, side)) && P.same_line(P.line(s, side), at)) || M.crossing(rest, at) : Bool}
  two_picks(M.Ramp{s, side} <> rest, M.Ramp{P.next(s, side), P.opposite(side)} <> rest, rest, at, up(plan, s, side), down(plan, s, side), P.same_line(P.line(s, side), at), M.crossing(rest, at),
    {==}, Equal.cong(P.Line, Bool, l => P.same_line(l, at) || M.crossing(rest, at), P.line(P.next(s, side), P.opposite(side)), P.line(s, side), I.line_back(s, side, home)), {==})

# ---------------- All painted finishes ----------------

def across_home(s: P.Spot, east: Bool) -> K.Home(s, M.across(P.Line{s, east})):
  match s east:
    case P.Spot{+x, +z} True{}:
      B.home(P.Spot{x, z}, P.East{}, {==})
    case P.Spot{+x, +z} False{}:
      B.home(P.Spot{x, z}, P.South{}, {==})

def across_line(+s: P.Spot, east: Bool) -> {P.line(s, M.across(P.Line{s, east})) == P.Line{s, east} : P.Line}:
  match east:
    case True{}:
      {==}
    case False{}:
      {==}

# What the tiles on both sides of this line allow.
def allows(+plan: P.Plan, at: P.Line) -> Bool:
  P.Line{+s, +east} = at
  L.slopes(plan, s, M.across(P.Line{s, east}))

# One finish more: on its own line it decides, and it changes nothing on the others.
def step(ramp: Bool, same: Bool, +s: Bool, +a: Bool, +v: Bool, -found: Maybe<&2, Bool>, -left: Bool, own: B.Yes(same) -> {s == a : Bool}, before: {v == L.chosen(found, a, left) : Bool}) ->
    {Bool.pick(Bool, ramp, (s && same) || (v && Bool.not(same)), v && Bool.not(same)) == L.chosen(Bool.pick(Maybe<&2, Bool>, same, Some{ramp}, found), a, left) : Bool}:
  match ramp same:
    case True{} True{}:
      %own({==}) : {(s && True{}) || (v && False{}) == _ : Bool}
      %Equal.sym(Bool, v && False{}, False{}, R.and_false(v)) : {(s && True{}) || _ == s : Bool}
      %Equal.sym(Bool, s && True{}, s, R.and_true(s)) : {_ || False{} == s : Bool}
      or_false(s)
    case True{} False{}:
      %before : {(s && False{}) || (v && True{}) == _ : Bool}
      %Equal.sym(Bool, s && False{}, False{}, R.and_false(s)) : {_ || (v && True{}) == v : Bool}
      R.and_true(v)
    case False{} True{}:
      R.and_false(v)
    case False{} False{}:
      %before : {v && True{} == _ : Bool}
      R.and_true(v)

def picked(+plan: P.Plan, +s: P.Spot, +side: P.Side, +kept: List<&2, M.Ramp>, +at: P.Line, +x: P.Line, ramp: Bool, -v: Bool, home: K.Home(s, side), line: {P.line(s, side) == x : P.Line},
    was: {M.crossing(kept, at) == v : Bool}) ->
    {M.crossing(Bool.pick(List<&2, M.Ramp>, ramp, M.painted_ramp(plan, s, side, kept), kept), at) == Bool.pick(Bool, ramp, (L.slopes(plan, s, side) && P.same_line(x, at)) || v, v) : Bool}:
  match ramp:
    case True{}:
      %was : {M.crossing(M.painted_ramp(plan, s, side, kept), at) == (L.slopes(plan, s, side) && P.same_line(x, at)) || _ : Bool}
      %line : {M.crossing(M.painted_ramp(plan, s, side, kept), at) == (L.slopes(plan, s, side) && P.same_line(_, at)) || M.crossing(kept, at) : Bool}
      painted(plan, s, side, kept, at, home)
    case False{}:
      was

def finishes(fs: List<&2, P.Finish>, +plan: P.Plan, +rs: List<&2, M.Ramp>, +at: P.Line) ->
    {M.crossing(M.paint(plan, fs, rs), at) == L.chosen(P.finish_at(fs, at), allows(plan, at), M.crossing(rs, at)) : Bool}:
  match fs:
    case Nil{}:
      {==}
    case Con{P.Finish{P.Line{+s, +east}, +ramp}, +rest}:
      +x = {P.Line{s, east} : P.Line}
      +side = M.across(x)
      +same = P.same_line(x, at)
      +v = M.crossing(M.paint(plan, rest, rs), at)
      +kept = M.without(M.paint(plan, rest, rs), x)
      Equal.trans(Bool, M.crossing(Bool.pick(List<&2, M.Ramp>, ramp, M.painted_ramp(plan, s, side, kept), kept), at),
        Bool.pick(Bool, ramp, (L.slopes(plan, s, side) && same) || (v && Bool.not(same)), v && Bool.not(same)),
        L.chosen(Bool.pick(Maybe<&2, Bool>, same, Some{ramp}, P.finish_at(rest, at)), allows(plan, at), M.crossing(rs, at)),
        picked(plan, s, side, kept, at, x, ramp, v && Bool.not(same), across_home(s, east), across_line(s, east), drop(M.paint(plan, rest, rs), x, at)),
        step(ramp, same, L.slopes(plan, s, side), allows(plan, at), v, P.finish_at(rest, at), M.crossing(rs, at),
          yes => Equal.cong(P.Line, Bool, l => allows(plan, l), x, at, I.same_line(x, at, yes)), finishes(rest, plan, rs, at)))

# ---------------- The rule in the statements ----------------

def swap(a: Bool, b: Bool, c: Bool) -> {a && b && c == a && c && b : Bool}:
  match a b c:
    case True{} True{} True{}:
      {==}
    case True{} True{} False{}:
      {==}
    case True{} False{} True{}:
      {==}
    case True{} False{} False{}:
      {==}
    case False{} _ _:
      {==}

def eq_back(a: Nat, b: Nat) -> {Nat.is_eq(a, b) == Nat.is_eq(b, a) : Bool}:
  match a b:
    case 0n 0n:
      {==}
    case 0n 1n+_:
      {==}
    case 1n+_ 0n:
      {==}
    case 1n+p 1n+q:
      eq_back(p, q)

# Whether a painted Ramp is allowed is the same from both sides of the line.
def joined_same(+plan: P.Plan, +s: P.Spot, +side: P.Side, home: K.Home(s, side), inside: B.Yes(P.inside(s, side))) -> {L.joined(plan, P.next(s, side), P.opposite(side)) == L.joined(plan, s, side) : Bool}:
  B.agree(L.joined(plan, P.next(s, side), P.opposite(side)), L.joined(plan, s, side),
    yes => (%home : B.Yes(L.joined(plan, _, side))
      %B.opposite_twice(side) : B.Yes(L.joined(plan, P.next(P.next(s, side), P.opposite(side)), _))
        D.joined_back(plan, P.next(s, side), P.opposite(side), yes)),
    yes => D.joined_back(plan, s, side, yes))

def slopes_back(plan: P.Plan, +s: P.Spot, +side: P.Side, homes: Pair(K.Home(s, side), K.Home(s, side)), inside: B.Yes(P.inside(s, side))) ->
    {L.slopes(plan, P.next(s, side), P.opposite(side)) == L.slopes(plan, s, side) : Bool}:
  match plan:
    case P.Plan{+tiles, +walls, +finishes, +reach, +steep}:
      match homes:
        case (one, other):
          +plan = {P.Plan{tiles, walls, finishes, reach, steep} : P.Plan}
          +n = P.next(s, side)
          +h = P.height(plan, s)
          +k = P.height(plan, n)
          %Equal.sym(P.Spot, P.next(n, P.opposite(side)), s, one) : {L.joined(plan, n, P.opposite(side)) && Bool.not(Nat.is_eq(k, P.height(plan, _))) && Nat.is_le(k, Nat.add(P.height(plan, _), steep)) && Nat.is_le(P.height(plan, _), Nat.add(k, steep)) ==
            L.slopes(plan, s, side) : Bool}
          %Equal.sym(Bool, L.joined(plan, n, P.opposite(side)), L.joined(plan, s, side), joined_same(plan, s, side, other, inside)) : {_ && Bool.not(Nat.is_eq(k, h)) && Nat.is_le(k, Nat.add(h, steep)) && Nat.is_le(h, Nat.add(k, steep)) ==
            L.slopes(plan, s, side) : Bool}
          %eq_back(h, k) : {L.joined(plan, s, side) && Bool.not(_) && Nat.is_le(k, Nat.add(h, steep)) && Nat.is_le(h, Nat.add(k, steep)) == L.slopes(plan, s, side) : Bool}
          swap(L.joined(plan, s, side) && Bool.not(Nat.is_eq(h, k)), Nat.is_le(k, Nat.add(h, steep)), Nat.is_le(h, Nat.add(k, steep)))

def allows_side(+plan: P.Plan, +s: P.Spot, side: P.Side, inside: B.Yes(P.inside(s, side)), homes: Pair(K.Home(s, side), K.Home(s, side))) -> {allows(plan, P.line(s, side)) == L.slopes(plan, s, side) : Bool}:
  match side:
    case P.East{}:
      {==}
    case P.South{}:
      {==}
    case P.West{}:
      slopes_back(plan, s, P.West{}, homes, inside)
    case P.North{}:
      slopes_back(plan, s, P.North{}, homes, inside)

def finishes_of(plan: P.Plan) -> List<&2, P.Finish>:
  P.Plan{_, _, finishes, _, _} = plan
  finishes

def ramps_is(plan: P.Plan) -> {M.ramps(plan) == M.paint(plan, finishes_of(plan), M.smoothed(plan)) : List<&2, M.Ramp>}:
  match plan:
    case P.Plan{_, _, _, _, _}:
      {==}

def finish_is(plan: P.Plan, -s: P.Spot, -side: P.Side) -> {P.finish(plan, s, side) == P.finish_at(finishes_of(plan), P.line(s, side)) : Maybe<&2, Bool>}:
  match plan:
    case P.Plan{_, _, _, _, _}:
      {==}

def inside.two(+s: P.Spot, +side: P.Side, inside: Pair(B.Yes(P.inside(s, side)), B.Yes(P.inside(s, side)))) -> Pair(K.Home(s, side), K.Home(s, side)):
  (one, other) = inside
  (B.home(s, side, one), B.home(s, side, other))

def ramp.in(+plan: P.Plan, +s: P.Spot, +side: P.Side, inside: Pair(Pair(B.Yes(P.inside(s, side)), B.Yes(P.inside(s, side))), Pair(B.Yes(P.inside(s, side)), B.Yes(P.inside(s, side))))) ->
    {M.crossing(M.ramps(plan), P.line(s, side)) == L.ramp(plan, s, side) : Bool}:
  ((one, two), more) = inside
  +at = P.line(s, side)
  %Equal.sym(List<&2, M.Ramp>, M.ramps(plan), M.paint(plan, finishes_of(plan), M.smoothed(plan)), ramps_is(plan)) : {M.crossing(_, at) == L.ramp(plan, s, side) : Bool}
  %Equal.sym(Maybe<&2, Bool>, P.finish(plan, s, side), P.finish_at(finishes_of(plan), at), finish_is(plan, s, side)) :
    {M.crossing(M.paint(plan, finishes_of(plan), M.smoothed(plan)), at) == L.chosen(_, L.slopes(plan, s, side), L.smoothed(plan, s, side)) : Bool}
  %I.made(plan, s, side, one) : {M.crossing(M.paint(plan, finishes_of(plan), M.smoothed(plan)), at) == L.chosen(P.finish_at(finishes_of(plan), at), L.slopes(plan, s, side), _) : Bool}
  %allows_side(plan, s, side, two, inside.two(s, side, more)) : {M.crossing(M.paint(plan, finishes_of(plan), M.smoothed(plan)), at) == L.chosen(P.finish_at(finishes_of(plan), at), _, M.crossing(M.smoothed(plan), at)) : Bool}
  finishes(finishes_of(plan), plan, M.smoothed(plan), at)

def chosen_no(f: Maybe<&2, Bool>) -> {False{} == L.chosen(f, False{}, False{}) : Bool}:
  match f:
    case None{}:
      {==}
    case Some{True{}}:
      {==}
    case Some{False{}}:
      {==}

def none_joined(plan: P.Plan, +s: P.Spot, +side: P.Side, no: B.No(P.inside(s, side))) -> {False{} == L.joined(plan, s, side) : Bool}:
  match plan:
    case P.Plan{+tiles, +walls, +finishes, +reach, +steep}:
      +plan = {P.Plan{tiles, walls, finishes, reach, steep} : P.Plan}
      +h = P.height(plan, s)
      +k = P.height(plan, P.next(s, side))
      %Equal.sym(Bool, P.inside(s, side), False{}, no) :
        {False{} == _ && P.painted(plan, s) && P.painted(plan, P.next(s, side)) && Bool.not(P.walled(plan, s, side)) && Nat.is_le(h, Nat.add(k, reach)) && Nat.is_le(k, Nat.add(h, reach)) : Bool}
      {==}

def none_slopes(plan: P.Plan, +s: P.Spot, +side: P.Side, no: B.No(P.inside(s, side))) -> {False{} == L.slopes(plan, s, side) : Bool}:
  match plan:
    case P.Plan{+tiles, +walls, +finishes, +reach, +steep}:
      +plan = {P.Plan{tiles, walls, finishes, reach, steep} : P.Plan}
      +h = P.height(plan, s)
      +k = P.height(plan, P.next(s, side))
      %none_joined(plan, s, side, no) : {False{} == _ && Bool.not(Nat.is_eq(h, k)) && Nat.is_le(h, Nat.add(k, steep)) && Nat.is_le(k, Nat.add(h, steep)) : Bool}
      {==}

def none_smoothed(+plan: P.Plan, +s: P.Spot, +side: P.Side, no: B.No(P.inside(s, side))) -> {False{} == L.smoothed(plan, s, side) : Bool}:
  %none_joined(plan, s, side, no) : {False{} == (_ && (L.asks(plan, s, side) || L.asks(plan, P.next(s, side), P.opposite(side)))) && Bool.not(L.crossed(plan, s)) && Bool.not(L.crossed(plan, P.next(s, side))) : Bool}
  {==}

def ramp.yes(+plan: P.Plan, +s: P.Spot, +side: P.Side, inside: Pair(B.Yes(P.inside(s, side)), B.Yes(P.inside(s, side)))) -> {M.rises(M.ramps(plan), s, side) == L.ramp(plan, s, side) : Bool}:
  (one, other) = inside
  %Equal.sym(Bool, P.inside(s, side), True{}, one) : {_ && M.crossing(M.ramps(plan), P.line(s, side)) == L.ramp(plan, s, side) : Bool}
  ramp.in(plan, s, side, K.four(P.inside(s, side), True{}, other))

def ramp.no(+plan: P.Plan, +s: P.Spot, +side: P.Side, inside: Pair(B.No(P.inside(s, side)), Pair(B.No(P.inside(s, side)), B.No(P.inside(s, side))))) -> {M.rises(M.ramps(plan), s, side) == L.ramp(plan, s, side) : Bool}:
  (one, (two, three)) = inside
  %Equal.sym(Bool, P.inside(s, side), False{}, one) : {_ && M.crossing(M.ramps(plan), P.line(s, side)) == L.ramp(plan, s, side) : Bool}
  %none_slopes(plan, s, side, two) : {False{} == L.chosen(P.finish(plan, s, side), _, L.smoothed(plan, s, side)) : Bool}
  %none_smoothed(plan, s, side, three) : {False{} == L.chosen(P.finish(plan, s, side), False{}, _) : Bool}
  chosen_no(P.finish(plan, s, side))

def ramp.on(+plan: P.Plan, +s: P.Spot, +side: P.Side, c: Or(B.Yes(P.inside(s, side)), B.No(P.inside(s, side)))) -> {M.rises(M.ramps(plan), s, side) == L.ramp(plan, s, side) : Bool}:
  match c:
    case Inl{yes}:
      ramp.yes(plan, s, side, N.two(Bool, P.inside(s, side), True{}, yes))
    case Inr{no}:
      ramp.no(plan, s, side, B.three(P.inside(s, side), False{}, no))

# The model finds a ramp on a side exactly where the statements have one.
def ramp(+plan: P.Plan, +s: P.Spot, +side: P.Side) -> {M.rises(M.ramps(plan), s, side) == L.ramp(plan, s, side) : Bool}:
  ramp.on(plan, s, side, B.either(P.inside(s, side)))

# A ramp is only between joined tiles.
def slopes_joined(plan: P.Plan, +s: P.Spot, +side: P.Side, yes: B.Yes(L.slopes(plan, s, side))) -> B.Yes(L.joined(plan, s, side)):
  match plan:
    case P.Plan{+tiles, +walls, +finishes, +reach, +steep}:
      +plan = {P.Plan{tiles, walls, finishes, reach, steep} : P.Plan}
      +h = P.height(plan, s)
      +k = P.height(plan, P.next(s, side))
      B.and_left(L.joined(plan, s, side), Bool.not(Nat.is_eq(h, k)),
        B.and_left(L.joined(plan, s, side) && Bool.not(Nat.is_eq(h, k)), Nat.is_le(h, Nat.add(k, steep)),
          B.and_left(L.joined(plan, s, side) && Bool.not(Nat.is_eq(h, k)) && Nat.is_le(h, Nat.add(k, steep)), Nat.is_le(k, Nat.add(h, steep)), yes)))

def ramp_joined.on(f: Maybe<&2, Bool>, +plan: P.Plan, +s: P.Spot, +side: P.Side, yes: B.Yes(L.chosen(f, L.slopes(plan, s, side), L.smoothed(plan, s, side)))) -> B.Yes(L.joined(plan, s, side)):
  match f:
    case None{}:
      E.rule_joined(plan, True{}, s, side, yes)
    case Some{True{}}:
      slopes_joined(plan, s, side, yes)
    case Some{False{}}:
      Empty.absurd(B.Yes(L.joined(plan, s, side)), O.false_not_true(yes))

def ramp_joined(+plan: P.Plan, +s: P.Spot, +side: P.Side, yes: B.Yes(L.ramp(plan, s, side))) -> B.Yes(L.joined(plan, s, side)):
  ramp_joined.on(P.finish(plan, s, side), plan, s, side, yes)

def ramp_inside(+plan: P.Plan, +s: P.Spot, +side: P.Side, yes: B.Yes(L.ramp(plan, s, side))) -> B.Yes(P.inside(s, side)):
  D.inside_of(plan, s, side, ramp_joined(plan, s, side, yes))
