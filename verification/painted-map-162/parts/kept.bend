import Base
import ../../highest-support-162/order.bend as O
import ../map.bend as P
import ../subject.bend as M
import ../statements.bend as L
import ./numbers.bend as N
import ./logic.bend as B
import ./ramps.bend as R
import ./listed.bend as I
import ./sides.bend as D
import ./meets.bend as E
import ./heads.bend as H

# The model's two lists agree with the rules: every asked ramp with `wanted`, and what is
# left without the junctions with `ramp`.

def all(+plan: P.Plan) -> List<&2, M.Ramp>:
  M.infer(plan, I.tiles_of(plan))

def asks_joined(+plan: P.Plan, +s: P.Spot, +side: P.Side, asks: B.Yes(L.asks(plan, s, side))) -> B.Yes(L.joined(plan, s, side)):
  B.and_left(L.joined(plan, s, side), R.higher(plan, s, side),
    Pair.fst(B.Yes(L.uphill(plan, s, side)), Pair(B.Yes(Nat.is_eq(L.ways_up(plan, s), 1n)), B.Yes(R.low_enough(plan, s, side))),
      Pair.snd(B.Yes(P.smooth(plan, s)), Pair(B.Yes(L.uphill(plan, s, side)), Pair(B.Yes(Nat.is_eq(L.ways_up(plan, s), 1n)), B.Yes(R.low_enough(plan, s, side)))),
        R.parts(plan, s, side, asks))))

def low_end(+plan: P.Plan, +low: P.Spot, +up: P.Side, asks: Pair(B.Yes(L.asks(plan, low, up)), B.Yes(L.asks(plan, low, up)))) ->
    B.Yes(L.wanted(plan, low, up)):
  (one, other) = asks
  B.and_both(L.joined(plan, low, up), L.asks(plan, low, up) || L.asks(plan, P.next(low, up), P.opposite(up)),
    asks_joined(plan, low, up, one), B.or_left(L.asks(plan, low, up), L.asks(plan, P.next(low, up), P.opposite(up)), other))

def high_end.at(+plan: P.Plan, +low: P.Spot, +up: P.Side, joined: Pair(B.Yes(L.joined(plan, low, up)), B.Yes(L.joined(plan, low, up))),
    asks: B.Yes(L.asks(plan, low, up))) -> B.Yes(L.wanted(plan, P.next(low, up), P.opposite(up))):
  (one, other) = joined
  +n = P.next(low, up)
  B.and_both(L.joined(plan, n, P.opposite(up)), L.asks(plan, n, P.opposite(up)) || L.asks(plan, P.next(n, P.opposite(up)), P.opposite(P.opposite(up))),
    D.joined_back(plan, low, up, one),
    B.or_right(L.asks(plan, n, P.opposite(up)), L.asks(plan, P.next(n, P.opposite(up)), P.opposite(P.opposite(up))),
      %Equal.sym(P.Spot, P.next(n, P.opposite(up)), low, D.home(plan, low, up, other)) : B.Yes(L.asks(plan, _, P.opposite(P.opposite(up))))
      %Equal.sym(P.Side, P.opposite(P.opposite(up)), up, B.opposite_twice(up)) : B.Yes(L.asks(plan, low, _))
      asks))

def high_end(+plan: P.Plan, +low: P.Spot, +up: P.Side, asks: Pair(B.Yes(L.asks(plan, low, up)), B.Yes(L.asks(plan, low, up)))) ->
    B.Yes(L.wanted(plan, P.next(low, up), P.opposite(up))):
  (one, other) = asks
  high_end.at(plan, low, up, N.two(Bool, L.joined(plan, low, up), True{}, asks_joined(plan, low, up, one)), other)

def both_ends(+plan: P.Plan, +low: P.Spot, +up: P.Side, asks: Pair(Pair(B.Yes(L.asks(plan, low, up)), B.Yes(L.asks(plan, low, up))),
    Pair(B.Yes(L.asks(plan, low, up)), B.Yes(L.asks(plan, low, up))))) -> E.Fits(plan, False{}, M.Ramp{low, up}):
  (one, other) = asks
  (low_end(plan, low, up, one), high_end(plan, low, up, other))

