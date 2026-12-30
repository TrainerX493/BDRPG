import Base
import ../../painted-map-162/map.bend as P
import ../../painted-map-162/subject.bend as M
import ../../painted-map-162/statements.bend as L
import ../../painted-map-162/parts/facts.bend as F
import ../../painted-map-162/parts/linear.bend as A
import ../../painted-map-162/parts/algebra.bend as G
import ../../painted-map-162/parts/walk.bend as K
import ../../painted-map-162/parts/way.bend as V
import ../../painted-map-162/parts/rise.bend as R
import ../../painted-map-162/parts/sides.bend as I
import ../../painted-map-162/keep.bend as Q
import ../map.bend as W
import ../subject.bend as D
import ../statements.bend as Z
import ./bits.bend as B
import ./moves.bend as S
import ./frame.bend as J
import ./onway.bend as Y
import ./fits.bend as T

# All doors on the map, and the first law.

# ---------------- The model's question as one sweep ----------------

def sweep(+plan: P.Plan, +doors: List<&2, W.Door>, +s: P.Spot, +ahead: P.Side, +half: Nat, +body: Nat, +tall: Nat, +wide: Nat, +thick: Nat) -> Bool:
  D.sweep(Nat.add(half, half), D.frames(plan, doors, W.Size{half, body, tall, wide, thick}), K.first_spot(s, ahead), M.along_x(ahead),
    M.first(plan, M.ramps(plan), s, ahead, half, body), M.second(plan, M.ramps(plan), s, ahead, half, body), half, body, M.level(half, tall))

def Swept(+plan: P.Plan, +doors: List<&2, W.Door>, +s: P.Spot, +ahead: P.Side, +half: Nat, +body: Nat, +tall: Nat, +wide: Nat, +thick: Nat) -> Data:
  Y.Swept(plan, s, ahead, D.frames(plan, doors, W.Size{half, body, tall, wide, thick}), half, body, M.level(half, tall))

def to_swept(+plan: P.Plan, +doors: List<&2, W.Door>, +s: P.Spot, +ahead: P.Side, +half: Nat, +body: Nat, +tall: Nat, +wide: Nat, +thick: Nat, +inside: F.Yes(P.inside(s, ahead)),
    yes: F.Yes(sweep(plan, doors, s, ahead, half, body, tall, wide, thick))) -> Swept(plan, doors, s, ahead, half, body, tall, wide, thick):
  +x = M.along_x(ahead)
  +w = Nat.add(half, half)
  +a = K.count(s, ahead)
  +b = K.line_of(s, ahead)
  +blocks = D.frames(plan, doors, W.Size{half, body, tall, wide, thick})
  +t = M.level(half, tall)
  %K.first_is(s, ahead, F.true(P.inside(s, ahead), inside)) : F.Yes(D.sweep(w, blocks, _, x, K.tile_at(plan, _, x, 0n, half, body), K.tile_at(plan, V.tile_spot(x, True{}, a, b), x, w, half, body), half, body, t))
  %K.second_is(s, ahead, F.true(P.inside(s, ahead), inside)) : F.Yes(D.sweep(w, blocks, K.first_spot(s, ahead), x, K.tile_at(plan, K.first_spot(s, ahead), x, 0n, half, body), K.tile_at(plan, _, x, w, half, body), half, body, t))
  yes

