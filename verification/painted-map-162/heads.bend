import Base
import ../highest-support-162/order.bend as O
import ./map.bend as P
import ./subject.bend as M
import ./statements.bend as L
import ./numbers.bend as N
import ./logic.bend as B
import ./listed.bend as I
import ./sides.bend as D
import ./meets.bend as E

# The height that a tile's floor heads for on each side is the one that the rule gives.

def same_side(a: P.Side, b: P.Side, yes: B.Yes(M.same_side(a, b))) -> {a == b : P.Side}:
  match a b:
    case P.East{} P.East{}:
      {==}
    case P.East{} P.South{}:
      Empty.absurd({P.East{} == P.South{} : P.Side}, O.false_not_true(yes))
    case P.East{} P.West{}:
      Empty.absurd({P.East{} == P.West{} : P.Side}, O.false_not_true(yes))
    case P.East{} P.North{}:
      Empty.absurd({P.East{} == P.North{} : P.Side}, O.false_not_true(yes))
    case P.South{} P.East{}:
      Empty.absurd({P.South{} == P.East{} : P.Side}, O.false_not_true(yes))
    case P.South{} P.South{}:
      {==}
    case P.South{} P.West{}:
      Empty.absurd({P.South{} == P.West{} : P.Side}, O.false_not_true(yes))
    case P.South{} P.North{}:
      Empty.absurd({P.South{} == P.North{} : P.Side}, O.false_not_true(yes))
    case P.West{} P.East{}:
      Empty.absurd({P.West{} == P.East{} : P.Side}, O.false_not_true(yes))
    case P.West{} P.South{}:
      Empty.absurd({P.West{} == P.South{} : P.Side}, O.false_not_true(yes))
    case P.West{} P.West{}:
      {==}
    case P.West{} P.North{}:
      Empty.absurd({P.West{} == P.North{} : P.Side}, O.false_not_true(yes))
    case P.North{} P.East{}:
      Empty.absurd({P.North{} == P.East{} : P.Side}, O.false_not_true(yes))
    case P.North{} P.South{}:
      Empty.absurd({P.North{} == P.South{} : P.Side}, O.false_not_true(yes))
    case P.North{} P.West{}:
      Empty.absurd({P.North{} == P.West{} : P.Side}, O.false_not_true(yes))
    case P.North{} P.North{}:
      {==}

def side_same(s: P.Side) -> B.Yes(M.same_side(s, s)):
  match s:
    case P.East{}:
      {==}
    case P.South{}:
      {==}
    case P.West{}:
      {==}
    case P.North{}:
      {==}

def far(+plan: P.Plan, +s: P.Spot, +side: P.Side) -> Nat:
  P.height(plan, P.next(s, side))

# This ramp leaves the tile on this side, going up or down.
def leaves(r: M.Ramp, +s: P.Spot, +side: P.Side) -> Bool:
  M.Ramp{low, up} = r
  P.same_spot(low, s) && M.same_side(up, side)

def arrives(r: M.Ramp, +s: P.Spot, +side: P.Side) -> Bool:
  M.Ramp{low, +up} = r
  P.same_spot(P.next(low, up), s) && M.same_side(P.opposite(up), side)

def Home(-s: P.Spot, -side: P.Side) -> Type:
  {P.next(P.next(s, side), P.opposite(side)) == s : P.Spot}

# Either a ramp was found, or there is none on this side.
def Heads(+plan: P.Plan, +kept: Bool, +rs: List<&2, M.Ramp>, +s: P.Spot, +side: P.Side, +y: Nat) -> Type:
  Or(Pair({y == far(plan, s, side) : Nat}, B.Yes(E.rule(plan, kept, s, side))),
    Pair({y == P.height(plan, s) : Nat}, Home(s, side) -> E.OnList(s, side, rs) -> Empty))

def ramp_eq(-a: P.Spot, -b: P.Side, -c: P.Spot, -d: P.Side, ac: {a == c : P.Spot}, bd: {b == d : P.Side}) ->
    {M.Ramp{a, b} == M.Ramp{c, d} : M.Ramp}:
  %ac : {M.Ramp{a, b} == M.Ramp{_, d} : M.Ramp}
  %bd : {M.Ramp{a, b} == M.Ramp{a, _} : M.Ramp}
  {==}

