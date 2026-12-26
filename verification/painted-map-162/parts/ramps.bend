import Base
import ../../highest-support-162/order.bend as O
import ../map.bend as P
import ../subject.bend as M
import ../statements.bend as L
import ./numbers.bend as N
import ./logic.bend as B

# The model's list holds exactly the ramps that the rule asks for.

# ---------------- Links ----------------

def and_true(b: Bool) -> {b && True{} == b : Bool}:
  match b:
    case True{}:
      {==}
    case False{}:
      {==}

def and_false(b: Bool) -> {b && False{} == False{} : Bool}:
  match b:
    case True{}:
      {==}
    case False{}:
      {==}

def sub_le(a: Nat, +b: Nat, +r: Nat) -> {Nat.is_le(Nat.sub(a, b), r) == Nat.is_le(a, Nat.add(b, r)) : Bool}:
  match a b:
    case 0n b:
      Equal.trans(Bool, Nat.is_le(0n, r), True{}, Nat.is_le(0n, Nat.add(b, r)), O.zero_le(r),
        Equal.sym(Bool, Nat.is_le(0n, Nat.add(b, r)), True{}, O.zero_le(Nat.add(b, r))))
    case 1n+p 0n:
      {==}
    case 1n+p 1n+q:
      sub_le(p, q, r)

def max_le(a: Nat, b: Nat, +c: Nat) -> {Nat.is_le(Nat.max(a, b), c) == Nat.is_le(a, c) && Nat.is_le(b, c) : Bool}:
  match a b c:
    case 0n b c:
      %Equal.sym(Bool, Nat.is_le(0n, c), True{}, O.zero_le(c)) : {Nat.is_le(b, c) == _ && Nat.is_le(b, c) : Bool}
      {==}
    case 1n+p 0n c:
      %Equal.sym(Bool, Nat.is_le(0n, c), True{}, O.zero_le(c)) : {Nat.is_le(1n+p, c) == Nat.is_le(1n+p, c) && _ : Bool}
      Equal.sym(Bool, Nat.is_le(1n+p, c) && True{}, Nat.is_le(1n+p, c), and_true(Nat.is_le(1n+p, c)))
    case 1n+p 1n+q 0n:
      {==}
    case 1n+p 1n+q 1n+r:
      max_le(p, q, r)

def apart(+h: Nat, +k: Nat, +reach: Nat) ->
    {Nat.is_le(Nat.max(Nat.sub(h, k), Nat.sub(k, h)), reach) ==
      Nat.is_le(h, Nat.add(k, reach)) && Nat.is_le(k, Nat.add(h, reach)) : Bool}:
  %sub_le(h, k, reach) : {Nat.is_le(Nat.max(Nat.sub(h, k), Nat.sub(k, h)), reach) == _ && Nat.is_le(k, Nat.add(h, reach)) : Bool}
  %sub_le(k, h, reach) : {Nat.is_le(Nat.max(Nat.sub(h, k), Nat.sub(k, h)), reach) == Nat.is_le(Nat.sub(h, k), reach) && _ : Bool}
  max_le(Nat.sub(h, k), Nat.sub(k, h), reach)

def shuffle(here: Bool, inside: Bool, there: Bool, open: Bool, near: Bool, -one: Bool, -other: Bool,
    e: {near == one && other : Bool}) ->
    {here && inside && there && near && open == inside && here && there && open && one && other : Bool}:
  match here inside there open:
    case True{} True{} True{} True{}:
      Equal.trans(Bool, near && True{}, near, one && other, and_true(near), e)
    case True{} True{} True{} False{}:
      and_false(near)
    case True{} True{} False{} _:
      {==}
    case True{} False{} _ _:
      {==}
    case False{} True{} _ _:
      {==}
    case False{} False{} _ _:
      {==}