def from_swept(+plan: P.Plan, +doors: List<&2, W.Door>, +s: P.Spot, +ahead: P.Side, +half: Nat, +body: Nat, +tall: Nat, +wide: Nat, +thick: Nat, +inside: F.Yes(P.inside(s, ahead)),
    yes: Swept(plan, doors, s, ahead, half, body, tall, wide, thick)) -> F.Yes(sweep(plan, doors, s, ahead, half, body, tall, wide, thick)):
  +x = M.along_x(ahead)
  +w = Nat.add(half, half)
  +a = K.count(s, ahead)
  +b = K.line_of(s, ahead)
  +blocks = D.frames(plan, doors, W.Size{half, body, tall, wide, thick})
  +t = M.level(half, tall)
  %Equal.sym(P.Spot, K.second_spot(s, ahead), V.tile_spot(x, True{}, a, b), K.second_is(s, ahead, F.true(P.inside(s, ahead), inside))) : F.Yes(D.sweep(w, blocks, K.first_spot(s, ahead), x, K.tile_at(plan, K.first_spot(s, ahead), x, 0n, half, body), K.tile_at(plan, _, x, w, half, body), half, body, t))
  %Equal.sym(P.Spot, K.first_spot(s, ahead), V.tile_spot(x, False{}, a, b), K.first_is(s, ahead, F.true(P.inside(s, ahead), inside))) : F.Yes(D.sweep(w, blocks, _, x, K.tile_at(plan, _, x, 0n, half, body), K.tile_at(plan, V.tile_spot(x, True{}, a, b), x, w, half, body), half, body, t))
  yes

# ---------------- One frame of the model ----------------

def One(+plan: P.Plan, +door: W.Door, +s: P.Spot, +ahead: P.Side, +half: Nat, +body: Nat, +tall: Nat, +wide: Nat, +thick: Nat) -> Data:
  Y.Swept(plan, s, ahead, D.frame(plan, door, W.Size{half, body, tall, wide, thick}), half, body, M.level(half, tall))

def placed(+plan: P.Plan, +s: P.Spot, +ahead: P.Side, +half: Nat, +wide: Nat, +thick: Nat, +at: P.Spot, +side: P.Side, +room: Nat, +top: Nat, +joined: F.Yes(L.joined(plan, s, ahead)), +on: F.Yes(Z.on_way(W.Door{at, side, room, top}, s, ahead))) ->
    Y.Placed(plan, s, ahead, half, wide, thick, at, side, room, top):
  Y.placed.on(plan, s, ahead, half, wide, thick, at, side, room, top, joined, Y.here_or_there(at, side, s, ahead, room, top, on))

def one_past(+plan: P.Plan, +s: P.Spot, +ahead: P.Side, +half: Nat, +body: Nat, +tall: Nat, +wide: Nat, +thick: Nat, +at: P.Spot, +side: P.Side, +room: Nat, +top: Nat, +joined: F.Yes(L.joined(plan, s, ahead)), +on: F.Yes(Z.on_way(W.Door{at, side, room, top}, s, ahead)),
    all: One(plan, W.Door{at, side, room, top}, s, ahead, half, body, tall, wide, thick)) -> T.Past(plan, s, ahead, T.gate(plan, s, ahead, wide, thick, at, room, top), half, body, tall):
  %placed(plan, s, ahead, half, wide, thick, at, side, room, top, joined, on) : Y.Swept(plan, s, ahead, _, half, body, M.level(half, tall))
  all

def past_one(+plan: P.Plan, +s: P.Spot, +ahead: P.Side, +half: Nat, +body: Nat, +tall: Nat, +wide: Nat, +thick: Nat, +at: P.Spot, +side: P.Side, +room: Nat, +top: Nat, +joined: F.Yes(L.joined(plan, s, ahead)), +on: F.Yes(Z.on_way(W.Door{at, side, room, top}, s, ahead)),
    all: T.Past(plan, s, ahead, T.gate(plan, s, ahead, wide, thick, at, room, top), half, body, tall)) -> One(plan, W.Door{at, side, room, top}, s, ahead, half, body, tall, wide, thick):
  +w = Nat.add(half, half)
  %Equal.sym(List<&2, D.Block>, J.frame(M.along_x(side), D.corner(at, side, w), half, wide, thick, P.height(plan, at), D.highest_joined(plan, at, side), room, top),
    J.frame(M.along_x(ahead), J.edge(M.along_x(ahead), K.count(s, ahead), K.line_of(s, ahead), half), half, wide, thick, P.height(plan, at), Z.higher(plan, s, ahead), room, top),
    placed(plan, s, ahead, half, wide, thick, at, side, room, top, joined, on)) : Y.Swept(plan, s, ahead, _, half, body, M.level(half, tall))
  all

