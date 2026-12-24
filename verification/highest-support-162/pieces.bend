import Base
import ./subject.bend as S
import ./statements.bend as L
import ./order.bend as O

# The answer for one piece, in the words of the statement.
def Fits(-patch: S.Patch, -back: Nat, -width: Nat, m: Maybe<&2, Nat>) -> Type:
  match m:
    case None{}:
      @q: Nat -> L.UnderBody(patch, back, width, q) -> Empty
    case Some{y}:
      Pair(
        Exists(Nat, q => Pair(L.UnderBody(patch, back, width, q), {L.surface(patch, q) == y : Nat})),
        @q: Nat -> L.UnderBody(patch, back, width, q) -> L.AtMost(L.surface(patch, q), y))

def same_height(-patch: S.Patch, -back: Nat, -width: Nat, -y: Nat, -z: Nat,
    e: {z == y : Nat}, fit: Fits(patch, back, width, Some{y})) -> Fits(patch, back, width, Some{z}):
  %Equal.sym(Nat, z, y, e) : Fits(patch, back, width, Some{_})
  fit

def choose(-patch: S.Patch, -back: Nat, -width: Nat, -m: Nat, -y: Nat, -z: Nat,
    pick: Or({m == y : Nat}, {m == z : Nat}),
    left: Fits(patch, back, width, Some{y}), right: Fits(patch, back, width, Some{z})) ->
    Fits(patch, back, width, Some{m}):
  match pick:
    case Inl{e}:
      same_height(patch, back, width, y, m, e, left)
    case Inr{e}:
      same_height(patch, back, width, z, m, e, right)

# Two fitting candidates for the same piece still fit after taking the higher one.
def both(-patch: S.Patch, -back: Nat, -width: Nat, +y: Nat, +z: Nat,
    left: Fits(patch, back, width, Some{y}), right: Fits(patch, back, width, Some{z})) ->
    Fits(patch, back, width, Some{Nat.max(y, z)}):
  choose(patch, back, width, Nat.max(y, z), y, z, O.max_pick(y, z), left, right)

# Heights on one piece follow the distance from its lower end.
def height_mono(+foot: Nat, +slope: Nat, +d: Nat, +e: Nat, de: L.AtMost(d, e)) ->
    L.AtMost(Nat.add(foot, Nat.mul(d, slope)), Nat.add(foot, Nat.mul(e, slope))):
  O.add_left(foot, Nat.mul(d, slope), Nat.mul(e, slope), O.mul_left(d, e, slope, de))

def span_bound(+low: Nat, +length: Nat, +d: Nat,
    de: L.AtMost(d, Nat.sub(Nat.add(low, length), low))) -> L.AtMost(d, length):
  %O.add_sub(low, length) : L.AtMost(d, _)
  de

def rising_front_bound(+low: Nat, +length: Nat, +foot: Nat, +slope: Nat, +back: Nat, +width: Nat,
    +q: Nat, under: L.UnderBody(S.Rising{low, length, foot, slope}, back, width, q)) ->
    L.AtMost(L.surface(S.Rising{low, length, foot, slope}, q),
      Nat.add(foot, Nat.mul(Nat.sub(Nat.add(back, width), low), slope))):
  (_, (_, before)) = under
  +front = Nat.add(back, width)
  height_mono(foot, slope, Nat.sub(q, low), Nat.sub(front, low), O.sub_left(q, front, low, before))

def rising_end_bound(+low: Nat, +length: Nat, +foot: Nat, +slope: Nat, +back: Nat, +width: Nat,
    +q: Nat, under: L.UnderBody(S.Rising{low, length, foot, slope}, back, width, q)) ->
    L.AtMost(L.surface(S.Rising{low, length, foot, slope}, q), Nat.add(foot, Nat.mul(length, slope))):
  ((_, before), _) = under
  +end = Nat.add(low, length)
  height_mono(foot, slope, Nat.sub(q, low), length,
    span_bound(low, length, Nat.sub(q, low), O.sub_left(q, end, low, before)))