def link(plan: P.Plan, +s: P.Spot, +side: P.Side) -> {M.link(plan, s, side) == L.joined(plan, s, side) : Bool}:
  match plan:
    case P.Plan{+tiles, +walls, +finishes, +reach, +steep}:
      +plan = {P.Plan{tiles, walls, finishes, reach, steep} : P.Plan}
      +h = P.height(plan, s)
      +k = P.height(plan, P.next(s, side))
      shuffle(P.painted(plan, s), P.inside(s, side), P.painted(plan, P.next(s, side)), Bool.not(P.walled(plan, s, side)),
        Nat.is_le(Nat.max(Nat.sub(h, k), Nat.sub(k, h)), reach),
        Nat.is_le(h, Nat.add(k, reach)), Nat.is_le(k, Nat.add(h, reach)), apart(h, k, reach))

# ---------------- The one way up ----------------

def of_side(side: P.Side, e: Bool, s: Bool, w: Bool, n: Bool) -> Bool:
  match side:
    case P.East{}:
      e
    case P.South{}:
      s
    case P.West{}:
      w
    case P.North{}:
      n

def add_way(+at: P.Spot, +side: P.Side, yes: Bool, +rest: List<&2, M.Ramp>) -> List<&2, M.Ramp>:
  Bool.pick(List<&2, M.Ramp>, yes, M.Ramp{at, side} <> rest, rest)

def ways(+at: P.Spot, e: Bool, s: Bool, w: Bool, n: Bool) -> List<&2, M.Ramp>:
  add_way(at, P.East{}, e, add_way(at, P.South{}, s, add_way(at, P.West{}, w, add_way(at, P.North{}, n, Nil{}))))

def count(e: Bool, s: Bool, w: Bool, n: Bool) -> Nat:
  Nat.add(Nat.add(Nat.add(L.one(e), L.one(s)), L.one(w)), L.one(n))

def Only(-e: Bool, -s: Bool, -w: Bool, -n: Bool, -side: P.Side) -> Type:
  @up: P.Side -> B.Yes(of_side(up, e, s, w, n)) -> {side == up : P.Side}

# Not exactly one way up, and then no ramp. Or exactly one, and it is the only one listed.
def Ways(-plan: P.Plan, -at: P.Spot, -e: Bool, -s: Bool, -w: Bool, -n: Bool) -> Type:
  Or(Pair(B.No(Nat.is_eq(count(e, s, w, n), 1n)), {M.infer.one(plan, ways(at, e, s, w, n)) == Nil{} : List<&2, M.Ramp>}),
    Exists(P.Side, side => Pair(Pair(B.Yes(Nat.is_eq(count(e, s, w, n), 1n)), B.Yes(of_side(side, e, s, w, n))),
      Pair({ways(at, e, s, w, n) == [M.Ramp{at, side}] : List<&2, M.Ramp>}, Only(e, s, w, n, side)))))

def only_east(up: P.Side, yes: B.Yes(of_side(up, True{}, False{}, False{}, False{}))) -> {P.East{} == up : P.Side}:
  match up:
    case P.East{}:
      {==}
    case P.South{}:
      Empty.absurd({P.East{} == P.South{} : P.Side}, O.false_not_true(yes))
    case P.West{}:
      Empty.absurd({P.East{} == P.West{} : P.Side}, O.false_not_true(yes))
    case P.North{}:
      Empty.absurd({P.East{} == P.North{} : P.Side}, O.false_not_true(yes))

def only_south(up: P.Side, yes: B.Yes(of_side(up, False{}, True{}, False{}, False{}))) -> {P.South{} == up : P.Side}:
  match up:
    case P.East{}:
      Empty.absurd({P.South{} == P.East{} : P.Side}, O.false_not_true(yes))
    case P.South{}:
      {==}
    case P.West{}:
      Empty.absurd({P.South{} == P.West{} : P.Side}, O.false_not_true(yes))
    case P.North{}:
      Empty.absurd({P.South{} == P.North{} : P.Side}, O.false_not_true(yes))

def only_west(up: P.Side, yes: B.Yes(of_side(up, False{}, False{}, True{}, False{}))) -> {P.West{} == up : P.Side}:
  match up:
    case P.East{}:
      Empty.absurd({P.West{} == P.East{} : P.Side}, O.false_not_true(yes))
    case P.South{}:
      Empty.absurd({P.West{} == P.South{} : P.Side}, O.false_not_true(yes))
    case P.West{}:
      {==}
    case P.North{}:
      Empty.absurd({P.West{} == P.North{} : P.Side}, O.false_not_true(yes))