def off_one(+plan: P.Plan, +s: P.Spot, +ahead: P.Side, +half: Nat, +body: Nat, +tall: Nat, +wide: Nat, +thick: Nat, +at: P.Spot, +side: P.Side, +room: Nat, +top: Nat, +fits: F.Le(1n+body, half), +space: F.Le(Nat.add(body, thick), half), +inside: F.Yes(P.inside(s, ahead)),
    +off: F.No(Z.on_way(W.Door{at, side, room, top}, s, ahead))) -> One(plan, W.Door{at, side, room, top}, s, ahead, half, body, tall, wide, thick):
  Y.passes(plan, s, ahead, D.frame(plan, W.Door{at, side, room, top}, W.Size{half, body, tall, wide, thick}), half, body, M.level(half, tall), fits,
    hits => Y.off_hit(plan, s, ahead, half, body, wide, thick, M.level(half, tall), at, side, room, top, D.highest_joined(plan, at, side), space, inside, off, hits))

# ---------------- Every door ----------------

def nothing.no(+plan: P.Plan, +s: P.Spot, +ahead: P.Side, +half: Nat, +body: Nat, +tall: Nat, hits: Y.Hits(plan, s, ahead, Nil{}, half, body, tall)) -> Empty:
  (_, (_, (_, no))) = hits
  no

def nothing(+plan: P.Plan, +s: P.Spot, +ahead: P.Side, +half: Nat, +body: Nat, +tall: Nat, +fits: F.Le(1n+body, half)) -> Y.Swept(plan, s, ahead, Nil{}, half, body, tall):
  Y.passes(plan, s, ahead, Nil{}, half, body, tall, fits, hits => nothing.no(plan, s, ahead, half, body, tall, hits))

def two(+plan: P.Plan, +s: P.Spot, +ahead: P.Side, +xs: List<&2, D.Block>, +ys: List<&2, D.Block>, +half: Nat, +body: Nat, +tall: Nat, +all: Y.Swept(plan, s, ahead, D.join(xs, ys), half, body, tall)) ->
    F.Both(Y.Swept(plan, s, ahead, xs, half, body, tall), Y.Swept(plan, s, ahead, ys, half, body, tall)):
  +x = M.along_x(ahead)
  +a = K.count(s, ahead)
  +b = K.line_of(s, ahead)
  S.swept_two(Nat.add(half, half), xs, ys, V.tile_spot(x, False{}, a, b), x, V.floors(plan, x, False{}, a, b, half, body), V.floors(plan, x, True{}, a, b, half, body), half, body, tall, all)

def join(+plan: P.Plan, +s: P.Spot, +ahead: P.Side, +xs: List<&2, D.Block>, +ys: List<&2, D.Block>, +half: Nat, +body: Nat, +tall: Nat, +one: Y.Swept(plan, s, ahead, xs, half, body, tall), +other: Y.Swept(plan, s, ahead, ys, half, body, tall)) ->
    Y.Swept(plan, s, ahead, D.join(xs, ys), half, body, tall):
  +x = M.along_x(ahead)
  +a = K.count(s, ahead)
  +b = K.line_of(s, ahead)
  S.swept_both(Nat.add(half, half), xs, ys, V.tile_spot(x, False{}, a, b), x, V.floors(plan, x, False{}, a, b, half, body), V.floors(plan, x, True{}, a, b, half, body), half, body, tall, one, other)

# What the first two laws ask of the sizes.
def Sizes(+half: Nat, +body: Nat, +thick: Nat) -> Data:
  F.Both(F.Le(1n+body, half), F.Both(F.Le(Nat.add(body, thick), half), F.Both(F.Le(1n, body), F.Le(1n, thick))))

