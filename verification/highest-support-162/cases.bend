import Base
import ./subject.bend as S
import ./statements.bend as L
import ./order.bend as O
import ./pieces.bend as P

# The front edge is short of the piece, so nothing is under the body.
def short_of(+low: Nat, +end: Nat, +back: Nat, +front: Nat, +q: Nat,
    no: {Nat.is_le(low, front) == False{} : Bool},
    under: Pair(Pair(L.AtMost(low, q), L.AtMost(q, end)), Pair(L.AtMost(back, q), L.AtMost(q, front)))) ->
    Empty:
  ((after, _), (_, before)) = under
  O.clash(Nat.is_le(low, front), no, O.trans(low, q, front, after, before))

# The back edge is past the piece, so nothing is under the body.
def past_end(+low: Nat, +end: Nat, +back: Nat, +front: Nat, +q: Nat,
    no: {Nat.is_le(back, end) == False{} : Bool},
    under: Pair(Pair(L.AtMost(low, q), L.AtMost(q, end)), Pair(L.AtMost(back, q), L.AtMost(q, front)))) ->
    Empty:
  ((_, before), (after, _)) = under
  O.clash(Nat.is_le(back, end), no, O.trans(back, q, end, after, before))

# The four comparisons decide which candidates count. Every combination either
# fits, has no floor under the body, or cannot happen.
def rising_cases(+low: Nat, +length: Nat, +foot: Nat, +slope: Nat, +back: Nat, +width: Nat,
    c1: Bool, c2: Bool, c3: Bool, c4: Bool,
    e1: {Nat.is_le(low, Nat.add(back, width)) == c1 : Bool},
    e2: {Nat.is_le(Nat.add(back, width), Nat.add(low, length)) == c2 : Bool},
    e3: {Nat.is_le(Nat.add(low, length), Nat.add(back, width)) == c3 : Bool},
    e4: {Nat.is_le(back, Nat.add(low, length)) == c4 : Bool}) ->
    P.Fits(S.Rising{low, length, foot, slope}, back, width,
      S.higher(S.when(Bool.and(c1, c2), Nat.add(foot, Nat.mul(Nat.sub(Nat.add(back, width), low), slope))),
        S.when(Bool.and(c3, c4), Nat.add(foot, Nat.mul(length, slope))))):
  match c1 c2 c3 c4:
    case True{} True{} True{} True{}:
      P.both(S.Rising{low, length, foot, slope}, back, width, Nat.add(foot, Nat.mul(Nat.sub(Nat.add(back, width), low), slope)), Nat.add(foot, Nat.mul(length, slope)),
        P.rising_front(low, length, foot, slope, back, width, e1, e2), P.rising_end(low, length, foot, slope, back, width, e3, e4))
    case True{} True{} True{} False{}:
      P.rising_front(low, length, foot, slope, back, width, e1, e2)
    case True{} True{} False{} _:
      P.rising_front(low, length, foot, slope, back, width, e1, e2)
    case True{} False{} True{} True{}:
      P.rising_end(low, length, foot, slope, back, width, e3, e4)
    case True{} False{} True{} False{}:
      +q => under => past_end(low, Nat.add(low, length), back, Nat.add(back, width), q, e4, under)
    case True{} False{} False{} _:
      Empty.absurd(P.Fits(S.Rising{low, length, foot, slope}, back, width, None{}),
        O.clash(Nat.is_le(Nat.add(low, length), Nat.add(back, width)), e3, O.total(Nat.add(back, width), Nat.add(low, length), e2)))
    case False{} _ True{} True{}:
      Empty.absurd(P.Fits(S.Rising{low, length, foot, slope}, back, width, Some{Nat.add(foot, Nat.mul(length, slope))}),
        O.clash(Nat.is_le(low, Nat.add(back, width)), e1,
          O.trans(low, Nat.add(low, length), Nat.add(back, width), O.le_add(low, length), e3)))
    case False{} _ True{} False{}:
      +q => under => short_of(low, Nat.add(low, length), back, Nat.add(back, width), q, e1, under)
    case False{} _ False{} _:
      +q => under => short_of(low, Nat.add(low, length), back, Nat.add(back, width), q, e1, under)