def only_north(up: P.Side, yes: B.Yes(of_side(up, False{}, False{}, False{}, True{}))) -> {P.North{} == up : P.Side}:
  match up:
    case P.East{}:
      Empty.absurd({P.North{} == P.East{} : P.Side}, O.false_not_true(yes))
    case P.South{}:
      Empty.absurd({P.North{} == P.South{} : P.Side}, O.false_not_true(yes))
    case P.West{}:
      Empty.absurd({P.North{} == P.West{} : P.Side}, O.false_not_true(yes))
    case P.North{}:
      {==}

def ways_view(plan: P.Plan, -at: P.Spot, e: Bool, s: Bool, w: Bool, n: Bool) -> Ways(plan, at, e, s, w, n):
  match plan e s w n:
    case P.Plan{_, _, _, _, _} True{} True{} True{} True{}:
      Inl{({==}, {==})}
    case P.Plan{_, _, _, _, _} True{} True{} True{} False{}:
      Inl{({==}, {==})}
    case P.Plan{_, _, _, _, _} True{} True{} False{} True{}:
      Inl{({==}, {==})}
    case P.Plan{_, _, _, _, _} True{} True{} False{} False{}:
      Inl{({==}, {==})}
    case P.Plan{_, _, _, _, _} True{} False{} True{} True{}:
      Inl{({==}, {==})}
    case P.Plan{_, _, _, _, _} True{} False{} True{} False{}:
      Inl{({==}, {==})}
    case P.Plan{_, _, _, _, _} True{} False{} False{} True{}:
      Inl{({==}, {==})}
    case P.Plan{_, _, _, _, _} True{} False{} False{} False{}:
      Inr{(P.East{}, (({==}, {==}), ({==}, up => yes => only_east(up, yes))))}
    case P.Plan{_, _, _, _, _} False{} True{} True{} True{}:
      Inl{({==}, {==})}
    case P.Plan{_, _, _, _, _} False{} True{} True{} False{}:
      Inl{({==}, {==})}
    case P.Plan{_, _, _, _, _} False{} True{} False{} True{}:
      Inl{({==}, {==})}
    case P.Plan{_, _, _, _, _} False{} True{} False{} False{}:
      Inr{(P.South{}, (({==}, {==}), ({==}, up => yes => only_south(up, yes))))}
    case P.Plan{_, _, _, _, _} False{} False{} True{} True{}:
      Inl{({==}, {==})}
    case P.Plan{_, _, _, _, _} False{} False{} True{} False{}:
      Inr{(P.West{}, (({==}, {==}), ({==}, up => yes => only_west(up, yes))))}
    case P.Plan{_, _, _, _, _} False{} False{} False{} True{}:
      Inr{(P.North{}, (({==}, {==}), ({==}, up => yes => only_north(up, yes))))}
    case P.Plan{_, _, _, _, _} False{} False{} False{} False{}:
      Inl{({==}, {==})}

# ---------------- The ramp that one tile asks for ----------------

def higher(+plan: P.Plan, +s: P.Spot, +side: P.Side) -> Bool:
  Nat.is_lt(P.height(plan, s), P.height(plan, P.next(s, side)))