def door_fits(+plan: P.Plan, +s: P.Spot, +ahead: P.Side, +half: Nat, +body: Nat, +tall: Nat, +wide: Nat, +thick: Nat, door: W.Door, sizes: Sizes(half, body, thick), +joined: F.Yes(L.joined(plan, s, ahead)), +facts: T.Facts(plan, s, ahead),
    +on: F.Yes(Z.on_way(door, s, ahead)), all: One(plan, door, s, ahead, half, body, tall, wide, thick)) -> Z.Fits(plan, s, ahead, W.Size{half, body, tall, wide, thick}, door):
  match door:
    case W.Door{+at, +side, +room, +top}:
      (+fits, (+space, (+thin, +solid))) = sizes
      T.fits(plan, s, ahead, half, body, tall, wide, thick, at, side, room, top, fits, space, thin, solid, facts, one_past(plan, s, ahead, half, body, tall, wide, thick, at, side, room, top, joined, on, all))

def each.on(+door: W.Door, +rest: List<&2, W.Door>, +plan: P.Plan, +s: P.Spot, +ahead: P.Side, +half: Nat, +body: Nat, +tall: Nat, +wide: Nat, +thick: Nat, +sizes: Sizes(half, body, thick), +joined: F.Yes(L.joined(plan, s, ahead)), +facts: T.Facts(plan, s, ahead),
    both: F.Both(One(plan, door, s, ahead, half, body, tall, wide, thick), Swept(plan, rest, s, ahead, half, body, tall, wide, thick)),
    more: Swept(plan, rest, s, ahead, half, body, tall, wide, thick) -> Z.EachDoor(rest, s, ahead, door => Z.Fits(plan, s, ahead, W.Size{half, body, tall, wide, thick}, door))) ->
    Z.EachDoor(door <> rest, s, ahead, door => Z.Fits(plan, s, ahead, W.Size{half, body, tall, wide, thick}, door)):
  (here, others) = both
  (on => door_fits(plan, s, ahead, half, body, tall, wide, thick, door, sizes, joined, facts, F.yes(Z.on_way(door, s, ahead), on), here), more(others))

# If the sweep passes, the player fits through each door on the way.
def each(doors: List<&2, W.Door>, +plan: P.Plan, +s: P.Spot, +ahead: P.Side, +half: Nat, +body: Nat, +tall: Nat, +wide: Nat, +thick: Nat, +sizes: Sizes(half, body, thick), +joined: F.Yes(L.joined(plan, s, ahead)), +facts: T.Facts(plan, s, ahead),
    +all: Swept(plan, doors, s, ahead, half, body, tall, wide, thick)) -> Z.EachDoor(doors, s, ahead, door => Z.Fits(plan, s, ahead, W.Size{half, body, tall, wide, thick}, door)):
  match doors:
    case Nil{}:
      Unit{}
    case Con{+door, +rest}:
      +size = {W.Size{half, body, tall, wide, thick} : W.Size}
      each.on(door, rest, plan, s, ahead, half, body, tall, wide, thick, sizes, joined, facts, two(plan, s, ahead, D.frame(plan, door, size), D.frames(plan, rest, size), half, body, M.level(half, tall), all),
        +more => each(rest, plan, s, ahead, half, body, tall, wide, thick, sizes, joined, facts, more))

def door_past.on(+plan: P.Plan, +s: P.Spot, +ahead: P.Side, +half: Nat, +body: Nat, +tall: Nat, +wide: Nat, +thick: Nat, +at: P.Spot, +side: P.Side, +room: Nat, +top: Nat, +fits: F.Le(1n+body, half), +space: F.Le(Nat.add(body, thick), half), +joined: F.Yes(L.joined(plan, s, ahead)), +facts: T.Facts(plan, s, ahead), +inside: F.Yes(P.inside(s, ahead)),
    c: F.One(F.Yes(Z.on_way(W.Door{at, side, room, top}, s, ahead)), F.No(Z.on_way(W.Door{at, side, room, top}, s, ahead))),
    good: {Z.on_way(W.Door{at, side, room, top}, s, ahead) == True{} : Bool} -> Z.Fits(plan, s, ahead, W.Size{half, body, tall, wide, thick}, W.Door{at, side, room, top})) -> One(plan, W.Door{at, side, room, top}, s, ahead, half, body, tall, wide, thick):
  match c:
    case Inl{+on}:
      past_one(plan, s, ahead, half, body, tall, wide, thick, at, side, room, top, joined, on,
        T.past(plan, s, ahead, half, body, tall, wide, thick, at, side, room, top, fits, space, Y.low.on(plan, s, ahead, at, side, Y.here_or_there(at, side, s, ahead, room, top, on)), facts,
          good(F.true(Z.on_way(W.Door{at, side, room, top}, s, ahead), on))))
    case Inr{+off}:
      off_one(plan, s, ahead, half, body, tall, wide, thick, at, side, room, top, fits, space, inside, off)