# The four comparisons decide which candidates count. Every combination either
# fits, has no floor under the body, or cannot happen.
def falling_cases(+low: Nat, +length: Nat, +foot: Nat, +slope: Nat, +back: Nat, +width: Nat,
    c1: Bool, c2: Bool, c3: Bool, c4: Bool,
    e1: {Nat.is_le(back, low) == c1 : Bool},
    e2: {Nat.is_le(low, Nat.add(back, width)) == c2 : Bool},
    e3: {Nat.is_le(low, back) == c3 : Bool},
    e4: {Nat.is_le(back, Nat.add(low, length)) == c4 : Bool}) ->
    P.Fits(S.Falling{low, length, foot, slope}, back, width,
      S.higher(S.when(Bool.and(c1, c2), Nat.add(foot, Nat.mul(length, slope))),
        S.when(Bool.and(c3, c4), Nat.add(foot, Nat.mul(Nat.sub(Nat.add(low, length), back), slope))))):
  match c1 c2 c3 c4:
    case True{} True{} True{} True{}:
      P.both(S.Falling{low, length, foot, slope}, back, width, Nat.add(foot, Nat.mul(length, slope)), Nat.add(foot, Nat.mul(Nat.sub(Nat.add(low, length), back), slope)),
        P.falling_low(low, length, foot, slope, back, width, e1, e2), P.falling_back(low, length, foot, slope, back, width, e3, e4))
    case True{} True{} True{} False{}:
      P.falling_low(low, length, foot, slope, back, width, e1, e2)
    case True{} True{} False{} _:
      P.falling_low(low, length, foot, slope, back, width, e1, e2)
    case True{} False{} True{} True{}:
      Empty.absurd(P.Fits(S.Falling{low, length, foot, slope}, back, width, Some{Nat.add(foot, Nat.mul(Nat.sub(Nat.add(low, length), back), slope))}),
        O.clash(Nat.is_le(low, Nat.add(back, width)), e2,
          O.trans(low, back, Nat.add(back, width), e3, O.le_add(back, width))))
    case True{} False{} True{} False{}:
      +q => under => short_of(low, Nat.add(low, length), back, Nat.add(back, width), q, e2, under)
    case True{} False{} False{} _:
      +q => under => short_of(low, Nat.add(low, length), back, Nat.add(back, width), q, e2, under)
    case False{} _ True{} True{}:
      P.falling_back(low, length, foot, slope, back, width, e3, e4)
    case False{} _ True{} False{}:
      +q => under => past_end(low, Nat.add(low, length), back, Nat.add(back, width), q, e4, under)
    case False{} _ False{} _:
      Empty.absurd(P.Fits(S.Falling{low, length, foot, slope}, back, width, None{}),
        O.clash(Nat.is_le(low, back), e3, O.total(back, low, e1)))

def one_fits(patch: S.Patch, +back: Nat, +width: Nat) ->
    P.Fits(patch, back, width, S.one(patch, back, Nat.add(back, width))):
  match patch:
    case S.Rising{+low, +length, +foot, +slope}:
      +front = Nat.add(back, width)
      +end = Nat.add(low, length)
      rising_cases(low, length, foot, slope, back, width,
        Nat.is_le(low, front), Nat.is_le(front, end), Nat.is_le(end, front), Nat.is_le(back, end),
        {==}, {==}, {==}, {==})
    case S.Falling{+low, +length, +foot, +slope}:
      +front = Nat.add(back, width)
      +end = Nat.add(low, length)
      falling_cases(low, length, foot, slope, back, width,
        Nat.is_le(back, low), Nat.is_le(low, front), Nat.is_le(low, back), Nat.is_le(back, end),
        {==}, {==}, {==}, {==})
