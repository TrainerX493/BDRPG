import Base
import ../../painted-map-162/map.bend as P
import ../../painted-map-162/subject.bend as M
import ../../painted-map-162/statements.bend as L
import ../../painted-map-162/parts/facts.bend as F
import ../../painted-map-162/parts/linear.bend as A
import ../../painted-map-162/parts/algebra.bend as G
import ../../painted-map-162/parts/walk.bend as K
import ../../painted-map-162/parts/cap.bend as H
import ../../painted-map-162/parts/low.bend as N
import ../map.bend as W
import ../statements.bend as Z
import ./bits.bend as B
import ./climb.bend as C
import ./onway.bend as Y
import ./fits.bend as S
import ./doors.bend as D
import ./pass.bend as V

# The rules for painting: the second law, and the third one on tiles of any size but nothing.

# ---------------- Every door on the way ----------------

def door_fits(+plan: P.Plan, +s: P.Spot, +ahead: P.Side, +half: Nat, +body: Nat, +tall: Nat, +wide: Nat, +thick: Nat, +climb: Nat, door: W.Door, +fits: F.Le(1n+body, half), +space: F.Le(Nat.add(body, thick), half), +inside: F.Yes(P.inside(s, ahead)), +facts: S.Facts(plan, s, ahead),
    +why: V.Why(plan, s, ahead, half, body, thick, climb), +on: F.Yes(Z.on_way(door, s, ahead)), rule: {Z.on_way(door, s, ahead) == True{} : Bool} -> Z.Passes(plan, s, ahead, W.Size{half, body, tall, wide, thick}, Nat.mul(climb, body), door)) ->
    Z.Fits(plan, s, ahead, W.Size{half, body, tall, wide, thick}, door):
  match door:
    case W.Door{+at, +side, +room, +top}:
      V.rule_fits(plan, s, ahead, half, body, tall, wide, thick, climb, at, side, room, top, fits, space, Y.low.on(plan, s, ahead, at, side, Y.here_or_there(at, side, s, ahead, room, top, on)), inside, facts, why,
        rule(F.true(Z.on_way(W.Door{at, side, room, top}, s, ahead), on)))

def each_fits(doors: List<&2, W.Door>, +plan: P.Plan, +s: P.Spot, +ahead: P.Side, +half: Nat, +body: Nat, +tall: Nat, +wide: Nat, +thick: Nat, +climb: Nat, +fits: F.Le(1n+body, half), +space: F.Le(Nat.add(body, thick), half), +inside: F.Yes(P.inside(s, ahead)), +facts: S.Facts(plan, s, ahead),
    +why: V.Why(plan, s, ahead, half, body, thick, climb), each: Z.EachDoor(doors, s, ahead, door => Z.Passes(plan, s, ahead, W.Size{half, body, tall, wide, thick}, Nat.mul(climb, body), door))) ->
    Z.EachDoor(doors, s, ahead, door => Z.Fits(plan, s, ahead, W.Size{half, body, tall, wide, thick}, door)):
  match doors:
    case Nil{}:
      Unit{}
    case Con{+door, +rest}:
      (here, more) = each
      (on => door_fits(plan, s, ahead, half, body, tall, wide, thick, climb, door, fits, space, inside, facts, why, F.yes(Z.on_way(door, s, ahead), on), here),
        each_fits(rest, plan, s, ahead, half, body, tall, wide, thick, climb, fits, space, inside, facts, why, more))

def door_rule(+plan: P.Plan, +s: P.Spot, +ahead: P.Side, +half: Nat, +body: Nat, +tall: Nat, +wide: Nat, +thick: Nat, door: W.Door, sizes: D.Sizes(half, body, thick), +high: F.Le(1n, tall), +inside: F.Yes(P.inside(s, ahead)), +facts: S.Facts(plan, s, ahead),
    +flat: V.Flat(plan, s, ahead), +on: F.Yes(Z.on_way(door, s, ahead)), fit: {Z.on_way(door, s, ahead) == True{} : Bool} -> Z.Fits(plan, s, ahead, W.Size{half, body, tall, wide, thick}, door)) ->
    Z.Passes(plan, s, ahead, W.Size{half, body, tall, wide, thick}, 0n, door):
  match door:
    case W.Door{+at, +side, +room, +top}:
      (+fits, (+space, (+thin, +solid))) = sizes
      V.fits_rule(plan, s, ahead, half, body, tall, wide, thick, at, side, room, top, fits, space, thin, solid, high, Y.low.on(plan, s, ahead, at, side, Y.here_or_there(at, side, s, ahead, room, top, on)), inside, facts, flat,
        V.one_of(plan, s, ahead, at, side, Y.here_or_there(at, side, s, ahead, room, top, on), N.these(s, ahead, False{}, inside)), F.order(body, wide), fit(F.true(Z.on_way(W.Door{at, side, room, top}, s, ahead), on)))