def door_past(+plan: P.Plan, +s: P.Spot, +ahead: P.Side, +half: Nat, +body: Nat, +tall: Nat, +wide: Nat, +thick: Nat, door: W.Door, +fits: F.Le(1n+body, half), +space: F.Le(Nat.add(body, thick), half), +joined: F.Yes(L.joined(plan, s, ahead)), +facts: T.Facts(plan, s, ahead), +inside: F.Yes(P.inside(s, ahead)),
    good: {Z.on_way(door, s, ahead) == True{} : Bool} -> Z.Fits(plan, s, ahead, W.Size{half, body, tall, wide, thick}, door)) -> One(plan, door, s, ahead, half, body, tall, wide, thick):
  match door:
    case W.Door{+at, +side, +room, +top}:
      door_past.on(plan, s, ahead, half, body, tall, wide, thick, at, side, room, top, fits, space, joined, facts, inside, F.either(Z.on_way(W.Door{at, side, room, top}, s, ahead)), good)

# If the player fits through each of them, the sweep passes.
def all_past(doors: List<&2, W.Door>, +plan: P.Plan, +s: P.Spot, +ahead: P.Side, +half: Nat, +body: Nat, +tall: Nat, +wide: Nat, +thick: Nat, +fits: F.Le(1n+body, half), +space: F.Le(Nat.add(body, thick), half), +joined: F.Yes(L.joined(plan, s, ahead)), +facts: T.Facts(plan, s, ahead), +inside: F.Yes(P.inside(s, ahead)),
    each: Z.EachDoor(doors, s, ahead, door => Z.Fits(plan, s, ahead, W.Size{half, body, tall, wide, thick}, door))) -> Swept(plan, doors, s, ahead, half, body, tall, wide, thick):
  match doors:
    case Nil{}:
      nothing(plan, s, ahead, half, body, M.level(half, tall), fits)
    case Con{+door, +rest}:
      (here, more) = each
      +size = {W.Size{half, body, tall, wide, thick} : W.Size}
      join(plan, s, ahead, D.frame(plan, door, size), D.frames(plan, rest, size), half, body, M.level(half, tall),
        door_past(plan, s, ahead, half, body, tall, wide, thick, door, fits, space, joined, facts, inside, here), all_past(rest, plan, s, ahead, half, body, tall, wide, thick, fits, space, joined, facts, inside, more))

# ---------------- The first law ----------------

def went(c: Bool, +plan: P.Plan, +doors: List<&2, W.Door>, +s: P.Spot, +ahead: P.Side, +half: Nat, +body: Nat, +tall: Nat, +wide: Nat, +thick: Nat, yes: F.Yes(D.through(c, plan, M.ramps(plan), doors, s, ahead, W.Size{half, body, tall, wide, thick}))) ->
    F.Both(F.Yes(c), F.Yes(sweep(plan, doors, s, ahead, half, body, tall, wide, thick))):
  match c:
    case True{}:
      (Unit{}, yes)
    case False{}:
      Empty.absurd(F.Both(F.Yes(False{}), F.Yes(sweep(plan, doors, s, ahead, half, body, tall, wide, thick))), yes)

