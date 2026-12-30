import Base
import ../../painted-map-162/map.bend as P
import ../../painted-map-162/subject.bend as M
import ../../painted-map-162/statements.bend as L
import ../../painted-map-162/parts/facts.bend as F
import ../../painted-map-162/parts/linear.bend as A
import ../../painted-map-162/parts/algebra.bend as G
import ../../painted-map-162/parts/ramps.bend as X
import ../../painted-map-162/parts/walk.bend as K
import ../../painted-map-162/parts/way.bend as V
import ../../painted-map-162/parts/jump.bend as E
import ../../painted-map-162/parts/room.bend as N
import ../map.bend as W
import ../subject.bend as D
import ./bits.bend as B
import ./blocks.bend as J
import ./moves.bend as C
import ./level.bend as H
import ./limit.bend as I
import ./doors.bend as R

# The third law also speaks about tiles without a size, where the body has none either. Every
# height is nothing there, so nothing is in the way.

# ---------------- There are heights ----------------

def top_some(+plan: P.Plan, +x_axis: Bool, second: Bool, +a: Nat, +b: Nat) -> N.IsSome(N.top(plan, x_axis, second, a, b, 0n, 0n, 0n)):
  match second:
    case False{}:
      N.has_top.on(plan, x_axis, False{}, a, b, 0n, 0n, 0n, N.top(plan, x_axis, False{}, a, b, 0n, 0n, 0n), (0n, (Unit{}, (Unit{}, Unit{}))), V.tops(plan, x_axis, False{}, a, b, 0n, 0n, 0n, {==}))
    case True{}:
      N.has_top.on(plan, x_axis, True{}, a, b, 0n, 0n, 0n, N.top(plan, x_axis, True{}, a, b, 0n, 0n, 0n), (0n, (Unit{}, (Unit{}, Unit{}))), V.tops(plan, x_axis, True{}, a, b, 0n, 0n, 0n, {==}))

def before_some(+plan: P.Plan, +x_axis: Bool, +a: Nat, +b: Nat) -> N.IsSome(M.before(H.one(plan, x_axis, a, b, 0n, 0n), H.two(plan, x_axis, a, b, 0n, 0n), 0n, 0n, 0n)):
  +y = N.top(plan, x_axis, False{}, a, b, 0n, 0n, 0n)
  +z = N.top(plan, x_axis, True{}, a, b, 0n, 0n, 0n)
  %Equal.sym(Maybe<&2, Nat>, M.before(H.one(plan, x_axis, a, b, 0n, 0n), H.two(plan, x_axis, a, b, 0n, 0n), 0n, 0n, 0n), E.early(True{}, False{}, y, z), I.before_is(plan, x_axis, a, b, 0n, 0n, 0n)) : N.IsSome(_)
  H.some_early(True{}, False{}, y, z, top_some(plan, x_axis, False{}, a, b), Unit{}, Unit{})

def after_some(+plan: P.Plan, +x_axis: Bool, +a: Nat, +b: Nat) -> N.IsSome(M.after(H.one(plan, x_axis, a, b, 0n, 0n), H.two(plan, x_axis, a, b, 0n, 0n), 0n, 0n, 0n)):
  +y = N.top(plan, x_axis, False{}, a, b, 0n, 0n, 0n)
  +z = N.top(plan, x_axis, True{}, a, b, 0n, 0n, 0n)
  %Equal.sym(Maybe<&2, Nat>, M.after(H.one(plan, x_axis, a, b, 0n, 0n), H.two(plan, x_axis, a, b, 0n, 0n), 0n, 0n, 0n), E.early(False{}, True{}, y, z), I.after_is(plan, x_axis, a, b, 0n, 0n, 0n)) : N.IsSome(_)
  H.some_early(False{}, True{}, y, z, Unit{}, top_some(plan, x_axis, True{}, a, b), Unit{})

def lift(+plan: P.Plan, +x_axis: Bool, +a: Nat, +b: Nat) -> P.Lift:
  H.lift(H.before(plan, x_axis, a, b, 0n, 0n, 0n), H.after(plan, x_axis, a, b, 0n, 0n, 0n))

def heights_are(+plan: P.Plan, +x_axis: Bool, +a: Nat, +b: Nat) -> {M.heights_at(H.one(plan, x_axis, a, b, 0n, 0n), H.two(plan, x_axis, a, b, 0n, 0n), 0n, 0n, 0n) == Some{lift(plan, x_axis, a, b)} : Maybe<&2, P.Lift>}:
  +xs = H.one(plan, x_axis, a, b, 0n, 0n)
  +ys = H.two(plan, x_axis, a, b, 0n, 0n)
  H.two_heights(M.before(xs, ys, 0n, 0n, 0n), M.after(xs, ys, 0n, 0n, 0n), before_some(plan, x_axis, a, b), after_some(plan, x_axis, a, b))