def each_rule(doors: List<&2, W.Door>, +plan: P.Plan, +s: P.Spot, +ahead: P.Side, +half: Nat, +body: Nat, +tall: Nat, +wide: Nat, +thick: Nat, +sizes: D.Sizes(half, body, thick), +high: F.Le(1n, tall), +inside: F.Yes(P.inside(s, ahead)), +facts: S.Facts(plan, s, ahead),
    +flat: V.Flat(plan, s, ahead), each: Z.EachDoor(doors, s, ahead, door => Z.Fits(plan, s, ahead, W.Size{half, body, tall, wide, thick}, door))) ->
    Z.EachDoor(doors, s, ahead, door => Z.Passes(plan, s, ahead, W.Size{half, body, tall, wide, thick}, 0n, door)):
  match doors:
    case Nil{}:
      Unit{}
    case Con{+door, +rest}:
      (here, more) = each
      (on => door_rule(plan, s, ahead, half, body, tall, wide, thick, door, sizes, high, inside, facts, flat, F.yes(Z.on_way(door, s, ahead), on), here),
        each_rule(rest, plan, s, ahead, half, body, tall, wide, thick, sizes, high, inside, facts, flat, more))

# ---------------- The second law ----------------

def flat(+plan: P.Plan, +s: P.Spot, +ahead: P.Side, +inside: F.Yes(P.inside(s, ahead)), +level: N.Flat(plan, s, ahead)) -> V.Flat(plan, s, ahead):
  (N.flat_first(plan, s, ahead, N.tile_of(s, ahead, False{}), N.tile_of(s, ahead, True{}), N.these(s, ahead, False{}, inside), level),
    N.flat_second(plan, s, ahead, N.tile_of(s, ahead, False{}), N.tile_of(s, ahead, True{}), N.these(s, ahead, False{}, inside), level))

def Rules(+plan: P.Plan, +doors: List<&2, W.Door>, +s: P.Spot, +ahead: P.Side, +size: W.Size) -> Type:
  Pair({L.joined(plan, s, ahead) == True{} : Bool}, Z.EachDoor(doors, s, ahead, door => Z.Passes(plan, s, ahead, size, 0n, door)))

def rules_of(+plan: P.Plan, +doors: List<&2, W.Door>, +s: P.Spot, +ahead: P.Side, +half: Nat, +body: Nat, +tall: Nat, +wide: Nat, +thick: Nat, +sizes: D.Sizes(half, body, thick), +high: F.Le(1n, tall), +level: N.Flat(plan, s, ahead),
    fit: D.Fit(plan, doors, s, ahead, W.Size{half, body, tall, wide, thick})) -> Rules(plan, doors, s, ahead, W.Size{half, body, tall, wide, thick}):
  (yes, each) = fit
  +joined = F.yes(L.joined(plan, s, ahead), yes)
  +inside = D.inside(plan, s, ahead, joined)
  (F.true(L.joined(plan, s, ahead), joined), each_rule(doors, plan, s, ahead, half, body, tall, wide, thick, sizes, high, inside, D.facts(plan, s, ahead, joined), flat(plan, s, ahead, inside, level), each))

def fit_of(+plan: P.Plan, +doors: List<&2, W.Door>, +s: P.Spot, +ahead: P.Side, +half: Nat, +body: Nat, +tall: Nat, +wide: Nat, +thick: Nat, sizes: D.Sizes(half, body, thick), +level: N.Flat(plan, s, ahead),
    rules: Rules(plan, doors, s, ahead, W.Size{half, body, tall, wide, thick})) -> D.Fit(plan, doors, s, ahead, W.Size{half, body, tall, wide, thick}):
  (+fits, (+space, _)) = sizes
  (yes, each) = rules
  +joined = F.yes(L.joined(plan, s, ahead), yes)
  +inside = D.inside(plan, s, ahead, joined)
  (F.true(L.joined(plan, s, ahead), joined), each_fits(doors, plan, s, ahead, half, body, tall, wide, thick, 0n, fits, space, inside, D.facts(plan, s, ahead, joined), Inl{flat(plan, s, ahead, inside, level)}, each))