def rising(+plan: P.Plan, +s: P.Spot) ->
    {M.rising(plan, s) == ways(s, L.uphill(plan, s, P.East{}), L.uphill(plan, s, P.South{}),
      L.uphill(plan, s, P.West{}), L.uphill(plan, s, P.North{})) : List<&2, M.Ramp>}:
  %link(plan, s, P.East{}) : {M.rising(plan, s) == ways(s, _ && higher(plan, s, P.East{}), L.uphill(plan, s, P.South{}),
    L.uphill(plan, s, P.West{}), L.uphill(plan, s, P.North{})) : List<&2, M.Ramp>}
  %link(plan, s, P.South{}) : {M.rising(plan, s) == ways(s, M.link(plan, s, P.East{}) && higher(plan, s, P.East{}),
    _ && higher(plan, s, P.South{}), L.uphill(plan, s, P.West{}), L.uphill(plan, s, P.North{})) : List<&2, M.Ramp>}
  %link(plan, s, P.West{}) : {M.rising(plan, s) == ways(s, M.link(plan, s, P.East{}) && higher(plan, s, P.East{}),
    M.link(plan, s, P.South{}) && higher(plan, s, P.South{}), _ && higher(plan, s, P.West{}), L.uphill(plan, s, P.North{})) : List<&2, M.Ramp>}
  %link(plan, s, P.North{}) : {M.rising(plan, s) == ways(s, M.link(plan, s, P.East{}) && higher(plan, s, P.East{}),
    M.link(plan, s, P.South{}) && higher(plan, s, P.South{}), M.link(plan, s, P.West{}) && higher(plan, s, P.West{}),
    _ && higher(plan, s, P.North{})) : List<&2, M.Ramp>}
  {==}

# What the model adds to its list for the tile at `s`.
def asked(+plan: P.Plan, +s: P.Spot) -> List<&2, M.Ramp>:
  Bool.pick(List<&2, M.Ramp>, P.smooth(plan, s), M.infer.one(plan, M.rising(plan, s)), Nil{})

# Nothing, and then no side is asked for. Or one ramp, on the only side asked for.
def Asked(-plan: P.Plan, -s: P.Spot) -> Type:
  Or(Pair({asked(plan, s) == Nil{} : List<&2, M.Ramp>}, @up: P.Side -> B.Yes(L.asks(plan, s, up)) -> Empty),
    Exists(P.Side, side => Pair({asked(plan, s) == [M.Ramp{s, side}] : List<&2, M.Ramp>},
      Pair(B.Yes(L.asks(plan, s, side)), @up: P.Side -> B.Yes(L.asks(plan, s, up)) -> {side == up : P.Side}))))

def low_enough(+plan: P.Plan, +s: P.Spot, +up: P.Side) -> Bool:
  P.Plan{_, _, _, _, steep} = plan
  Nat.is_le(P.height(plan, P.next(s, up)), Nat.add(P.height(plan, s), steep))

def parts(+plan: P.Plan, +s: P.Spot, +up: P.Side, asks: B.Yes(L.asks(plan, s, up))) ->
    B.And4(P.smooth(plan, s), L.uphill(plan, s, up), Nat.is_eq(L.ways_up(plan, s), 1n), low_enough(plan, s, up)):
  match plan:
    case P.Plan{+tiles, +walls, +finishes, +reach, +steep}:
      +plan = {P.Plan{tiles, walls, finishes, reach, steep} : P.Plan}
      B.and4(P.smooth(plan, s), L.uphill(plan, s, up), Nat.is_eq(L.ways_up(plan, s), 1n), low_enough(plan, s, up), asks)

def of_uphill(-plan: P.Plan, -s: P.Spot, up: P.Side, yes: B.Yes(L.uphill(plan, s, up))) ->
    B.Yes(of_side(up, L.uphill(plan, s, P.East{}), L.uphill(plan, s, P.South{}), L.uphill(plan, s, P.West{}), L.uphill(plan, s, P.North{}))):
  match up:
    case P.East{}:
      yes
    case P.South{}:
      yes
    case P.West{}:
      yes
    case P.North{}:
      yes

def to_uphill(-plan: P.Plan, -s: P.Spot, up: P.Side,
    yes: B.Yes(of_side(up, L.uphill(plan, s, P.East{}), L.uphill(plan, s, P.South{}), L.uphill(plan, s, P.West{}), L.uphill(plan, s, P.North{})))) ->
    B.Yes(L.uphill(plan, s, up)):
  match up:
    case P.East{}:
      yes
    case P.South{}:
      yes
    case P.West{}:
      yes
    case P.North{}:
      yes

def no_smooth(+plan: P.Plan, +s: P.Spot, +up: P.Side, no: B.No(P.smooth(plan, s)),
    all: B.And4(P.smooth(plan, s), L.uphill(plan, s, up), Nat.is_eq(L.ways_up(plan, s), 1n), low_enough(plan, s, up))) -> Empty:
  (smooth, _) = all
  O.clash(P.smooth(plan, s), no, smooth)