def four(-a: Bool, -b: Bool, e: {a == b : Bool}) -> Pair(Pair({a == b : Bool}, {a == b : Bool}), Pair({a == b : Bool}, {a == b : Bool})):
  %e : Pair(Pair({a == _ : Bool}, {a == _ : Bool}), Pair({a == _ : Bool}, {a == _ : Bool}))
  (({==}, {==}), ({==}, {==}))

def all_fits(+plan: P.Plan, r: M.Ramp, in: I.In(r, all(plan))) -> E.Fits(plan, False{}, r):
  match r:
    case M.Ramp{+low, +up}:
      both_ends(plan, low, up, four(L.asks(plan, low, up), True{}, I.infer_sound(plan, I.tiles_of(plan), M.Ramp{low, up}, in)))

def all_lists.or(+plan: P.Plan, +s: P.Spot, +side: P.Side, some: Or(B.Yes(L.asks(plan, s, side)), B.Yes(L.asks(plan, P.next(s, side), P.opposite(side))))) ->
    E.OnList(s, side, all(plan)):
  match some:
    case Inl{asks}:
      Inl{I.infer_all(plan, s, side, N.two(Bool, L.asks(plan, s, side), True{}, asks))}
    case Inr{asks}:
      Inr{I.infer_all(plan, P.next(s, side), P.opposite(side), N.two(Bool, L.asks(plan, P.next(s, side), P.opposite(side)), True{}, asks))}

def all_lists(+plan: P.Plan, +s: P.Spot, +side: P.Side, yes: B.Yes(L.wanted(plan, s, side))) -> E.OnList(s, side, all(plan)):
  all_lists.or(plan, s, side, B.or_either(L.asks(plan, s, side), L.asks(plan, P.next(s, side), P.opposite(side)),
    B.and_right(L.joined(plan, s, side), L.asks(plan, s, side) || L.asks(plan, P.next(s, side), P.opposite(side)), yes)))

def all_agree(+plan: P.Plan) -> E.Agree(plan, False{}, all(plan)):
  (+r => in => all_fits(plan, r, in), +s => +side => yes => all_lists(plan, s, side, yes))

def junction(+plan: P.Plan, +s: P.Spot) -> {M.junction(all(plan), s) == L.crossed(plan, s) : Bool}:
  %E.meets_rule(plan, False{}, all(plan), s, True{}, all_agree(plan)) : {M.junction(all(plan), s) == _ && E.axis_rule(plan, False{}, s, False{}) : Bool}
  %E.meets_rule(plan, False{}, all(plan), s, False{}, all_agree(plan)) : {M.junction(all(plan), s) == M.meets(all(plan), s, True{}) && _ : Bool}
  {==}

# ---------------- Without the junctions ----------------

# A junction at either end of this ramp.
def bad(+xs: List<&2, M.Ramp>, r: M.Ramp) -> Bool:
  M.Ramp{+low, +up} = r
  M.junction(xs, low) || M.junction(xs, P.next(low, up))

def kept_sound.later(-q: M.Ramp, -rest: List<&2, M.Ramp>, -xs: List<&2, M.Ramp>, -r: M.Ramp, found: Pair(I.In(r, rest), {bad(xs, r) == False{} : Bool})) ->
    Pair(I.In(r, q <> rest), {bad(xs, r) == False{} : Bool}):
  (in, no) = found
  (Inr{in}, no)

def kept_sound.on(+low: P.Spot, +up: P.Side, -rest: List<&2, M.Ramp>, +kept: List<&2, M.Ramp>, +xs: List<&2, M.Ramp>, +r: M.Ramp, b: Bool,
    e: {bad(xs, M.Ramp{low, up}) == b : Bool}, in: I.In(r, Bool.pick(List<&2, M.Ramp>, b, kept, M.Ramp{low, up} <> kept)),
    later: I.In(r, kept) -> Pair(I.In(r, rest), B.No(bad(xs, r)))) -> Pair(I.In(r, M.Ramp{low, up} <> rest), B.No(bad(xs, r))):
  match b:
    case True{}:
      kept_sound.later(M.Ramp{low, up}, rest, xs, r, later(in))
    case False{}:
      match in:
        case Inl{same}:
          %same : Pair(I.In(_, M.Ramp{low, up} <> rest), B.No(bad(xs, _)))
          (Inl{{==}}, e)
        case Inr{more}:
          kept_sound.later(M.Ramp{low, up}, rest, xs, r, later(more))

