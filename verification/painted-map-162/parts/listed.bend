import Base
import ../../highest-support-162/order.bend as O
import ../map.bend as P
import ../subject.bend as M
import ../statements.bend as L
import ./logic.bend as B
import ./ramps.bend as R

# ---------------- The whole list of ramps ----------------

# This ramp is on the list.
def In(-r: M.Ramp, rs: List<&2, M.Ramp>) -> Type:
  match rs:
    case Nil{}:
      Empty
    case Con{q, rest}:
      Or({q == r : M.Ramp}, In(r, rest))

def in_append.later(-r: M.Ramp, -q: M.Ramp, -xs: List<&2, M.Ramp>, -ys: List<&2, M.Ramp>, in: Or(In(r, xs), In(r, ys))) ->
    Or(In(r, q <> xs), In(r, ys)):
  match in:
    case Inl{i}:
      Inl{Inr{i}}
    case Inr{i}:
      Inr{i}

def in_append(-r: M.Ramp, xs: List<&2, M.Ramp>, -ys: List<&2, M.Ramp>, in: In(r, List.append(&2, M.Ramp, xs, ys))) ->
    Or(In(r, xs), In(r, ys)):
  match xs:
    case Nil{}:
      Inr{in}
    case Con{q, rest}:
      match in:
        case Inl{e}:
          Inl{Inl{e}}
        case Inr{later}:
          in_append.later(r, q, rest, ys, in_append(r, rest, ys, later))

def in_left(-r: M.Ramp, xs: List<&2, M.Ramp>, -ys: List<&2, M.Ramp>, in: In(r, xs)) -> In(r, List.append(&2, M.Ramp, xs, ys)):
  match xs:
    case Nil{}:
      Empty.absurd(In(r, ys), in)
    case Con{q, rest}:
      match in:
        case Inl{e}:
          Inl{e}
        case Inr{later}:
          Inr{in_left(r, rest, ys, later)}

def in_right(-r: M.Ramp, xs: List<&2, M.Ramp>, -ys: List<&2, M.Ramp>, in: In(r, ys)) -> In(r, List.append(&2, M.Ramp, xs, ys)):
  match xs:
    case Nil{}:
      in
    case Con{q, rest}:
      Inr{in_right(r, rest, ys, in)}

def asks_of(+plan: P.Plan, r: M.Ramp) -> Bool:
  M.Ramp{+low, +up} = r
  L.asks(plan, low, up)

def asked_sound.one(+plan: P.Plan, +s: P.Spot, +side: P.Side, +r: M.Ramp, asks: B.Yes(L.asks(plan, s, side)), in: In(r, [M.Ramp{s, side}])) ->
    B.Yes(asks_of(plan, r)):
  match in:
    case Inl{e}:
      %e : B.Yes(asks_of(plan, _))
      asks
    case Inr{no}:
      Empty.absurd(B.Yes(asks_of(plan, r)), no)

def asked_sound(+plan: P.Plan, +s: P.Spot, +r: M.Ramp, view: R.Asked(plan, s), in: In(r, R.asked(plan, s))) -> B.Yes(asks_of(plan, r)):
  match view:
    case Inl{(none, _)}:
      Empty.absurd(B.Yes(asks_of(plan, r)), %none : In(r, _)
        in)
    case Inr{(side, (one, (asks, _)))}:
      asked_sound.one(plan, s, side, r, asks, %one : In(r, _)
        in)

def infer_sound.either(+plan: P.Plan, +s: P.Spot, -rest: List<&2, P.Tile>, +r: M.Ramp, in: Or(In(r, R.asked(plan, s)), In(r, M.infer(plan, rest))),
    later: In(r, M.infer(plan, rest)) -> B.Yes(asks_of(plan, r))) -> B.Yes(asks_of(plan, r)):
  match in:
    case Inl{i}:
      asked_sound(plan, s, r, R.asked_view(plan, s), i)
    case Inr{i}:
      later(i)

def infer_sound(+plan: P.Plan, tiles: List<&2, P.Tile>, +r: M.Ramp, in: In(r, M.infer(plan, tiles))) -> B.Yes(asks_of(plan, r)):
  match tiles:
    case Nil{}:
      Empty.absurd(B.Yes(asks_of(plan, r)), in)
    case Con{P.Tile{+s, _, _}, +rest}:
      infer_sound.either(plan, s, rest, r, in_append(r, R.asked(plan, s), M.infer(plan, rest), in), infer_sound(plan, rest, r))