def goes(c: Bool, +plan: P.Plan, +doors: List<&2, W.Door>, +s: P.Spot, +ahead: P.Side, +half: Nat, +body: Nat, +tall: Nat, +wide: Nat, +thick: Nat, clear: F.Yes(c), yes: F.Yes(sweep(plan, doors, s, ahead, half, body, tall, wide, thick))) ->
    F.Yes(D.through(c, plan, M.ramps(plan), doors, s, ahead, W.Size{half, body, tall, wide, thick})):
  match c:
    case True{}:
      yes
    case False{}:
      Empty.absurd(F.Yes(D.through(False{}, plan, M.ramps(plan), doors, s, ahead, W.Size{half, body, tall, wide, thick})), clear)

def inside(+plan: P.Plan, +s: P.Spot, +ahead: P.Side, +joined: F.Yes(L.joined(plan, s, ahead))) -> F.Yes(P.inside(s, ahead)):
  F.yes(P.inside(s, ahead), I.inside_of(plan, s, ahead, F.true(L.joined(plan, s, ahead), joined)))

def facts(+plan: P.Plan, +s: P.Spot, +ahead: P.Side, +joined: F.Yes(L.joined(plan, s, ahead))) -> T.Facts(plan, s, ahead):
  (inside(plan, s, ahead, joined), R.paints(plan, s, ahead, joined))

def Open(+plan: P.Plan, +doors: List<&2, W.Door>, +s: P.Spot, +ahead: P.Side, +size: W.Size) -> Type:
  {D.open(plan, doors, s, ahead, size) == True{} : Bool}

def Fit(+plan: P.Plan, +doors: List<&2, W.Door>, +s: P.Spot, +ahead: P.Side, +size: W.Size) -> Type:
  Pair({L.joined(plan, s, ahead) == True{} : Bool}, Z.EachDoor(doors, s, ahead, door => Z.Fits(plan, s, ahead, size, door)))

def open_two(+plan: P.Plan, +doors: List<&2, W.Door>, +s: P.Spot, +ahead: P.Side, +half: Nat, +body: Nat, +tall: Nat, +wide: Nat, +thick: Nat, +fits: F.Le(1n+body, half), both: F.Both(F.Yes(M.open(plan, s, ahead, half, body, tall)), F.Yes(sweep(plan, doors, s, ahead, half, body, tall, wide, thick)))) ->
    F.Both(F.Yes(L.joined(plan, s, ahead)), Swept(plan, doors, s, ahead, half, body, tall, wide, thick)):
  (+clear, +yes) = both
  +joined = F.yes(L.joined(plan, s, ahead), Q.to_joined(plan, s, ahead, half, body, tall, F.true(Nat.is_le(1n+body, half), fits), F.true(M.open(plan, s, ahead, half, body, tall), clear)))
  (joined, to_swept(plan, doors, s, ahead, half, body, tall, wide, thick, inside(plan, s, ahead, joined), yes))

# An open way: the tiles are joined and the sweep past the frames passes.
def opened(+plan: P.Plan, +doors: List<&2, W.Door>, +s: P.Spot, +ahead: P.Side, +half: Nat, +body: Nat, +tall: Nat, +wide: Nat, +thick: Nat, +fits: F.Le(1n+body, half), open: Open(plan, doors, s, ahead, W.Size{half, body, tall, wide, thick})) ->
    F.Both(F.Yes(L.joined(plan, s, ahead)), Swept(plan, doors, s, ahead, half, body, tall, wide, thick)):
  open_two(plan, doors, s, ahead, half, body, tall, wide, thick, fits, went(M.open(plan, s, ahead, half, body, tall), plan, doors, s, ahead, half, body, tall, wide, thick, F.yes(D.open(plan, doors, s, ahead, W.Size{half, body, tall, wide, thick}), open)))