def kept_sound(+xs: List<&2, M.Ramp>, rs: List<&2, M.Ramp>, +r: M.Ramp, in: I.In(r, M.remove_junctions(xs, rs))) -> Pair(I.In(r, rs), B.No(bad(xs, r))):
  match rs:
    case Nil{}:
      Empty.absurd(Pair(I.In(r, Nil{}), B.No(bad(xs, r))), in)
    case Con{M.Ramp{+low, +up}, +rest}:
      kept_sound.on(low, up, rest, M.remove_junctions(xs, rest), xs, r, bad(xs, M.Ramp{low, up}), {==}, in, kept_sound(xs, rest, r))

def kept_here(-kept: List<&2, M.Ramp>, -r: M.Ramp, -b: Bool, no: B.No(b)) -> I.In(r, Bool.pick(List<&2, M.Ramp>, b, kept, r <> kept)):
  %Equal.sym(Bool, b, False{}, no) : I.In(r, Bool.pick(List<&2, M.Ramp>, _, kept, r <> kept))
  Inl{{==}}

def kept_more(-kept: List<&2, M.Ramp>, -q: M.Ramp, -r: M.Ramp, b: Bool, in: I.In(r, kept)) -> I.In(r, Bool.pick(List<&2, M.Ramp>, b, kept, q <> kept)):
  match b:
    case True{}:
      in
    case False{}:
      Inr{in}

def kept_complete.here(+xs: List<&2, M.Ramp>, +kept: List<&2, M.Ramp>, +low: P.Spot, +up: P.Side, +r: M.Ramp, same: {M.Ramp{low, up} == r : M.Ramp}, ok: B.No(bad(xs, r))) ->
    I.In(r, Bool.pick(List<&2, M.Ramp>, bad(xs, M.Ramp{low, up}), kept, M.Ramp{low, up} <> kept)):
  %Equal.sym(M.Ramp, M.Ramp{low, up}, r, same) : I.In(r, Bool.pick(List<&2, M.Ramp>, bad(xs, _), kept, _ <> kept))
  kept_here(kept, r, bad(xs, r), ok)

def kept_complete(+xs: List<&2, M.Ramp>, rs: List<&2, M.Ramp>, +r: M.Ramp, in: I.In(r, rs), ok: B.No(bad(xs, r))) -> I.In(r, M.remove_junctions(xs, rs)):
  match rs:
    case Nil{}:
      Empty.absurd(I.In(r, Nil{}), in)
    case Con{M.Ramp{+low, +up}, +rest}:
      match in:
        case Inl{same}:
          kept_complete.here(xs, M.remove_junctions(xs, rest), low, up, r, same, ok)
        case Inr{more}:
          kept_more(M.remove_junctions(xs, rest), M.Ramp{low, up}, r, bad(xs, M.Ramp{low, up}), kept_complete(xs, rest, r, more, ok))

def ramps_is(plan: P.Plan) -> {M.ramps(plan) == M.remove_junctions(all(plan), all(plan)) : List<&2, M.Ramp>}:
  match plan:
    case P.Plan{_, _, _, _}:
      {==}

# No junction at either end is the rule that no crossing is at either end.
def bad_rule(+plan: P.Plan, +low: P.Spot, +up: P.Side) ->
    {bad(all(plan), M.Ramp{low, up}) == L.crossed(plan, low) || L.crossed(plan, P.next(low, up)) : Bool}:
  %junction(plan, low) : {bad(all(plan), M.Ramp{low, up}) == _ || L.crossed(plan, P.next(low, up)) : Bool}
  %junction(plan, P.next(low, up)) : {bad(all(plan), M.Ramp{low, up}) == M.junction(all(plan), low) || _ : Bool}
  {==}

def neither(a: Bool, -b: Bool, no: B.No(a || b)) -> Pair(B.No(a), B.No(b)):
  match a:
    case True{}:
      Empty.absurd(Pair(B.No(True{}), B.No(b)), O.false_not_true(Equal.sym(Bool, True{}, False{}, no)))
    case False{}:
      ({==}, no)

def neither_both(-a: Bool, -b: Bool, no: Pair(B.No(a), B.No(b))) -> B.No(a || b):
  (one, other) = no
  %Equal.sym(Bool, a, False{}, one) : B.No(_ || b)
  other