def falling_low_bound(+low: Nat, +length: Nat, +foot: Nat, +slope: Nat, +back: Nat, +width: Nat,
    +q: Nat, under: L.UnderBody(S.Falling{low, length, foot, slope}, back, width, q)) ->
    L.AtMost(L.surface(S.Falling{low, length, foot, slope}, q), Nat.add(foot, Nat.mul(length, slope))):
  ((after, _), _) = under
  +end = Nat.add(low, length)
  height_mono(foot, slope, Nat.sub(end, q), length,
    span_bound(low, length, Nat.sub(end, q), O.sub_right(end, low, q, after)))

def falling_back_bound(+low: Nat, +length: Nat, +foot: Nat, +slope: Nat, +back: Nat, +width: Nat,
    +q: Nat, under: L.UnderBody(S.Falling{low, length, foot, slope}, back, width, q)) ->
    L.AtMost(L.surface(S.Falling{low, length, foot, slope}, q),
      Nat.add(foot, Nat.mul(Nat.sub(Nat.add(low, length), back), slope))):
  (_, (after, _)) = under
  +end = Nat.add(low, length)
  height_mono(foot, slope, Nat.sub(end, q), Nat.sub(end, back), O.sub_right(end, back, q, after))

# Rising piece, front edge on it.
def rising_front(+low: Nat, +length: Nat, +foot: Nat, +slope: Nat, +back: Nat, +width: Nat,
    reach: L.AtMost(low, Nat.add(back, width)),
    inside: L.AtMost(Nat.add(back, width), Nat.add(low, length))) ->
    Fits(S.Rising{low, length, foot, slope}, back, width,
      Some{Nat.add(foot, Nat.mul(Nat.sub(Nat.add(back, width), low), slope))}):
  +front = Nat.add(back, width)
  ((front, (((reach, inside), (O.le_add(back, width), O.refl(front))), {==})),
    +q => under => rising_front_bound(low, length, foot, slope, back, width, q, under))

# Rising piece, front edge past its far end.
def rising_end(+low: Nat, +length: Nat, +foot: Nat, +slope: Nat, +back: Nat, +width: Nat,
    past: L.AtMost(Nat.add(low, length), Nat.add(back, width)),
    still: L.AtMost(back, Nat.add(low, length))) ->
    Fits(S.Rising{low, length, foot, slope}, back, width,
      Some{Nat.add(foot, Nat.mul(length, slope))}):
  +end = Nat.add(low, length)
  ((end, (((O.le_add(low, length), O.refl(end)), (still, past)),
      Equal.cong(Nat, Nat, x => Nat.add(foot, Nat.mul(x, slope)), Nat.sub(end, low), length,
        O.add_sub(low, length)))),
    +q => under => rising_end_bound(low, length, foot, slope, back, width, q, under))

# Falling piece, body across its low end.
def falling_low(+low: Nat, +length: Nat, +foot: Nat, +slope: Nat, +back: Nat, +width: Nat,
    before: L.AtMost(back, low),
    reach: L.AtMost(low, Nat.add(back, width))) ->
    Fits(S.Falling{low, length, foot, slope}, back, width,
      Some{Nat.add(foot, Nat.mul(length, slope))}):
  +end = Nat.add(low, length)
  ((low, (((O.refl(low), O.le_add(low, length)), (before, reach)),
      Equal.cong(Nat, Nat, x => Nat.add(foot, Nat.mul(x, slope)), Nat.sub(end, low), length,
        O.add_sub(low, length)))),
    +q => under => falling_low_bound(low, length, foot, slope, back, width, q, under))

# Falling piece, back edge on it.
def falling_back(+low: Nat, +length: Nat, +foot: Nat, +slope: Nat, +back: Nat, +width: Nat,
    after: L.AtMost(low, back),
    inside: L.AtMost(back, Nat.add(low, length))) ->
    Fits(S.Falling{low, length, foot, slope}, back, width,
      Some{Nat.add(foot, Nat.mul(Nat.sub(Nat.add(low, length), back), slope))}):
  ((back, (((after, inside), (O.refl(back), O.le_add(back, width))), {==})),
    +q => under => falling_back_bound(low, length, foot, slope, back, width, q, under))