def goes_up.at(+plan: P.Plan, +kept: Bool, +rest: List<&2, M.Ramp>, +low: P.Spot, +up: P.Side, +s: P.Spot, +side: P.Side,
    here: Pair({low == s : P.Spot}, {up == side : P.Side}), fits: E.Fits(plan, kept, M.Ramp{low, up})) ->
    Heads(plan, kept, M.Ramp{low, up} <> rest, s, side, far(plan, low, up)):
  (at, to) = here
  (one, _) = fits
  %at : Heads(plan, kept, M.Ramp{low, up} <> rest, _, side, far(plan, low, up))
  %to : Heads(plan, kept, M.Ramp{low, up} <> rest, low, _, far(plan, low, up))
  Inl{({==}, one)}

def goes_up(+plan: P.Plan, +kept: Bool, +rest: List<&2, M.Ramp>, +low: P.Spot, +up: P.Side, +s: P.Spot, +side: P.Side,
    yes: Pair(B.Yes(leaves(M.Ramp{low, up}, s, side)), B.Yes(leaves(M.Ramp{low, up}, s, side))), fits: E.Fits(plan, kept, M.Ramp{low, up})) ->
    Heads(plan, kept, M.Ramp{low, up} <> rest, s, side, far(plan, low, up)):
  (one, other) = yes
  goes_up.at(plan, kept, rest, low, up, s, side,
    (B.same_spot(low, s, B.and_left(P.same_spot(low, s), M.same_side(up, side), one)),
      same_side(up, side, B.and_right(P.same_spot(low, s), M.same_side(up, side), other))), fits)

def goes_down.on(+plan: P.Plan, +kept: Bool, +rest: List<&2, M.Ramp>, +low: P.Spot, +up: P.Side,
    home: Home(low, up), other: B.Yes(E.rule(plan, kept, P.next(low, up), P.opposite(up)))) ->
    Heads(plan, kept, M.Ramp{low, up} <> rest, P.next(low, up), P.opposite(up), P.height(plan, low)):
  Inl{(%Equal.sym(P.Spot, P.next(P.next(low, up), P.opposite(up)), low, home) : {P.height(plan, low) == P.height(plan, _) : Nat}
      {==}, other)}

def goes_down.at(+plan: P.Plan, +kept: Bool, +rest: List<&2, M.Ramp>, +low: P.Spot, +up: P.Side, +s: P.Spot, +side: P.Side,
    here: Pair({P.next(low, up) == s : P.Spot}, {P.opposite(up) == side : P.Side}), fits: E.Fits(plan, kept, M.Ramp{low, up})) ->
    Heads(plan, kept, M.Ramp{low, up} <> rest, s, side, P.height(plan, low)):
  (at, to) = here
  (one, other) = fits
  %at : Heads(plan, kept, M.Ramp{low, up} <> rest, _, side, P.height(plan, low))
  %to : Heads(plan, kept, M.Ramp{low, up} <> rest, P.next(low, up), _, P.height(plan, low))
  goes_down.on(plan, kept, rest, low, up, D.home(plan, low, up, E.rule_joined(plan, kept, low, up, one)), other)

def goes_down(+plan: P.Plan, +kept: Bool, +rest: List<&2, M.Ramp>, +low: P.Spot, +up: P.Side, +s: P.Spot, +side: P.Side,
    yes: Pair(B.Yes(arrives(M.Ramp{low, up}, s, side)), B.Yes(arrives(M.Ramp{low, up}, s, side))), fits: E.Fits(plan, kept, M.Ramp{low, up})) ->
    Heads(plan, kept, M.Ramp{low, up} <> rest, s, side, P.height(plan, low)):
  (one, other) = yes
  goes_down.at(plan, kept, rest, low, up, s, side,
    (B.same_spot(P.next(low, up), s, B.and_left(P.same_spot(P.next(low, up), s), M.same_side(P.opposite(up), side), one)),
      same_side(P.opposite(up), side, B.and_right(P.same_spot(P.next(low, up), s), M.same_side(P.opposite(up), side), other))), fits)

def leaves_same(+s: P.Spot, +side: P.Side) -> B.Yes(leaves(M.Ramp{s, side}, s, side)):
  B.and_both(P.same_spot(s, s), M.same_side(side, side), B.spot_same(s), side_same(side))