def no_count(+plan: P.Plan, +s: P.Spot, +up: P.Side, no: B.No(Nat.is_eq(L.ways_up(plan, s), 1n)),
    all: B.And4(P.smooth(plan, s), L.uphill(plan, s, up), Nat.is_eq(L.ways_up(plan, s), 1n), low_enough(plan, s, up))) -> Empty:
  (_, (_, (one, _))) = all
  O.clash(Nat.is_eq(L.ways_up(plan, s), 1n), no, one)

def no_steep(+plan: P.Plan, +s: P.Spot, +side: P.Side, +up: P.Side, no: B.No(low_enough(plan, s, side)),
    all: B.And4(P.smooth(plan, s), L.uphill(plan, s, up), Nat.is_eq(L.ways_up(plan, s), 1n), low_enough(plan, s, up)),
    only: @up: P.Side -> B.Yes(of_side(up, L.uphill(plan, s, P.East{}), L.uphill(plan, s, P.South{}), L.uphill(plan, s, P.West{}), L.uphill(plan, s, P.North{}))) -> {side == up : P.Side}) -> Empty:
  (_, (climbs, (_, low))) = all
  O.clash(low_enough(plan, s, side), no,
    %Equal.sym(P.Side, side, up, only(up, of_uphill(plan, s, up, climbs))) : B.Yes(low_enough(plan, s, _))
      low)

def only_up(+plan: P.Plan, +s: P.Spot, +side: P.Side, +up: P.Side,
    all: B.And4(P.smooth(plan, s), L.uphill(plan, s, up), Nat.is_eq(L.ways_up(plan, s), 1n), low_enough(plan, s, up)),
    only: @up: P.Side -> B.Yes(of_side(up, L.uphill(plan, s, P.East{}), L.uphill(plan, s, P.South{}), L.uphill(plan, s, P.West{}), L.uphill(plan, s, P.North{}))) -> {side == up : P.Side}) -> {side == up : P.Side}:
  (_, (climbs, _)) = all
  only(up, of_uphill(plan, s, up, climbs))

def asks_from(+plan: P.Plan, +s: P.Spot, +up: P.Side, smooth: B.Yes(P.smooth(plan, s)), climbs: B.Yes(L.uphill(plan, s, up)),
    one: B.Yes(Nat.is_eq(L.ways_up(plan, s), 1n)), low: B.Yes(low_enough(plan, s, up))) -> B.Yes(L.asks(plan, s, up)):
  match plan:
    case P.Plan{+tiles, +walls, +finishes, +reach, +steep}:
      +plan = {P.Plan{tiles, walls, finishes, reach, steep} : P.Plan}
      B.and_both(P.smooth(plan, s) && L.uphill(plan, s, up) && Nat.is_eq(L.ways_up(plan, s), 1n), low_enough(plan, s, up),
        B.and_both(P.smooth(plan, s) && L.uphill(plan, s, up), Nat.is_eq(L.ways_up(plan, s), 1n),
          B.and_both(P.smooth(plan, s), L.uphill(plan, s, up), smooth, climbs), one), low)

def Climbs(+plan: P.Plan, +s: P.Spot, +side: P.Side) -> Type:
  B.Yes(of_side(side, L.uphill(plan, s, P.East{}), L.uphill(plan, s, P.South{}), L.uphill(plan, s, P.West{}), L.uphill(plan, s, P.North{})))

# Smooth uphill is on, so the list for this tile is what `infer.one` makes of its ways up.
def asked_smooth(+plan: P.Plan, +s: P.Spot, smooth: B.Yes(P.smooth(plan, s))) ->
    {asked(plan, s) == M.infer.one(plan, ways(s, L.uphill(plan, s, P.East{}), L.uphill(plan, s, P.South{}),
      L.uphill(plan, s, P.West{}), L.uphill(plan, s, P.North{}))) : List<&2, M.Ramp>}:
  %rising(plan, s) : {asked(plan, s) == M.infer.one(plan, _) : List<&2, M.Ramp>}
  %Equal.sym(Bool, P.smooth(plan, s), True{}, smooth) :
    {Bool.pick(List<&2, M.Ramp>, _, M.infer.one(plan, M.rising(plan, s)), Nil{}) == M.infer.one(plan, M.rising(plan, s)) : List<&2, M.Ramp>}
  {==}