def plain(+plan: P.Plan, +doors: List<&2, W.Door>, +s: P.Spot, +ahead: P.Side, size: W.Size, sound: Z.Sound(size), tall: Z.Tall(size), level: {L.on_ramp(plan, s) || L.on_ramp(plan, P.next(s, ahead)) == False{} : Bool}) ->
    L.Exactly(D.Open(plan, doors, s, ahead, size), Rules(plan, doors, s, ahead, size)):
  match size:
    case W.Size{+half, +body, +tall1, +wide, +thick}:
      +sizes = D.sizes_of(half, body, thick, sound)
      +high = F.yes(Nat.is_le(1n, tall1), tall)
      +level2 = N.both_no(L.on_ramp(plan, s), L.on_ramp(plan, P.next(s, ahead)), level)
      +fits = B.first(F.Le(1n+body, half), F.Both(F.Le(Nat.add(body, thick), half), F.Both(F.Le(1n, body), F.Le(1n, thick))), sizes)
      (open => rules_of(plan, doors, s, ahead, half, body, tall1, wide, thick, sizes, high, level2, D.open_fits(plan, doors, s, ahead, half, body, tall1, wide, thick, sizes, D.opened(plan, doors, s, ahead, half, body, tall1, wide, thick, fits, open))),
        rules => D.fits_open(plan, doors, s, ahead, half, body, tall1, wide, thick, sizes, fit_of(plan, doors, s, ahead, half, body, tall1, wide, thick, sizes, level2, rules)))

# ---------------- How far ramps climb beside the way ----------------

# `top` is at least as high as all that ramps lead to around the corner on this side, from both tiles.
def Beside(+plan: P.Plan, +s: P.Spot, +ahead: P.Side, +top: Nat, +left: Bool) -> Bool:
  +side = H.across(M.along_x(ahead), left)
  Nat.is_le(L.highest(plan, s, side, ahead), top) && Nat.is_le(L.highest(plan, P.next(s, ahead), side, P.opposite(ahead)), top)

def is_beside(ahead: P.Side, left: Bool) -> {Z.beside(ahead, H.across(M.along_x(ahead), left)) == True{} : Bool}:
  match ahead left:
    case P.East{} True{}:
      {==}
    case P.East{} False{}:
      {==}
    case P.South{} True{}:
      {==}
    case P.South{} False{}:
      {==}
    case P.West{} True{}:
      {==}
    case P.West{} False{}:
      {==}
    case P.North{} True{}:
      {==}
    case P.North{} False{}:
      {==}

def two_no(+a: Nat, +b: Nat, +top: Nat, no: F.No(Nat.is_le(a, top) && Nat.is_le(b, top)), both: Pair(L.AtMost(a, top), L.AtMost(b, top))) -> Empty:
  (one, other) = both
  B.clash(Nat.is_le(a, top) && Nat.is_le(b, top), B.and_yes(Nat.is_le(a, top), Nat.is_le(b, top), F.yes(Nat.is_le(a, top), one), F.yes(Nat.is_le(b, top), other)), no)

def climbs_no(+plan: P.Plan, +s: P.Spot, +ahead: P.Side, +climb: Nat, +left: Bool, no: F.No(Beside(plan, s, ahead, Nat.add(Z.higher(plan, s, ahead), climb), left)), climbs: Z.Climbs(plan, s, ahead, climb)) -> Empty:
  +side = H.across(M.along_x(ahead), left)
  two_no(L.highest(plan, s, side, ahead), L.highest(plan, P.next(s, ahead), side, P.opposite(ahead)), Nat.add(Z.higher(plan, s, ahead), climb), no, climbs(side, is_beside(ahead, left)))

def Both(+plan: P.Plan, +s: P.Spot, +ahead: P.Side, +top: Nat) -> Data:
  F.Both(F.Yes(Beside(plan, s, ahead, top, True{})), F.Yes(Beside(plan, s, ahead, top, False{})))

# `Climbs` can be asked once, so it's asked about the side that fails.
def climbs_as(+plan: P.Plan, +s: P.Spot, +ahead: P.Side, +climb: Nat, climbs: Z.Climbs(plan, s, ahead, climb), c: F.One(F.Yes(Beside(plan, s, ahead, Nat.add(Z.higher(plan, s, ahead), climb), True{})), F.No(Beside(plan, s, ahead, Nat.add(Z.higher(plan, s, ahead), climb), True{}))),
    d: F.One(F.Yes(Beside(plan, s, ahead, Nat.add(Z.higher(plan, s, ahead), climb), False{})), F.No(Beside(plan, s, ahead, Nat.add(Z.higher(plan, s, ahead), climb), False{})))) -> Both(plan, s, ahead, Nat.add(Z.higher(plan, s, ahead), climb)):
  match c d:
    case Inl{one} Inl{other}:
      (one, other)
    case Inr{no} d:
      Empty.absurd(Both(plan, s, ahead, Nat.add(Z.higher(plan, s, ahead), climb)), climbs_no(plan, s, ahead, climb, True{}, no, climbs))
    case Inl{_} Inr{no}:
      Empty.absurd(Both(plan, s, ahead, Nat.add(Z.higher(plan, s, ahead), climb)), climbs_no(plan, s, ahead, climb, False{}, no, climbs))