# ---------------- No floor is in the way ----------------

def is_far(+a: Nat, +b: Nat, +x: Nat, +z: Nat) -> F.Yes(M.far(Nat.mul(a, 0n), Nat.mul(b, 0n), 0n, x, z, 0n)):
  +one = Nat.is_le(Nat.add(Nat.mul(a, 0n), 0n), x)
  +two = Nat.is_le(Nat.add(x, 0n), Nat.mul(a, 0n))
  +three = Nat.is_le(Nat.add(Nat.mul(b, 0n), 0n), z)
  +four = Nat.is_le(Nat.add(z, 0n), Nat.mul(b, 0n))
  B.or_left(one || two || three, four, B.or_left(one || two, three, B.or_left(one, two,
    A.le([x, a], Nil{}, G.A{G.M{G.V{1n}, G.L{0n}}, G.L{0n}}, G.V{0n}, 0n, G.V{0n}, Unit{}, {==}))))

def far_free(far: Bool, +plan: P.Plan, +ramps: List<&2, M.Ramp>, +s: P.Spot, +west: Nat, +north: Nat, +low: Nat, +top: Nat, +x: Nat, +z: Nat, yes: F.Yes(far)) -> F.Yes(M.free_tile(far, plan, ramps, s, 0n, 0n, west, north, low, top, x, z)):
  match far:
    case True{}:
      Unit{}
    case False{}:
      Empty.absurd(F.Yes(M.free_tile(False{}, plan, ramps, s, 0n, 0n, west, north, low, top, x, z)), yes)

def free(tiles: List<&2, P.Tile>, +plan: P.Plan, +ramps: List<&2, M.Ramp>, +low: Nat, +top: Nat, +x: Nat, +z: Nat) -> F.Yes(M.free(tiles, plan, ramps, 0n, 0n, low, top, x, z)):
  match tiles:
    case Nil{}:
      Unit{}
    case Con{P.Tile{P.Spot{+a, +b}, _, _}, +rest}:
      +far = M.far(Nat.mul(a, 0n), Nat.mul(b, 0n), 0n, x, z, 0n)
      B.and_yes(M.free_tile(far, plan, ramps, P.Spot{a, b}, 0n, 0n, Nat.mul(a, 0n), Nat.mul(b, 0n), low, top, x, z), M.free(rest, plan, ramps, 0n, 0n, low, top, x, z),
        far_free(far, plan, ramps, P.Spot{a, b}, Nat.mul(a, 0n), Nat.mul(b, 0n), low, top, x, z, is_far(a, b, x, z)), free(rest, plan, ramps, low, top, x, z))

def fits(+plan: P.Plan, +ramps: List<&2, M.Ramp>, +tall: Nat, center: P.Spot, lift: P.Lift) -> F.Yes(M.fits(plan, ramps, 0n, 0n, tall, center, Some{lift})):
  match center lift:
    case P.Spot{+x, +z} P.Lift{+low, +high}:
      free(M.tiles_of(plan), plan, ramps, low, Nat.add(high, M.level(0n, tall)), Nat.sub(x, 0n), Nat.sub(z, 0n))

# ---------------- No frame is in the way ----------------

def kept_none(b: Bool, +block: D.Block, +from: P.Spot, +to: P.Spot, +body: Nat, +feet: Nat, +head: Nat, no: F.No(b)) -> F.Yes(D.misses_all(J.Kept(b, block), from, to, body, feet, head)):
  match b:
    case True{}:
      Empty.absurd(F.Yes(D.misses_all(J.Kept(True{}, block), from, to, body, feet, head)), no)
    case False{}:
      Unit{}