def ramp_from(+plan: P.Plan, +s: P.Spot, +side: P.Side, wanted: B.Yes(L.wanted(plan, s, side)), here: B.No(L.crossed(plan, s)),
    there: B.No(L.crossed(plan, P.next(s, side)))) -> B.Yes(L.ramp(plan, s, side)):
  B.and_both(L.wanted(plan, s, side) && Bool.not(L.crossed(plan, s)), Bool.not(L.crossed(plan, P.next(s, side))),
    B.and_both(L.wanted(plan, s, side), Bool.not(L.crossed(plan, s)), wanted, B.no_yes(L.crossed(plan, s), here)),
    B.no_yes(L.crossed(plan, P.next(s, side)), there))

def TwoNo(-plan: P.Plan, -low: P.Spot, -up: P.Side) -> Type:
  Pair(B.No(L.crossed(plan, low)), B.No(L.crossed(plan, P.next(low, up))))

def two_no.on(-a: Bool, -b: Bool, one: B.No(a), other: B.No(b)) -> Pair(Pair(B.No(a), B.No(b)), Pair(B.No(a), B.No(b))):
  %Equal.sym(Bool, a, False{}, one) : Pair(Pair(B.No(_), B.No(b)), Pair(B.No(_), B.No(b)))
  %Equal.sym(Bool, b, False{}, other) : Pair(Pair(B.No(False{}), B.No(_)), Pair(B.No(False{}), B.No(_)))
  (({==}, {==}), ({==}, {==}))

def two_no(-plan: P.Plan, -low: P.Spot, -up: P.Side, no: TwoNo(plan, low, up)) -> Pair(TwoNo(plan, low, up), TwoNo(plan, low, up)):
  (one, other) = no
  two_no.on(L.crossed(plan, low), L.crossed(plan, P.next(low, up)), one, other)

def kept_fits.at(+plan: P.Plan, +low: P.Spot, +up: P.Side, fits: E.Fits(plan, False{}, M.Ramp{low, up}),
    no: Pair(TwoNo(plan, low, up), TwoNo(plan, low, up)), home: H.Home(low, up)) -> E.Fits(plan, True{}, M.Ramp{low, up}):
  (one, other) = fits
  ((here, there), (here2, there2)) = no
  (ramp_from(plan, low, up, one, here, there),
    ramp_from(plan, P.next(low, up), P.opposite(up), other, there2,
      %Equal.sym(P.Spot, P.next(P.next(low, up), P.opposite(up)), low, home) : B.No(L.crossed(plan, _))
        here2))

def kept_fits.asks(+plan: P.Plan, +low: P.Spot, +up: P.Side, asks: Pair(B.Yes(L.asks(plan, low, up)), B.Yes(L.asks(plan, low, up))),
    no: B.No(bad(all(plan), M.Ramp{low, up}))) -> E.Fits(plan, True{}, M.Ramp{low, up}):
  (one, other) = asks
  kept_fits.at(plan, low, up, both_ends(plan, low, up, four(L.asks(plan, low, up), True{}, one)),
    two_no(plan, low, up, neither(L.crossed(plan, low), L.crossed(plan, P.next(low, up)),
      %bad_rule(plan, low, up) : B.No(_)
        no)),
    D.home(plan, low, up, asks_joined(plan, low, up, other)))

def kept_fits.on(+plan: P.Plan, +low: P.Spot, +up: P.Side, found: Pair(I.In(M.Ramp{low, up}, all(plan)), B.No(bad(all(plan), M.Ramp{low, up})))) ->
    E.Fits(plan, True{}, M.Ramp{low, up}):
  (in, no) = found
  kept_fits.asks(plan, low, up, N.two(Bool, L.asks(plan, low, up), True{}, I.infer_sound(plan, I.tiles_of(plan), M.Ramp{low, up}, in)), no)

def kept_fits(+plan: P.Plan, r: M.Ramp, in: I.In(r, M.ramps(plan))) -> E.Fits(plan, True{}, r):
  match r:
    case M.Ramp{+low, +up}:
      kept_fits.on(plan, low, up, kept_sound(all(plan), all(plan), M.Ramp{low, up},
        %ramps_is(plan) : I.In(M.Ramp{low, up}, _)
          in))