def UpAt(+plan: P.Plan, +n: P.Spot, +x_axis: Bool, +second: Bool, +top: Nat) -> Data:
  F.Both(F.Le(L.highest(plan, n, H.across(x_axis, True{}), H.way(x_axis, second)), top), F.Le(L.highest(plan, n, H.across(x_axis, False{}), H.way(x_axis, second)), top))

def here(+a: Nat, +b: Nat, +c: Nat, +d: Nat, +top: Nat, both: F.Both(F.Yes(Nat.is_le(a, top) && Nat.is_le(b, top)), F.Yes(Nat.is_le(c, top) && Nat.is_le(d, top)))) -> F.Both(F.Le(a, top), F.Le(c, top)):
  (one, other) = both
  (B.first(F.Le(a, top), F.Le(b, top), B.and_two(Nat.is_le(a, top), Nat.is_le(b, top), one)), B.first(F.Le(c, top), F.Le(d, top), B.and_two(Nat.is_le(c, top), Nat.is_le(d, top), other)))

def there(+a: Nat, +b: Nat, +c: Nat, +d: Nat, +top: Nat, both: F.Both(F.Yes(Nat.is_le(a, top) && Nat.is_le(b, top)), F.Yes(Nat.is_le(c, top) && Nat.is_le(d, top)))) -> F.Both(F.Le(b, top), F.Le(d, top)):
  (one, other) = both
  (B.second(F.Le(a, top), F.Le(b, top), B.and_two(Nat.is_le(a, top), Nat.is_le(b, top), one)), B.second(F.Le(c, top), F.Le(d, top), B.and_two(Nat.is_le(c, top), Nat.is_le(d, top), other)))

def up_at(+plan: P.Plan, +s: P.Spot, ahead: P.Side, second: Bool, +top: Nat, both: Both(plan, s, ahead, top)) -> UpAt(plan, N.spot(s, ahead, second), M.along_x(ahead), second, top):
  match ahead second:
    case P.East{} False{}:
      here(L.highest(plan, s, P.North{}, P.East{}), L.highest(plan, P.next(s, P.East{}), P.North{}, P.West{}), L.highest(plan, s, P.South{}, P.East{}), L.highest(plan, P.next(s, P.East{}), P.South{}, P.West{}), top, both)
    case P.East{} True{}:
      there(L.highest(plan, s, P.North{}, P.East{}), L.highest(plan, P.next(s, P.East{}), P.North{}, P.West{}), L.highest(plan, s, P.South{}, P.East{}), L.highest(plan, P.next(s, P.East{}), P.South{}, P.West{}), top, both)
    case P.South{} False{}:
      here(L.highest(plan, s, P.West{}, P.South{}), L.highest(plan, P.next(s, P.South{}), P.West{}, P.North{}), L.highest(plan, s, P.East{}, P.South{}), L.highest(plan, P.next(s, P.South{}), P.East{}, P.North{}), top, both)
    case P.South{} True{}:
      there(L.highest(plan, s, P.West{}, P.South{}), L.highest(plan, P.next(s, P.South{}), P.West{}, P.North{}), L.highest(plan, s, P.East{}, P.South{}), L.highest(plan, P.next(s, P.South{}), P.East{}, P.North{}), top, both)
    case P.West{} True{}:
      here(L.highest(plan, s, P.North{}, P.West{}), L.highest(plan, P.next(s, P.West{}), P.North{}, P.East{}), L.highest(plan, s, P.South{}, P.West{}), L.highest(plan, P.next(s, P.West{}), P.South{}, P.East{}), top, both)
    case P.West{} False{}:
      there(L.highest(plan, s, P.North{}, P.West{}), L.highest(plan, P.next(s, P.West{}), P.North{}, P.East{}), L.highest(plan, s, P.South{}, P.West{}), L.highest(plan, P.next(s, P.West{}), P.South{}, P.East{}), top, both)
    case P.North{} True{}:
      here(L.highest(plan, s, P.West{}, P.North{}), L.highest(plan, P.next(s, P.North{}), P.West{}, P.South{}), L.highest(plan, s, P.East{}, P.North{}), L.highest(plan, P.next(s, P.North{}), P.East{}, P.South{}), top, both)
    case P.North{} False{}:
      there(L.highest(plan, s, P.West{}, P.North{}), L.highest(plan, P.next(s, P.North{}), P.West{}, P.South{}), L.highest(plan, s, P.East{}, P.North{}), L.highest(plan, P.next(s, P.North{}), P.East{}, P.South{}), top, both)