def flat_section(south: Bool, corner: P.Spot, +thick: Nat, +one: Nat, +other: Nat, +low: Nat, +top: Nat, +from: P.Spot, +to: P.Spot, +body: Nat, +feet: Nat, +head: Nat) ->
    F.Yes(D.misses_all(D.section(south, corner, thick, one, other, Nat.mul(low, 0n), Nat.mul(top, 0n)), from, to, body, feet, head)):
  match south corner:
    case True{} P.Spot{+x, +z}:
      kept_none(Nat.is_lt(Nat.mul(low, 0n), Nat.mul(top, 0n)), D.Block{Nat.sub(x, thick), Nat.add(x, thick), Nat.add(z, one), Nat.add(z, other), Nat.mul(low, 0n), Nat.mul(top, 0n)}, from, to, body, feet, head,
        I.no_lt(Nat.mul(low, 0n), Nat.mul(top, 0n), A.le([low, top], Nil{}, G.M{G.V{1n}, G.L{0n}}, G.M{G.V{0n}, G.L{0n}}, 0n, G.L{0n}, Unit{}, {==})))
    case False{} P.Spot{+x, +z}:
      kept_none(Nat.is_lt(Nat.mul(low, 0n), Nat.mul(top, 0n)), D.Block{Nat.add(x, one), Nat.add(x, other), Nat.sub(z, thick), Nat.add(z, thick), Nat.mul(low, 0n), Nat.mul(top, 0n)}, from, to, body, feet, head,
        I.no_lt(Nat.mul(low, 0n), Nat.mul(top, 0n), A.le([low, top], Nil{}, G.M{G.V{1n}, G.L{0n}}, G.M{G.V{0n}, G.L{0n}}, 0n, G.L{0n}, Unit{}, {==})))

def flat_frame(+plan: P.Plan, door: W.Door, +tall: Nat, +wide: Nat, +thick: Nat, +from: P.Spot, +to: P.Spot, +body: Nat, +feet: Nat, +head: Nat) ->
    F.Yes(D.misses_all(D.frame(plan, door, W.Size{0n, 0n, tall, wide, thick}), from, to, body, feet, head)):
  match door:
    case W.Door{+at, +side, +room, +top}:
      +post = Nat.sub(0n, wide)
      +south = M.along_x(side)
      +corner = D.corner(at, side, 0n)
      +base = P.height(plan, at)
      +low = Nat.mul(base, 0n)
      +high = Nat.mul(Nat.add(base, top), 0n)
      +bar = Nat.add(D.highest_joined(plan, at, side), room)
      +xs = D.section(south, corner, thick, 0n, post, low, high)
      +ys = D.section(south, corner, thick, Nat.sub(0n, post), 0n, low, high)
      +zs = D.section(south, corner, thick, post, Nat.sub(0n, post), Nat.mul(bar, 0n), high)
      C.missed_both(xs, D.join(ys, zs), from, to, body, feet, head, flat_section(south, corner, thick, 0n, post, base, Nat.add(base, top), from, to, body, feet, head),
        C.missed_both(ys, zs, from, to, body, feet, head, flat_section(south, corner, thick, Nat.sub(0n, post), 0n, base, Nat.add(base, top), from, to, body, feet, head),
          flat_section(south, corner, thick, post, Nat.sub(0n, post), bar, Nat.add(base, top), from, to, body, feet, head)))

def flat_frames(doors: List<&2, W.Door>, +plan: P.Plan, +tall: Nat, +wide: Nat, +thick: Nat, +from: P.Spot, +to: P.Spot, +body: Nat, +feet: Nat, +head: Nat) ->
    F.Yes(D.misses_all(D.frames(plan, doors, W.Size{0n, 0n, tall, wide, thick}), from, to, body, feet, head)):
  match doors:
    case Nil{}:
      Unit{}
    case Con{+door, +rest}:
      +size = {W.Size{0n, 0n, tall, wide, thick} : W.Size}
      C.missed_both(D.frame(plan, door, size), D.frames(plan, rest, size), from, to, body, feet, head, flat_frame(plan, door, tall, wide, thick, from, to, body, feet, head), flat_frames(rest, plan, tall, wide, thick, from, to, body, feet, head))

def moved(+plan: P.Plan, +doors: List<&2, W.Door>, +tall: Nat, +wide: Nat, +thick: Nat, +at: P.Spot, +t: Nat, lift: P.Lift) -> F.Yes(D.move(D.frames(plan, doors, W.Size{0n, 0n, tall, wide, thick}), at, at, 0n, t, Some{lift})):
  match lift:
    case P.Lift{+low, +high}:
      flat_frames(doors, plan, tall, wide, thick, at, at, 0n, low, Nat.add(high, t))

# ---------------- The way is open ----------------