def arrives_same(+s: P.Spot, +side: P.Side, home: Home(s, side)) -> B.Yes(arrives(M.Ramp{P.next(s, side), P.opposite(side)}, s, side)):
  B.and_both(P.same_spot(P.next(P.next(s, side), P.opposite(side)), s), M.same_side(P.opposite(P.opposite(side)), side),
    B.spots_same(P.next(P.next(s, side), P.opposite(side)), s, home),
    %Equal.sym(P.Side, P.opposite(P.opposite(side)), side, B.opposite_twice(side)) : B.Yes(M.same_side(_, side))
      side_same(side))

# A ramp that neither leaves nor arrives here isn't the one on this side.
def not_first(+r: M.Ramp, +rest: List<&2, M.Ramp>, +s: P.Spot, +side: P.Side,
    no1: B.No(leaves(r, s, side)), no2: B.No(arrives(r, s, side)), home: Home(s, side),
    none: Home(s, side) -> E.OnList(s, side, rest) -> Empty, on: E.OnList(s, side, r <> rest)) -> Empty:
  match on:
    case Inl{Inl{e}}:
      O.clash(leaves(r, s, side), no1, %Equal.sym(M.Ramp, r, M.Ramp{s, side}, e) : B.Yes(leaves(_, s, side))
        leaves_same(s, side))
    case Inl{Inr{in}}:
      none(home, Inl{in})
    case Inr{Inl{e}}:
      O.clash(arrives(r, s, side), no2, %Equal.sym(M.Ramp, r, M.Ramp{P.next(s, side), P.opposite(side)}, e) : B.Yes(arrives(_, s, side))
        arrives_same(s, side, home))
    case Inr{Inr{in}}:
      none(home, Inr{in})

def heads_later(+plan: P.Plan, +kept: Bool, +low: P.Spot, +up: P.Side, +rest: List<&2, M.Ramp>, +s: P.Spot, +side: P.Side, +y: Nat,
    no1: B.No(leaves(M.Ramp{low, up}, s, side)), no2: B.No(arrives(M.Ramp{low, up}, s, side)),
    later: Heads(plan, kept, rest, s, side, y)) -> Heads(plan, kept, M.Ramp{low, up} <> rest, s, side, y):
  match later:
    case Inl{found}:
      Inl{found}
    case Inr{(e, none)}:
      Inr{(e, home => on => not_first(M.Ramp{low, up}, rest, s, side, no1, no2, home, none, on))}

def Head(+plan: P.Plan, +kept: Bool, +rs: List<&2, M.Ramp>) -> Type:
  @r: M.Ramp -> I.In(r, rs) -> E.Fits(plan, kept, r)

def heads_down.yes(+plan: P.Plan, +kept: Bool, +low: P.Spot, +up: P.Side, +rest: List<&2, M.Ramp>, +s: P.Spot, +side: P.Side, +y: Nat,
    yes: Pair(B.Yes(arrives(M.Ramp{low, up}, s, side)), Pair(B.Yes(arrives(M.Ramp{low, up}, s, side)), B.Yes(arrives(M.Ramp{low, up}, s, side)))),
    fits: E.Fits(plan, kept, M.Ramp{low, up})) ->
    Heads(plan, kept, M.Ramp{low, up} <> rest, s, side,
      Bool.pick(Nat, arrives(M.Ramp{low, up}, s, side), P.height(plan, low), y)):
  (one, others) = yes
  %Equal.sym(Bool, arrives(M.Ramp{low, up}, s, side), True{}, one) :
    Heads(plan, kept, M.Ramp{low, up} <> rest, s, side, Bool.pick(Nat, _, P.height(plan, low), y))
  goes_down(plan, kept, rest, low, up, s, side, others, fits)

def heads_down.no(+plan: P.Plan, +kept: Bool, +low: P.Spot, +up: P.Side, +rest: List<&2, M.Ramp>, +s: P.Spot, +side: P.Side, +y: Nat,
    no1: B.No(leaves(M.Ramp{low, up}, s, side)), no2: Pair(B.No(arrives(M.Ramp{low, up}, s, side)), B.No(arrives(M.Ramp{low, up}, s, side))),
    later: Heads(plan, kept, rest, s, side, y)) ->
    Heads(plan, kept, M.Ramp{low, up} <> rest, s, side,
      Bool.pick(Nat, arrives(M.Ramp{low, up}, s, side), P.height(plan, low), y)):
  (one, other) = no2
  %Equal.sym(Bool, arrives(M.Ramp{low, up}, s, side), False{}, one) :
    Heads(plan, kept, M.Ramp{low, up} <> rest, s, side, Bool.pick(Nat, _, P.height(plan, low), y))
  heads_later(plan, kept, low, up, rest, s, side, y, no1, other, later)