def kept_in(+plan: P.Plan, +low: P.Spot, +up: P.Side, in: I.In(M.Ramp{low, up}, all(plan)), no: TwoNo(plan, low, up)) ->
    I.In(M.Ramp{low, up}, M.ramps(plan)):
  %Equal.sym(List<&2, M.Ramp>, M.ramps(plan), M.remove_junctions(all(plan), all(plan)), ramps_is(plan)) : I.In(M.Ramp{low, up}, _)
  kept_complete(all(plan), all(plan), M.Ramp{low, up}, in,
    %Equal.sym(Bool, bad(all(plan), M.Ramp{low, up}), L.crossed(plan, low) || L.crossed(plan, P.next(low, up)), bad_rule(plan, low, up)) : B.No(_)
      neither_both(L.crossed(plan, low), L.crossed(plan, P.next(low, up)), no))

def kept_lists.on(+plan: P.Plan, +s: P.Spot, +side: P.Side, on: E.OnList(s, side, all(plan)), no: TwoNo(plan, s, side), home: H.Home(s, side)) ->
    E.OnList(s, side, M.ramps(plan)):
  match on:
    case Inl{in}:
      Inl{kept_in(plan, s, side, in, no)}
    case Inr{in}:
      match no:
        case (here, there):
          Inr{kept_in(plan, P.next(s, side), P.opposite(side), in, (there,
            %Equal.sym(P.Spot, P.next(P.next(s, side), P.opposite(side)), s, home) : B.No(L.crossed(plan, _))
              here))}

def kept_lists.at(+plan: P.Plan, +s: P.Spot, +side: P.Side, parts: Pair(Pair(B.Yes(L.wanted(plan, s, side)), B.Yes(L.wanted(plan, s, side))), TwoNo(plan, s, side))) ->
    E.OnList(s, side, M.ramps(plan)):
  ((one, other), no) = parts
  kept_lists.on(plan, s, side, all_lists(plan, s, side, one), no, D.home(plan, s, side, E.rule_joined(plan, False{}, s, side, other)))

def three_of(a: Bool, b: Bool, c: Bool, yes: B.Yes(a && Bool.not(b) && Bool.not(c))) -> Pair(Pair(B.Yes(a), B.Yes(a)), Pair(B.No(b), B.No(c))):
  match a b c:
    case True{} False{} False{}:
      (({==}, {==}), ({==}, {==}))
    case True{} False{} True{}:
      Empty.absurd(Pair(Pair(B.Yes(True{}), B.Yes(True{})), Pair(B.No(False{}), B.No(True{}))), O.false_not_true(yes))
    case True{} True{} c:
      Empty.absurd(Pair(Pair(B.Yes(True{}), B.Yes(True{})), Pair(B.No(True{}), B.No(c))), O.false_not_true(yes))
    case False{} b c:
      Empty.absurd(Pair(Pair(B.Yes(False{}), B.Yes(False{})), Pair(B.No(b), B.No(c))), O.false_not_true(yes))

def kept_lists(+plan: P.Plan, +s: P.Spot, +side: P.Side, yes: B.Yes(L.ramp(plan, s, side))) -> E.OnList(s, side, M.ramps(plan)):
  kept_lists.at(plan, s, side, three_of(L.wanted(plan, s, side), L.crossed(plan, s), L.crossed(plan, P.next(s, side)), yes))

def kept_agree(+plan: P.Plan) -> E.Agree(plan, True{}, M.ramps(plan)):
  (+r => in => kept_fits(plan, r, in), +s => +side => yes => kept_lists(plan, s, side, yes))

# ---------------- What the rest of the proof uses ----------------

def meets_x(+plan: P.Plan, +s: P.Spot) -> {M.meets(M.ramps(plan), s, True{}) == L.ramp(plan, s, P.East{}) || L.ramp(plan, s, P.West{}) : Bool}:
  E.meets_rule(plan, True{}, M.ramps(plan), s, True{}, kept_agree(plan))

def meets_z(+plan: P.Plan, +s: P.Spot) -> {M.meets(M.ramps(plan), s, False{}) == L.ramp(plan, s, P.South{}) || L.ramp(plan, s, P.North{}) : Bool}:
  E.meets_rule(plan, True{}, M.ramps(plan), s, False{}, kept_agree(plan))

def heads(+plan: P.Plan, +s: P.Spot, +side: P.Side) -> {M.heads(plan, M.ramps(plan), s, side) == L.toward(plan, s, side) : Nat}:
  H.heads_rule(plan, True{}, M.ramps(plan), s, side, kept_agree(plan))