def one_ramp(+plan: P.Plan, +s: P.Spot, +side: P.Side) ->
    {M.infer.one(plan, [M.Ramp{s, side}]) == Bool.pick(List<&2, M.Ramp>, low_enough(plan, s, side), [M.Ramp{s, side}], Nil{}) : List<&2, M.Ramp>}:
  match plan:
    case P.Plan{+tiles, +walls, +finishes, +reach, +steep}:
      +plan = {P.Plan{tiles, walls, finishes, reach, steep} : P.Plan}
      %sub_le(P.height(plan, P.next(s, side)), P.height(plan, s), steep) :
        {M.infer.one(plan, [M.Ramp{s, side}]) == Bool.pick(List<&2, M.Ramp>, _, [M.Ramp{s, side}], Nil{}) : List<&2, M.Ramp>}
      {==}

def asked_one(+plan: P.Plan, +s: P.Spot, +side: P.Side, smooth: B.Yes(P.smooth(plan, s)),
    single: {ways(s, L.uphill(plan, s, P.East{}), L.uphill(plan, s, P.South{}), L.uphill(plan, s, P.West{}), L.uphill(plan, s, P.North{})) ==
      [M.Ramp{s, side}] : List<&2, M.Ramp>}) ->
    {asked(plan, s) == Bool.pick(List<&2, M.Ramp>, low_enough(plan, s, side), [M.Ramp{s, side}], Nil{}) : List<&2, M.Ramp>}:
  %one_ramp(plan, s, side) : {asked(plan, s) == _ : List<&2, M.Ramp>}
  %single : {asked(plan, s) == M.infer.one(plan, _) : List<&2, M.Ramp>}
  asked_smooth(plan, s, smooth)

def asked.yes(+plan: P.Plan, +s: P.Spot, +side: P.Side, low: Pair(B.Yes(low_enough(plan, s, side)), B.Yes(low_enough(plan, s, side))),
    smooth: Pair(B.Yes(P.smooth(plan, s)), B.Yes(P.smooth(plan, s))), one: B.Yes(Nat.is_eq(L.ways_up(plan, s), 1n)),
    climbs: Climbs(plan, s, side),
    single: {ways(s, L.uphill(plan, s, P.East{}), L.uphill(plan, s, P.South{}), L.uphill(plan, s, P.West{}), L.uphill(plan, s, P.North{})) ==
      [M.Ramp{s, side}] : List<&2, M.Ramp>},
    only: @up: P.Side -> Climbs(plan, s, up) -> {side == up : P.Side}) -> Asked(plan, s):
  (low1, low2) = low
  (smooth1, smooth2) = smooth
  Inr{(side, (
    %low1 : {asked(plan, s) == Bool.pick(List<&2, M.Ramp>, _, [M.Ramp{s, side}], Nil{}) : List<&2, M.Ramp>}
      asked_one(plan, s, side, smooth1, single),
    (asks_from(plan, s, side, smooth2, to_uphill(plan, s, side, climbs), one, low2),
      +up => asks => only_up(plan, s, side, up, parts(plan, s, up, asks), only))))}

def asked.no(+plan: P.Plan, +s: P.Spot, +side: P.Side, low: Pair(B.No(low_enough(plan, s, side)), B.No(low_enough(plan, s, side))),
    smooth: Pair(B.Yes(P.smooth(plan, s)), B.Yes(P.smooth(plan, s))),
    single: {ways(s, L.uphill(plan, s, P.East{}), L.uphill(plan, s, P.South{}), L.uphill(plan, s, P.West{}), L.uphill(plan, s, P.North{})) ==
      [M.Ramp{s, side}] : List<&2, M.Ramp>},
    only: @up: P.Side -> Climbs(plan, s, up) -> {side == up : P.Side}) -> Asked(plan, s):
  (low1, low2) = low
  (smooth1, _) = smooth
  Inl{(
    %low1 : {asked(plan, s) == Bool.pick(List<&2, M.Ramp>, _, [M.Ramp{s, side}], Nil{}) : List<&2, M.Ramp>}
      asked_one(plan, s, side, smooth1, single),
    +up => asks => no_steep(plan, s, side, up, low2, parts(plan, s, up, asks), only))}