def heads_down(+plan: P.Plan, +kept: Bool, +low: P.Spot, +up: P.Side, +rest: List<&2, M.Ramp>, +s: P.Spot, +side: P.Side, +y: Nat,
    no1: B.No(leaves(M.Ramp{low, up}, s, side)),
    down: Or(B.Yes(arrives(M.Ramp{low, up}, s, side)), B.No(arrives(M.Ramp{low, up}, s, side))),
    fits: Head(plan, kept, M.Ramp{low, up} <> rest), later: Head(plan, kept, rest) -> Heads(plan, kept, rest, s, side, y)) ->
    Heads(plan, kept, M.Ramp{low, up} <> rest, s, side,
      Bool.pick(Nat, arrives(M.Ramp{low, up}, s, side), P.height(plan, low), y)):
  match down:
    case Inl{yes}:
      heads_down.yes(plan, kept, low, up, rest, s, side, y, B.three(arrives(M.Ramp{low, up}, s, side), True{}, yes), fits(M.Ramp{low, up}, Inl{{==}}))
    case Inr{no}:
      heads_down.no(plan, kept, low, up, rest, s, side, y, no1, N.two(Bool, arrives(M.Ramp{low, up}, s, side), False{}, no),
        later(+r => in => fits(r, Inr{in})))

def heads_up.yes(+plan: P.Plan, +kept: Bool, +low: P.Spot, +up: P.Side, +rest: List<&2, M.Ramp>, +s: P.Spot, +side: P.Side, +z: Nat,
    yes: Pair(B.Yes(leaves(M.Ramp{low, up}, s, side)), Pair(B.Yes(leaves(M.Ramp{low, up}, s, side)), B.Yes(leaves(M.Ramp{low, up}, s, side)))),
    fits: E.Fits(plan, kept, M.Ramp{low, up})) ->
    Heads(plan, kept, M.Ramp{low, up} <> rest, s, side, Bool.pick(Nat, leaves(M.Ramp{low, up}, s, side), far(plan, low, up), z)):
  (one, others) = yes
  %Equal.sym(Bool, leaves(M.Ramp{low, up}, s, side), True{}, one) :
    Heads(plan, kept, M.Ramp{low, up} <> rest, s, side, Bool.pick(Nat, _, far(plan, low, up), z))
  goes_up(plan, kept, rest, low, up, s, side, others, fits)

def heads_up.no(+plan: P.Plan, +kept: Bool, +low: P.Spot, +up: P.Side, +rest: List<&2, M.Ramp>, +s: P.Spot, +side: P.Side, +y: Nat,
    no: Pair(B.No(leaves(M.Ramp{low, up}, s, side)), B.No(leaves(M.Ramp{low, up}, s, side))),
    fits: Head(plan, kept, M.Ramp{low, up} <> rest), later: Head(plan, kept, rest) -> Heads(plan, kept, rest, s, side, y)) ->
    Heads(plan, kept, M.Ramp{low, up} <> rest, s, side, Bool.pick(Nat, leaves(M.Ramp{low, up}, s, side), far(plan, low, up),
      Bool.pick(Nat, arrives(M.Ramp{low, up}, s, side), P.height(plan, low), y))):
  (one, other) = no
  %Equal.sym(Bool, leaves(M.Ramp{low, up}, s, side), False{}, one) :
    Heads(plan, kept, M.Ramp{low, up} <> rest, s, side, Bool.pick(Nat, _, far(plan, low, up),
      Bool.pick(Nat, arrives(M.Ramp{low, up}, s, side), P.height(plan, low), y)))
  heads_down(plan, kept, low, up, rest, s, side, y, other, B.either(arrives(M.Ramp{low, up}, s, side)), fits, later)