def up(+plan: P.Plan, +s: P.Spot, +ahead: P.Side, +second: Bool, +climb: Nat, +inside: F.Yes(P.inside(s, ahead)), both: Both(plan, s, ahead, Nat.add(Z.higher(plan, s, ahead), climb))) ->
    C.Up(plan, M.along_x(ahead), second, K.count(s, ahead), K.line_of(s, ahead), Z.higher(plan, s, ahead), climb):
  %N.spot_is(s, ahead, second, inside) : UpAt(plan, _, M.along_x(ahead), second, Nat.add(Z.higher(plan, s, ahead), climb))
  up_at(plan, s, ahead, second, Nat.add(Z.higher(plan, s, ahead), climb), both)

# ---------------- The third law, on tiles with a size ----------------

def fits_in(+half: Nat, +body: Nat, +thick: Nat, +real: F.Le(1n, half), +slim: F.Le(Nat.add(Nat.add(body, body), thick), half), c: F.One(F.Le(1n, body), F.No(Nat.is_le(1n, body)))) -> F.Le(1n+body, half):
  match c:
    case Inl{+some}:
      A.le([half, body, thick], [A.Hint{G.L{1n}, G.A{G.A{G.V{1n}, G.V{1n}}, G.V{2n}}, G.V{0n}}, A.Hint{G.L{1n}, G.L{1n}, G.V{1n}}], G.A{G.L{1n}, G.V{1n}}, G.V{0n}, 0n,
        G.V{2n}, (slim, (some, Unit{})), {==})
    case Inr{+no}:
      +none = B.more(1n, body, no)
      A.le([half, body], [A.Hint{G.L{1n}, G.A{G.L{1n}, G.V{1n}}, G.L{1n}}, A.Hint{G.L{1n}, G.L{1n}, G.V{0n}}], G.A{G.L{1n}, G.V{1n}}, G.V{0n}, 0n, G.L{0n},
        (none, (real, Unit{})), {==})

def slim_open(+plan: P.Plan, +doors: List<&2, W.Door>, +s: P.Spot, +ahead: P.Side, +half: Nat, +body: Nat, +tall: Nat, +wide: Nat, +thick: Nat, +real: F.Le(1n, half), +slim: F.Le(Nat.add(Nat.add(body, body), thick), half), +joined: F.Yes(L.joined(plan, s, ahead)), +climb: Nat, climbs: Z.Climbs(plan, s, ahead, climb),
    each: Z.EachDoor(doors, s, ahead, door => Z.Passes(plan, s, ahead, W.Size{half, body, tall, wide, thick}, Nat.mul(climb, body), door))) -> D.Open(plan, doors, s, ahead, W.Size{half, body, tall, wide, thick}):
  +fits = fits_in(half, body, thick, real, slim, F.order(1n, body))
  +space = A.le([half, body, thick], [A.Hint{G.L{1n}, G.A{G.A{G.V{1n}, G.V{1n}}, G.V{2n}}, G.V{0n}}], G.A{G.V{1n}, G.V{2n}}, G.V{0n}, 0n, G.V{1n}, (slim, Unit{}), {==})
  +inside = D.inside(plan, s, ahead, joined)
  +facts = D.facts(plan, s, ahead, joined)
  +top = Nat.add(Z.higher(plan, s, ahead), climb)
  +both = climbs_as(plan, s, ahead, climb, climbs, F.either(Beside(plan, s, ahead, top, True{})), F.either(Beside(plan, s, ahead, top, False{})))
  D.open(plan, doors, s, ahead, half, body, tall, wide, thick, fits, joined, D.all_past(doors, plan, s, ahead, half, body, tall, wide, thick, fits, space, joined, facts, inside,
    each_fits(doors, plan, s, ahead, half, body, tall, wide, thick, climb, fits, space, inside, facts, Inr{(slim, (up(plan, s, ahead, False{}, climb, inside, both), up(plan, s, ahead, True{}, climb, inside, both)))}, each)))