def swept(+plan: P.Plan, +doors: List<&2, W.Door>, +s: P.Spot, +ahead: P.Side, +tall: Nat, +wide: Nat, +thick: Nat) -> R.Swept(plan, doors, s, ahead, 0n, 0n, tall, wide, thick):
  +x = M.along_x(ahead)
  +a = K.count(s, ahead)
  +b = K.line_of(s, ahead)
  +at = M.body_at(V.tile_spot(x, False{}, a, b), x, 0n, 0n)
  %Equal.sym(Maybe<&2, P.Lift>, M.heights_at(H.one(plan, x, a, b, 0n, 0n), H.two(plan, x, a, b, 0n, 0n), 0n, 0n, 0n), Some{lift(plan, x, a, b)}, heights_are(plan, x, a, b)) :
    F.Yes(D.move(D.frames(plan, doors, W.Size{0n, 0n, tall, wide, thick}), at, at, 0n, M.level(0n, tall), _))
  moved(plan, doors, tall, wide, thick, at, M.level(0n, tall), lift(plan, x, a, b))

def walk(+plan: P.Plan, +s: P.Spot, +ahead: P.Side, +tall: Nat, +inside: F.Yes(P.inside(s, ahead))) ->
    F.Yes(M.sweep(0n, plan, M.ramps(plan), K.first_spot(s, ahead), M.along_x(ahead), M.first(plan, M.ramps(plan), s, ahead, 0n, 0n), M.second(plan, M.ramps(plan), s, ahead, 0n, 0n), 0n, 0n, tall)):
  +x = M.along_x(ahead)
  +a = K.count(s, ahead)
  +b = K.line_of(s, ahead)
  %Equal.sym(P.Spot, K.second_spot(s, ahead), V.tile_spot(x, True{}, a, b), K.second_is(s, ahead, F.true(P.inside(s, ahead), inside))) :
    F.Yes(M.sweep(0n, plan, M.ramps(plan), K.first_spot(s, ahead), x, K.tile_at(plan, K.first_spot(s, ahead), x, 0n, 0n, 0n), K.tile_at(plan, _, x, 0n, 0n, 0n), 0n, 0n, tall))
  %Equal.sym(P.Spot, K.first_spot(s, ahead), V.tile_spot(x, False{}, a, b), K.first_is(s, ahead, F.true(P.inside(s, ahead), inside))) :
    F.Yes(M.sweep(0n, plan, M.ramps(plan), _, x, K.tile_at(plan, _, x, 0n, 0n, 0n), K.tile_at(plan, V.tile_spot(x, True{}, a, b), x, 0n, 0n, 0n), 0n, 0n, tall))
  +at = M.body_at(V.tile_spot(x, False{}, a, b), x, 0n, 0n)
  %Equal.sym(Maybe<&2, P.Lift>, M.heights_at(H.one(plan, x, a, b, 0n, 0n), H.two(plan, x, a, b, 0n, 0n), 0n, 0n, 0n), Some{lift(plan, x, a, b)}, heights_are(plan, x, a, b)) :
    F.Yes(M.fits(plan, M.ramps(plan), 0n, 0n, tall, at, _))
  fits(plan, M.ramps(plan), tall, at, lift(plan, x, a, b))

def clear(+plan: P.Plan, +s: P.Spot, +ahead: P.Side, +tall: Nat, +joined: F.Yes(L.joined(plan, s, ahead))) -> F.Yes(M.open(plan, s, ahead, 0n, 0n, tall)):
  %Equal.sym(Bool, M.link(plan, s, ahead), L.joined(plan, s, ahead), X.link(plan, s, ahead)) : F.Yes(M.open_way(_, plan, M.ramps(plan), s, ahead, 0n, 0n, tall))
  %Equal.sym(Bool, L.joined(plan, s, ahead), True{}, F.true(L.joined(plan, s, ahead), joined)) : F.Yes(M.open_way(_, plan, M.ramps(plan), s, ahead, 0n, 0n, tall))
  walk(plan, s, ahead, tall, R.inside(plan, s, ahead, joined))

def open(+plan: P.Plan, +doors: List<&2, W.Door>, +s: P.Spot, +ahead: P.Side, +tall: Nat, +wide: Nat, +thick: Nat, +joined: F.Yes(L.joined(plan, s, ahead))) -> R.Open(plan, doors, s, ahead, W.Size{0n, 0n, tall, wide, thick}):
  F.true(D.open(plan, doors, s, ahead, W.Size{0n, 0n, tall, wide, thick}), R.goes(M.open(plan, s, ahead, 0n, 0n, tall), plan, doors, s, ahead, 0n, 0n, tall, wide, thick, clear(plan, s, ahead, tall, joined),
    R.from_swept(plan, doors, s, ahead, 0n, 0n, tall, wide, thick, R.inside(plan, s, ahead, joined), swept(plan, doors, s, ahead, tall, wide, thick))))