def open(+plan: P.Plan, +doors: List<&2, W.Door>, +s: P.Spot, +ahead: P.Side, +half: Nat, +body: Nat, +tall: Nat, +wide: Nat, +thick: Nat, +fits: F.Le(1n+body, half), +joined: F.Yes(L.joined(plan, s, ahead)), all: Swept(plan, doors, s, ahead, half, body, tall, wide, thick)) ->
    Open(plan, doors, s, ahead, W.Size{half, body, tall, wide, thick}):
  F.true(D.open(plan, doors, s, ahead, W.Size{half, body, tall, wide, thick}), goes(M.open(plan, s, ahead, half, body, tall), plan, doors, s, ahead, half, body, tall, wide, thick,
    F.yes(M.open(plan, s, ahead, half, body, tall), Q.to_open(plan, s, ahead, half, body, tall, F.true(Nat.is_le(1n+body, half), fits), F.true(L.joined(plan, s, ahead), joined))),
    from_swept(plan, doors, s, ahead, half, body, tall, wide, thick, inside(plan, s, ahead, joined), all)))

def open_fits(+plan: P.Plan, +doors: List<&2, W.Door>, +s: P.Spot, +ahead: P.Side, +half: Nat, +body: Nat, +tall: Nat, +wide: Nat, +thick: Nat, +sizes: Sizes(half, body, thick), both: F.Both(F.Yes(L.joined(plan, s, ahead)), Swept(plan, doors, s, ahead, half, body, tall, wide, thick))) ->
    Fit(plan, doors, s, ahead, W.Size{half, body, tall, wide, thick}):
  (+joined, +all) = both
  (F.true(L.joined(plan, s, ahead), joined), each(doors, plan, s, ahead, half, body, tall, wide, thick, sizes, joined, facts(plan, s, ahead, joined), all))

def fits_open(+plan: P.Plan, +doors: List<&2, W.Door>, +s: P.Spot, +ahead: P.Side, +half: Nat, +body: Nat, +tall: Nat, +wide: Nat, +thick: Nat, sizes: Sizes(half, body, thick), fit: Fit(plan, doors, s, ahead, W.Size{half, body, tall, wide, thick})) ->
    Open(plan, doors, s, ahead, W.Size{half, body, tall, wide, thick}):
  (+fits, (+space, _)) = sizes
  (yes, each) = fit
  +joined = F.yes(L.joined(plan, s, ahead), yes)
  open(plan, doors, s, ahead, half, body, tall, wide, thick, fits, joined, all_past(doors, plan, s, ahead, half, body, tall, wide, thick, fits, space, joined, facts(plan, s, ahead, joined), inside(plan, s, ahead, joined), each))

def sizes_of(+half: Nat, +body: Nat, +thick: Nat, sound: Pair(L.AtMost(1n, body), Pair(L.AtMost(1n, thick), L.AtMost(Nat.add(body, thick), half)))) -> Sizes(half, body, thick):
  (one, (other, room)) = sound
  +thin = F.yes(Nat.is_le(1n, body), one)
  +solid = F.yes(Nat.is_le(1n, thick), other)
  +space = F.yes(Nat.is_le(Nat.add(body, thick), half), room)
  (A.le([half, body, thick], [A.Hint{G.L{1n}, G.L{1n}, G.V{2n}}, A.Hint{G.L{1n}, G.A{G.V{1n}, G.V{2n}}, G.V{0n}}], G.A{G.L{1n}, G.V{1n}}, G.V{0n}, 0n, G.L{0n},
    (solid, (space, Unit{})), {==}), (space, (thin, solid)))

def ways(+plan: P.Plan, +doors: List<&2, W.Door>, +s: P.Spot, +ahead: P.Side, size: W.Size, sound: Z.Sound(size)) -> L.Exactly(Open(plan, doors, s, ahead, size), Fit(plan, doors, s, ahead, size)):
  match size:
    case W.Size{+half, +body, +tall, +wide, +thick}:
      +sizes = sizes_of(half, body, thick, sound)
      (open => open_fits(plan, doors, s, ahead, half, body, tall, wide, thick, sizes, opened(plan, doors, s, ahead, half, body, tall, wide, thick, B.first(F.Le(1n+body, half), F.Both(F.Le(Nat.add(body, thick), half), F.Both(F.Le(1n, body), F.Le(1n, thick))), sizes), open)),
        fit => fits_open(plan, doors, s, ahead, half, body, tall, wide, thick, sizes, fit))