def asked.off(+plan: P.Plan, +s: P.Spot, no: Pair(B.No(P.smooth(plan, s)), B.No(P.smooth(plan, s)))) -> Asked(plan, s):
  (one, other) = no
  Inl{(%Equal.sym(Bool, P.smooth(plan, s), False{}, one) :
      {Bool.pick(List<&2, M.Ramp>, _, M.infer.one(plan, M.rising(plan, s)), Nil{}) == Nil{} : List<&2, M.Ramp>}
      {==},
    +up => asks => no_smooth(plan, s, up, other, parts(plan, s, up, asks)))}

def asked.low(+plan: P.Plan, +s: P.Spot, +side: P.Side, low: Or(B.Yes(low_enough(plan, s, side)), B.No(low_enough(plan, s, side))),
    smooth: Pair(B.Yes(P.smooth(plan, s)), B.Yes(P.smooth(plan, s))), one: B.Yes(Nat.is_eq(L.ways_up(plan, s), 1n)),
    climbs: Climbs(plan, s, side),
    single: {ways(s, L.uphill(plan, s, P.East{}), L.uphill(plan, s, P.South{}), L.uphill(plan, s, P.West{}), L.uphill(plan, s, P.North{})) ==
      [M.Ramp{s, side}] : List<&2, M.Ramp>},
    only: @up: P.Side -> Climbs(plan, s, up) -> {side == up : P.Side}) -> Asked(plan, s):
  match low:
    case Inl{yes}:
      asked.yes(plan, s, side, N.two(Bool, low_enough(plan, s, side), True{}, yes), smooth, one, climbs, single, only)
    case Inr{no}:
      asked.no(plan, s, side, N.two(Bool, low_enough(plan, s, side), False{}, no), smooth, single, only)

def asked.ways(+plan: P.Plan, +s: P.Spot, smooth: Pair(B.Yes(P.smooth(plan, s)), B.Yes(P.smooth(plan, s))),
    view: Ways(plan, s, L.uphill(plan, s, P.East{}), L.uphill(plan, s, P.South{}), L.uphill(plan, s, P.West{}), L.uphill(plan, s, P.North{}))) ->
    Asked(plan, s):
  match smooth:
    case (one, other):
      match view:
        case Inl{(many, none)}:
          Inl{(Equal.trans(List<&2, M.Ramp>, asked(plan, s), M.infer.one(plan, ways(s, L.uphill(plan, s, P.East{}), L.uphill(plan, s, P.South{}),
              L.uphill(plan, s, P.West{}), L.uphill(plan, s, P.North{}))), Nil{}, asked_smooth(plan, s, one), none),
            +up => asks => no_count(plan, s, up, many, parts(plan, s, up, asks)))}
        case Inr{(+side, ((count, climbs), (single, only)))}:
          asked.low(plan, s, side, B.either(low_enough(plan, s, side)), (one, other), count, climbs, single, only)

def asked_view.on(+plan: P.Plan, +s: P.Spot, smooth: Or(B.Yes(P.smooth(plan, s)), B.No(P.smooth(plan, s)))) -> Asked(plan, s):
  match smooth:
    case Inl{yes}:
      asked.ways(plan, s, N.two(Bool, P.smooth(plan, s), True{}, yes),
        ways_view(plan, s, L.uphill(plan, s, P.East{}), L.uphill(plan, s, P.South{}), L.uphill(plan, s, P.West{}), L.uphill(plan, s, P.North{})))
    case Inr{no}:
      asked.off(plan, s, N.two(Bool, P.smooth(plan, s), False{}, no))

def asked_view(+plan: P.Plan, +s: P.Spot) -> Asked(plan, s):
  asked_view.on(plan, s, B.either(P.smooth(plan, s)))