def heads_up(+plan: P.Plan, +kept: Bool, +low: P.Spot, +up: P.Side, +rest: List<&2, M.Ramp>, +s: P.Spot, +side: P.Side, +y: Nat,
    goes: Or(B.Yes(leaves(M.Ramp{low, up}, s, side)), B.No(leaves(M.Ramp{low, up}, s, side))),
    fits: Head(plan, kept, M.Ramp{low, up} <> rest), later: Head(plan, kept, rest) -> Heads(plan, kept, rest, s, side, y)) ->
    Heads(plan, kept, M.Ramp{low, up} <> rest, s, side,
      Bool.pick(Nat, leaves(M.Ramp{low, up}, s, side), far(plan, low, up),
        Bool.pick(Nat, arrives(M.Ramp{low, up}, s, side), P.height(plan, low), y))):
  match goes:
    case Inl{yes}:
      heads_up.yes(plan, kept, low, up, rest, s, side, Bool.pick(Nat, arrives(M.Ramp{low, up}, s, side), P.height(plan, low), y),
        B.three(leaves(M.Ramp{low, up}, s, side), True{}, yes), fits(M.Ramp{low, up}, Inl{{==}}))
    case Inr{no}:
      heads_up.no(plan, kept, low, up, rest, s, side, y, N.two(Bool, leaves(M.Ramp{low, up}, s, side), False{}, no), fits, later)

def nothing(-s: P.Spot, -side: P.Side, on: E.OnList(s, side, Nil{})) -> Empty:
  match on:
    case Inl{no}:
      no
    case Inr{no}:
      no

def heads(+plan: P.Plan, +kept: Bool, rs: List<&2, M.Ramp>, +s: P.Spot, +side: P.Side, fits: Head(plan, kept, rs)) ->
    Heads(plan, kept, rs, s, side, M.heads(plan, rs, s, side)):
  match rs:
    case Nil{}:
      Inr{({==}, home => on => nothing(s, side, on))}
    case Con{M.Ramp{+low, +up}, +rest}:
      heads_up(plan, kept, low, up, rest, s, side, M.heads(plan, rest, s, side), B.either(leaves(M.Ramp{low, up}, s, side)),
        fits, heads(plan, kept, rest, s, side))

def missed(+plan: P.Plan, +kept: Bool, +rs: List<&2, M.Ramp>, +s: P.Spot, +side: P.Side,
    yes: Pair(B.Yes(E.rule(plan, kept, s, side)), B.Yes(E.rule(plan, kept, s, side))),
    none: Home(s, side) -> E.OnList(s, side, rs) -> Empty,
    lists: @s: P.Spot -> @side: P.Side -> B.Yes(E.rule(plan, kept, s, side)) -> E.OnList(s, side, rs)) -> Empty:
  (one, other) = yes
  none(D.home(plan, s, side, E.rule_joined(plan, kept, s, side, one)), lists(s, side, other))

# The model's height on this side is the neighbor's when the rule holds, and the tile's own when it doesn't.
def heads_rule.at(+plan: P.Plan, +kept: Bool, +rs: List<&2, M.Ramp>, +s: P.Spot, +side: P.Side,
    yes: Or(B.Yes(E.rule(plan, kept, s, side)), B.No(E.rule(plan, kept, s, side))), +y: Nat, view: Heads(plan, kept, rs, s, side, y),
    lists: @s: P.Spot -> @side: P.Side -> B.Yes(E.rule(plan, kept, s, side)) -> E.OnList(s, side, rs)) ->
    {y == Bool.pick(Nat, E.rule(plan, kept, s, side), far(plan, s, side), P.height(plan, s)) : Nat}:
  match yes view:
    case _ Inl{(e, r)}:
      %Equal.sym(Bool, E.rule(plan, kept, s, side), True{}, r) : {y == Bool.pick(Nat, _, far(plan, s, side), P.height(plan, s)) : Nat}
      e
    case Inr{no} Inr{(e, _)}:
      %Equal.sym(Bool, E.rule(plan, kept, s, side), False{}, no) : {y == Bool.pick(Nat, _, far(plan, s, side), P.height(plan, s)) : Nat}
      e
    case Inl{r} Inr{(e, none)}:
      Empty.absurd({y == Bool.pick(Nat, E.rule(plan, kept, s, side), far(plan, s, side), P.height(plan, s)) : Nat},
        missed(plan, kept, rs, s, side, N.two(Bool, E.rule(plan, kept, s, side), True{}, r), none, lists))

def heads_rule(+plan: P.Plan, +kept: Bool, +rs: List<&2, M.Ramp>, +s: P.Spot, +side: P.Side, agree: E.Agree(plan, kept, rs)) ->
    {M.heads(plan, rs, s, side) == Bool.pick(Nat, E.rule(plan, kept, s, side), far(plan, s, side), P.height(plan, s)) : Nat}:
  (fits, lists) = agree
  heads_rule.at(plan, kept, rs, s, side, B.either(E.rule(plan, kept, s, side)), M.heads(plan, rs, s, side), heads(plan, kept, rs, s, side, fits), lists)