def asked_complete.one(-s: P.Spot, -side: P.Side, -up: P.Side, e: {side == up : P.Side}) -> In(M.Ramp{s, up}, [M.Ramp{s, side}]):
  %e : In(M.Ramp{s, _}, [M.Ramp{s, side}])
  Inl{{==}}

def asked_complete(+plan: P.Plan, +s: P.Spot, +up: P.Side, view: R.Asked(plan, s), asks: B.Yes(L.asks(plan, s, up))) ->
    In(M.Ramp{s, up}, R.asked(plan, s)):
  match view:
    case Inl{(_, none)}:
      Empty.absurd(In(M.Ramp{s, up}, R.asked(plan, s)), none(up, asks))
    case Inr{(side, (one, (_, only)))}:
      %Equal.sym(List<&2, M.Ramp>, R.asked(plan, s), [M.Ramp{s, side}], one) : In(M.Ramp{s, up}, _)
      asked_complete.one(s, side, up, only(up, asks))

def infer_complete.at(+plan: P.Plan, +at: P.Spot, +h: Nat, +on: Bool, +rest: List<&2, P.Tile>, +s: P.Spot, +up: P.Side,
    same: Or(B.Yes(P.same_spot(at, s)), B.No(P.same_spot(at, s))), asks: B.Yes(L.asks(plan, s, up)),
    smooth: B.Yes(P.smooth.of(Bool.pick(Maybe<&2, P.Tile>, P.same_spot(at, s), Some{P.Tile{at, h, on}}, P.find(rest, s)))),
    later: B.Yes(L.asks(plan, s, up)) -> B.Yes(P.smooth.of(P.find(rest, s))) -> In(M.Ramp{s, up}, M.infer(plan, rest))) ->
    In(M.Ramp{s, up}, List.append(&2, M.Ramp, R.asked(plan, at), M.infer(plan, rest))):
  match same:
    case Inl{yes}:
      in_left(M.Ramp{s, up}, R.asked(plan, at), M.infer(plan, rest),
        %Equal.sym(P.Spot, at, s, B.same_spot(at, s, yes)) : In(M.Ramp{s, up}, R.asked(plan, _))
          asked_complete(plan, s, up, R.asked_view(plan, s), asks))
    case Inr{no}:
      in_right(M.Ramp{s, up}, R.asked(plan, at), M.infer(plan, rest),
        later(asks, %no : B.Yes(P.smooth.of(Bool.pick(Maybe<&2, P.Tile>, _, Some{P.Tile{at, h, on}}, P.find(rest, s))))
          smooth))

def tiles_of(plan: P.Plan) -> List<&2, P.Tile>:
  P.Plan{tiles, _, _, _, _} = plan
  tiles

# This tile is somewhere on the list, or it has no Smooth uphill.
def infer_complete(+plan: P.Plan, tiles: List<&2, P.Tile>, +s: P.Spot, +up: P.Side, asks: B.Yes(L.asks(plan, s, up)),
    smooth: B.Yes(P.smooth.of(P.find(tiles, s)))) -> In(M.Ramp{s, up}, M.infer(plan, tiles)):
  match tiles:
    case Nil{}:
      Empty.absurd(In(M.Ramp{s, up}, Nil{}), O.false_not_true(smooth))
    case Con{P.Tile{+at, +h, +on}, +rest}:
      infer_complete.at(plan, at, h, on, rest, s, up, B.either(P.same_spot(at, s)), asks, smooth, infer_complete(plan, rest, s, up))

def infer_all(+plan: P.Plan, +s: P.Spot, +up: P.Side, asks: Pair(B.Yes(L.asks(plan, s, up)), B.Yes(L.asks(plan, s, up)))) ->
    In(M.Ramp{s, up}, M.infer(plan, tiles_of(plan))):
  match plan:
    case P.Plan{+tiles, +walls, +finishes, +reach, +steep}:
      match asks:
        case (one, other):
          +plan = {P.Plan{tiles, walls, finishes, reach, steep} : P.Plan}
          infer_complete(plan, tiles, s, up, one, Pair.fst(B.Yes(P.smooth(plan, s)),
            Pair(B.Yes(L.uphill(plan, s, up)), Pair(B.Yes(Nat.is_eq(L.ways_up(plan, s), 1n)), B.Yes(R.low_enough(plan, s, up)))),
            R.parts(plan, s, up, other)))
