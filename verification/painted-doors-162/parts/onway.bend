import Base
import ../../highest-support-162/order.bend as O
import ../../painted-map-162/map.bend as P
import ../../painted-map-162/subject.bend as M
import ../../painted-map-162/statements.bend as L
import ../../painted-map-162/parts/facts.bend as F
import ../../painted-map-162/parts/logic.bend as N
import ../../painted-map-162/parts/walk.bend as K
import ../../painted-map-162/parts/way.bend as V
import ../../painted-map-162/parts/ramps.bend as X
import ../../painted-map-162/parts/sides.bend as I
import ../map.bend as W
import ../subject.bend as D
import ../statements.bend as Z
import ./bits.bend as B
import ./moves.bend as S
import ./frame.bend as R
import ./level.bend as H

# The doors that the statements call on the way are those on the edge between the two tiles, and
# the model puts their frames there.

# ---------------- The edge, from both tiles ----------------

def corner_here(s: P.Spot, ahead: P.Side, +half: Nat, inside: N.Yes(P.inside(s, ahead))) -> {D.corner(s, ahead, Nat.add(half, half)) == R.edge(M.along_x(ahead), K.count(s, ahead), K.line_of(s, ahead), half) : P.Spot}:
  match s ahead:
    case P.Spot{x, z} P.East{}:
      {==}
    case P.Spot{x, z} P.South{}:
      {==}
    case P.Spot{0n, z} P.West{}:
      Empty.absurd({D.corner(P.Spot{0n, z}, P.West{}, Nat.add(half, half)) == R.edge(True{}, 0n, z, half) : P.Spot}, O.false_not_true(inside))
    case P.Spot{1n+x, z} P.West{}:
      {==}
    case P.Spot{x, 0n} P.North{}:
      Empty.absurd({D.corner(P.Spot{x, 0n}, P.North{}, Nat.add(half, half)) == R.edge(False{}, 0n, x, half) : P.Spot}, O.false_not_true(inside))
    case P.Spot{x, 1n+z} P.North{}:
      {==}

def corner_there(s: P.Spot, ahead: P.Side, +half: Nat, inside: N.Yes(P.inside(s, ahead))) -> {D.corner(P.next(s, ahead), P.opposite(ahead), Nat.add(half, half)) == R.edge(M.along_x(ahead), K.count(s, ahead), K.line_of(s, ahead), half) : P.Spot}:
  match s ahead:
    case P.Spot{x, z} P.East{}:
      {==}
    case P.Spot{x, z} P.South{}:
      {==}
    case P.Spot{0n, z} P.West{}:
      Empty.absurd({D.corner(P.next(P.Spot{0n, z}, P.West{}), P.East{}, Nat.add(half, half)) == R.edge(True{}, 0n, z, half) : P.Spot}, O.false_not_true(inside))
    case P.Spot{1n+x, +z} P.West{}:
      Equal.cong(Nat, P.Spot, n => P.Spot{Nat.mul(1n+n, Nat.add(half, half)), Nat.mul(z, Nat.add(half, half))}, Nat.sub(x, 0n), x, O.sub_zero(x))
    case P.Spot{x, 0n} P.North{}:
      Empty.absurd({D.corner(P.next(P.Spot{x, 0n}, P.North{}), P.South{}, Nat.add(half, half)) == R.edge(False{}, 0n, x, half) : P.Spot}, O.false_not_true(inside))
    case P.Spot{+x, 1n+z} P.North{}:
      Equal.cong(Nat, P.Spot, n => P.Spot{Nat.mul(x, Nat.add(half, half)), Nat.mul(1n+n, Nat.add(half, half))}, Nat.sub(z, 0n), z, O.sub_zero(z))

def same_axis(ahead: P.Side) -> {M.along_x(P.opposite(ahead)) == M.along_x(ahead) : Bool}:
  match ahead:
    case P.East{}:
      {==}
    case P.South{}:
      {==}
    case P.West{}:
      {==}
    case P.North{}:
      {==}

# ---------------- The highest floor joined ----------------

def linked(+plan: P.Plan, +s: P.Spot, +side: P.Side, +joined: F.Yes(L.joined(plan, s, side))) -> {D.highest_joined(plan, s, side) == Nat.max(P.height(plan, P.next(s, side)), P.height(plan, s)) : Nat}:
  +h = P.height(plan, s)
  +top = Nat.max(P.height(plan, P.next(s, side)), h)
  %Equal.sym(Bool, M.link(plan, s, side), L.joined(plan, s, side), X.link(plan, s, side)) : {Bool.pick(Nat, _, top, h) == top : Nat}
  %Equal.sym(Bool, L.joined(plan, s, side), True{}, F.true(L.joined(plan, s, side), joined)) : {Bool.pick(Nat, _, top, h) == top : Nat}
  {==}

def joined_here(+plan: P.Plan, +s: P.Spot, +ahead: P.Side, +joined: F.Yes(L.joined(plan, s, ahead))) -> {D.highest_joined(plan, s, ahead) == Z.higher(plan, s, ahead) : Nat}:
  %B.max_comm(P.height(plan, P.next(s, ahead)), P.height(plan, s)) : {D.highest_joined(plan, s, ahead) == _ : Nat}
  linked(plan, s, ahead, joined)

def joined_there(+plan: P.Plan, +s: P.Spot, +ahead: P.Side, +joined: F.Yes(L.joined(plan, s, ahead))) -> {D.highest_joined(plan, P.next(s, ahead), P.opposite(ahead)) == Z.higher(plan, s, ahead) : Nat}:
  +n = P.next(s, ahead)
  %I.home(plan, s, ahead, F.true(L.joined(plan, s, ahead), joined)) : {D.highest_joined(plan, n, P.opposite(ahead)) == Nat.max(P.height(plan, _), P.height(plan, n)) : Nat}
  linked(plan, n, P.opposite(ahead), F.yes(L.joined(plan, n, P.opposite(ahead)), I.joined_back(plan, s, ahead, F.true(L.joined(plan, s, ahead), joined))))

# ---------------- A door on the way ----------------

def side_eq(a: P.Side, b: P.Side, yes: F.Yes(Z.same_side(a, b))) -> {a == b : P.Side}:
  match a b:
    case P.East{} P.East{}:
      {==}
    case P.South{} P.South{}:
      {==}
    case P.West{} P.West{}:
      {==}
    case P.North{} P.North{}:
      {==}
    case P.East{} P.South{}:
      Empty.absurd({P.East{} == P.South{} : P.Side}, yes)
    case P.East{} P.West{}:
      Empty.absurd({P.East{} == P.West{} : P.Side}, yes)
    case P.East{} P.North{}:
      Empty.absurd({P.East{} == P.North{} : P.Side}, yes)
    case P.South{} P.East{}:
      Empty.absurd({P.South{} == P.East{} : P.Side}, yes)
    case P.South{} P.West{}:
      Empty.absurd({P.South{} == P.West{} : P.Side}, yes)
    case P.South{} P.North{}:
      Empty.absurd({P.South{} == P.North{} : P.Side}, yes)
    case P.West{} P.East{}:
      Empty.absurd({P.West{} == P.East{} : P.Side}, yes)
    case P.West{} P.South{}:
      Empty.absurd({P.West{} == P.South{} : P.Side}, yes)
    case P.West{} P.North{}:
      Empty.absurd({P.West{} == P.North{} : P.Side}, yes)
    case P.North{} P.East{}:
      Empty.absurd({P.North{} == P.East{} : P.Side}, yes)
    case P.North{} P.South{}:
      Empty.absurd({P.North{} == P.South{} : P.Side}, yes)
    case P.North{} P.West{}:
      Empty.absurd({P.North{} == P.West{} : P.Side}, yes)

# The model's frame is the one between the two tiles.
def Placed(+plan: P.Plan, +s: P.Spot, +ahead: P.Side, +half: Nat, +wide: Nat, +thick: Nat, +at: P.Spot, +side: P.Side, +room: Nat, +top: Nat) -> Type:
  {R.frame(M.along_x(side), D.corner(at, side, Nat.add(half, half)), half, wide, thick, P.height(plan, at), D.highest_joined(plan, at, side), room, top) ==
    R.frame(M.along_x(ahead), R.edge(M.along_x(ahead), K.count(s, ahead), K.line_of(s, ahead), half), half, wide, thick, P.height(plan, at), Z.higher(plan, s, ahead), room, top) : List<&2, D.Block>}

def framed(-south: Bool, -south2: Bool, -corner: P.Spot, -corner2: P.Spot, +half: Nat, +wide: Nat, +thick: Nat, +base: Nat, -joined: Nat, -joined2: Nat, +room: Nat, +top: Nat,
    one: {south == south2 : Bool}, two: {corner == corner2 : P.Spot}, three: {joined == joined2 : Nat}) ->
    {R.frame(south, corner, half, wide, thick, base, joined, room, top) == R.frame(south2, corner2, half, wide, thick, base, joined2, room, top) : List<&2, D.Block>}:
  %one : {R.frame(south, corner, half, wide, thick, base, joined, room, top) == R.frame(_, corner2, half, wide, thick, base, joined2, room, top) : List<&2, D.Block>}
  %two : {R.frame(south, corner, half, wide, thick, base, joined, room, top) == R.frame(south, _, half, wide, thick, base, joined2, room, top) : List<&2, D.Block>}
  %three : {R.frame(south, corner, half, wide, thick, base, joined, room, top) == R.frame(south, corner, half, wide, thick, base, _, room, top) : List<&2, D.Block>}
  {==}

def here_or_there(+at: P.Spot, +side: P.Side, +s: P.Spot, +ahead: P.Side, +room: Nat, +top: Nat, +yes: F.Yes(Z.on_way(W.Door{at, side, room, top}, s, ahead))) ->
    F.One(F.Both(F.Yes(P.same_spot(at, s)), F.Yes(Z.same_side(side, ahead))), F.Both(F.Yes(P.same_spot(at, P.next(s, ahead))), F.Yes(Z.same_side(side, P.opposite(ahead))))):
  +n = P.next(s, ahead)
  +o = P.opposite(ahead)
  F.by(F.Yes(P.same_spot(at, s) && Z.same_side(side, ahead)), F.Yes(P.same_spot(at, n) && Z.same_side(side, o)),
    F.One(F.Both(F.Yes(P.same_spot(at, s)), F.Yes(Z.same_side(side, ahead))), F.Both(F.Yes(P.same_spot(at, n)), F.Yes(Z.same_side(side, o)))),
    B.or_two(P.same_spot(at, s) && Z.same_side(side, ahead), P.same_spot(at, n) && Z.same_side(side, o), yes),
    one => Inl{B.and_two(P.same_spot(at, s), Z.same_side(side, ahead), one)}, other => Inr{B.and_two(P.same_spot(at, n), Z.same_side(side, o), other)})

def placed.on(+plan: P.Plan, +s: P.Spot, +ahead: P.Side, +half: Nat, +wide: Nat, +thick: Nat, +at: P.Spot, +side: P.Side, +room: Nat, +top: Nat, +joined: F.Yes(L.joined(plan, s, ahead)),
    c: F.One(F.Both(F.Yes(P.same_spot(at, s)), F.Yes(Z.same_side(side, ahead))), F.Both(F.Yes(P.same_spot(at, P.next(s, ahead))), F.Yes(Z.same_side(side, P.opposite(ahead)))))) -> Placed(plan, s, ahead, half, wide, thick, at, side, room, top):
  match c:
    case Inl{(+one, +two)}:
      +x = M.along_x(ahead)
      +e = R.edge(x, K.count(s, ahead), K.line_of(s, ahead), half)
      %Equal.sym(P.Spot, at, s, N.same_spot(at, s, F.true(P.same_spot(at, s), one))) : Placed(plan, s, ahead, half, wide, thick, _, side, room, top)
      %Equal.sym(P.Side, side, ahead, side_eq(side, ahead, two)) : Placed(plan, s, ahead, half, wide, thick, s, _, room, top)
      framed(x, x, D.corner(s, ahead, Nat.add(half, half)), e, half, wide, thick, P.height(plan, s), D.highest_joined(plan, s, ahead), Z.higher(plan, s, ahead), room, top,
        {==}, corner_here(s, ahead, half, I.inside_of(plan, s, ahead, F.true(L.joined(plan, s, ahead), joined))), joined_here(plan, s, ahead, joined))
    case Inr{(+one, +two)}:
      +x = M.along_x(ahead)
      +n = P.next(s, ahead)
      +o = P.opposite(ahead)
      +e = R.edge(x, K.count(s, ahead), K.line_of(s, ahead), half)
      %Equal.sym(P.Spot, at, n, N.same_spot(at, n, F.true(P.same_spot(at, n), one))) : Placed(plan, s, ahead, half, wide, thick, _, side, room, top)
      %Equal.sym(P.Side, side, o, side_eq(side, o, two)) : Placed(plan, s, ahead, half, wide, thick, n, _, room, top)
      framed(M.along_x(o), x, D.corner(n, o, Nat.add(half, half)), e, half, wide, thick, P.height(plan, n), D.highest_joined(plan, n, o), Z.higher(plan, s, ahead), room, top,
        same_axis(ahead), corner_there(s, ahead, half, I.inside_of(plan, s, ahead, F.true(L.joined(plan, s, ahead), joined))), joined_there(plan, s, ahead, joined))

def low.on(+plan: P.Plan, +s: P.Spot, +ahead: P.Side, +at: P.Spot, +side: P.Side,
    c: F.One(F.Both(F.Yes(P.same_spot(at, s)), F.Yes(Z.same_side(side, ahead))), F.Both(F.Yes(P.same_spot(at, P.next(s, ahead))), F.Yes(Z.same_side(side, P.opposite(ahead)))))) -> F.Le(P.height(plan, at), Z.higher(plan, s, ahead)):
  match c:
    case Inl{(+one, _)}:
      %Equal.sym(P.Spot, at, s, N.same_spot(at, s, F.true(P.same_spot(at, s), one))) : F.Le(P.height(plan, _), Z.higher(plan, s, ahead))
      F.yes(Nat.is_le(P.height(plan, s), Z.higher(plan, s, ahead)), O.le_max_l(P.height(plan, s), P.height(plan, P.next(s, ahead))))
    case Inr{(+one, _)}:
      +n = P.next(s, ahead)
      %Equal.sym(P.Spot, at, n, N.same_spot(at, n, F.true(P.same_spot(at, n), one))) : F.Le(P.height(plan, _), Z.higher(plan, s, ahead))
      F.yes(Nat.is_le(P.height(plan, n), Z.higher(plan, s, ahead)), O.le_max_r(P.height(plan, s), P.height(plan, n)))

# ---------------- Doors that aren't on it ----------------

def on_here(+a: Bool, +b: Bool, yes: F.Yes(a)) -> F.Yes((a && True{}) || (b && False{})):
  match a:
    case True{}:
      Unit{}
    case False{}:
      Empty.absurd(F.Yes(False{} || (b && False{})), yes)

def on_there(a: Bool, b: Bool, yes: F.Yes(b)) -> F.Yes((a && False{}) || (b && True{})):
  match a b:
    case True{} True{}:
      Unit{}
    case False{} True{}:
      Unit{}
    case True{} False{}:
      yes
    case False{} False{}:
      yes

def back_one(+u: Nat, x: Nat, one: F.Same(u, x)) -> F.Same(u, Nat.sub(x, 0n)):
  match x:
    case 0n:
      one
    case 1n+x:
      one

def on_way(s: P.Spot, ahead: P.Side, at: P.Spot, side: P.Side, +room: Nat, +top: Nat, inside: N.Yes(P.inside(s, ahead)), on: R.On(M.along_x(ahead), K.count(s, ahead), K.line_of(s, ahead), at, side)) -> F.Yes(Z.on_way(W.Door{at, side, room, top}, s, ahead)):
  match s ahead at side:
    case P.Spot{+x, +z} P.East{} P.Spot{+u, +v} P.East{}:
      (one, two) = on
      on_here(P.same_spot(P.Spot{u, v}, P.Spot{x, z}), P.same_spot(P.Spot{u, v}, P.Spot{1n+x, z}), B.and_yes(Nat.is_eq(u, x), Nat.is_eq(v, z), one, two))
    case P.Spot{+x, +z} P.East{} P.Spot{+u, +v} P.West{}:
      (one, two) = on
      on_there(P.same_spot(P.Spot{u, v}, P.Spot{x, z}), P.same_spot(P.Spot{u, v}, P.Spot{1n+x, z}), B.and_yes(Nat.is_eq(u, 1n+x), Nat.is_eq(v, z), one, two))
    case P.Spot{+x, +z} P.South{} P.Spot{+u, +v} P.South{}:
      (one, two) = on
      on_here(P.same_spot(P.Spot{u, v}, P.Spot{x, z}), P.same_spot(P.Spot{u, v}, P.Spot{x, 1n+z}), B.and_yes(Nat.is_eq(u, x), Nat.is_eq(v, z), two, one))
    case P.Spot{+x, +z} P.South{} P.Spot{+u, +v} P.North{}:
      (one, two) = on
      on_there(P.same_spot(P.Spot{u, v}, P.Spot{x, z}), P.same_spot(P.Spot{u, v}, P.Spot{x, 1n+z}), B.and_yes(Nat.is_eq(u, x), Nat.is_eq(v, 1n+z), two, one))
    case P.Spot{1n+x, +z} P.West{} P.Spot{+u, +v} P.West{}:
      (one, two) = on
      +x = x
      on_here(P.same_spot(P.Spot{u, v}, P.Spot{1n+x, z}), P.same_spot(P.Spot{u, v}, P.Spot{Nat.sub(x, 0n), z}), B.and_yes(Nat.is_eq(u, 1n+x), Nat.is_eq(v, z), one, two))
    case P.Spot{1n+x, +z} P.West{} P.Spot{+u, +v} P.East{}:
      (one, two) = on
      +x = x
      on_there(P.same_spot(P.Spot{u, v}, P.Spot{1n+x, z}), P.same_spot(P.Spot{u, v}, P.Spot{Nat.sub(x, 0n), z}), B.and_yes(Nat.is_eq(u, Nat.sub(x, 0n)), Nat.is_eq(v, z), back_one(u, x, one), two))
    case P.Spot{+x, 1n+z} P.North{} P.Spot{+u, +v} P.North{}:
      (one, two) = on
      +z = z
      on_here(P.same_spot(P.Spot{u, v}, P.Spot{x, 1n+z}), P.same_spot(P.Spot{u, v}, P.Spot{x, Nat.sub(z, 0n)}), B.and_yes(Nat.is_eq(u, x), Nat.is_eq(v, 1n+z), two, one))
    case P.Spot{+x, 1n+z} P.North{} P.Spot{+u, +v} P.South{}:
      (one, two) = on
      +z = z
      on_there(P.same_spot(P.Spot{u, v}, P.Spot{x, 1n+z}), P.same_spot(P.Spot{u, v}, P.Spot{x, Nat.sub(z, 0n)}), B.and_yes(Nat.is_eq(u, x), Nat.is_eq(v, Nat.sub(z, 0n)), two, back_one(v, z, one)))
    case P.Spot{+x, +z} P.East{} P.Spot{+u, +v} P.South{}:
      Empty.absurd(F.Yes(Z.on_way(W.Door{P.Spot{u, v}, P.South{}, room, top}, P.Spot{x, z}, P.East{})), on)
    case P.Spot{+x, +z} P.East{} P.Spot{+u, +v} P.North{}:
      Empty.absurd(F.Yes(Z.on_way(W.Door{P.Spot{u, v}, P.North{}, room, top}, P.Spot{x, z}, P.East{})), on)
    case P.Spot{+x, +z} P.South{} P.Spot{+u, +v} P.East{}:
      Empty.absurd(F.Yes(Z.on_way(W.Door{P.Spot{u, v}, P.East{}, room, top}, P.Spot{x, z}, P.South{})), on)
    case P.Spot{+x, +z} P.South{} P.Spot{+u, +v} P.West{}:
      Empty.absurd(F.Yes(Z.on_way(W.Door{P.Spot{u, v}, P.West{}, room, top}, P.Spot{x, z}, P.South{})), on)
    case P.Spot{0n, +z} P.West{} +at +side:
      Empty.absurd(F.Yes(Z.on_way(W.Door{at, side, room, top}, P.Spot{0n, z}, P.West{})), O.false_not_true(inside))
    case P.Spot{1n+x, +z} P.West{} P.Spot{+u, +v} P.South{}:
      +x = x
      Empty.absurd(F.Yes(Z.on_way(W.Door{P.Spot{u, v}, P.South{}, room, top}, P.Spot{1n+x, z}, P.West{})), on)
    case P.Spot{1n+x, +z} P.West{} P.Spot{+u, +v} P.North{}:
      +x = x
      Empty.absurd(F.Yes(Z.on_way(W.Door{P.Spot{u, v}, P.North{}, room, top}, P.Spot{1n+x, z}, P.West{})), on)
    case P.Spot{+x, 0n} P.North{} +at +side:
      Empty.absurd(F.Yes(Z.on_way(W.Door{at, side, room, top}, P.Spot{x, 0n}, P.North{})), O.false_not_true(inside))
    case P.Spot{+x, 1n+z} P.North{} P.Spot{+u, +v} P.East{}:
      +z = z
      Empty.absurd(F.Yes(Z.on_way(W.Door{P.Spot{u, v}, P.East{}, room, top}, P.Spot{x, 1n+z}, P.North{})), on)
    case P.Spot{+x, 1n+z} P.North{} P.Spot{+u, +v} P.West{}:
      +z = z
      Empty.absurd(F.Yes(Z.on_way(W.Door{P.Spot{u, v}, P.West{}, room, top}, P.Spot{x, 1n+z}, P.North{})), on)

# ---------------- The sweep on this way ----------------

def Swept(+plan: P.Plan, +s: P.Spot, +ahead: P.Side, +blocks: List<&2, D.Block>, +half: Nat, +body: Nat, +tall: Nat) -> Data:
  +x = M.along_x(ahead)
  +a = K.count(s, ahead)
  +b = K.line_of(s, ahead)
  S.Swept(Nat.add(half, half), blocks, V.tile_spot(x, False{}, a, b), x, H.one(plan, x, a, b, half, body), H.two(plan, x, a, b, half, body), half, body, tall)

def Hits(+plan: P.Plan, +s: P.Spot, +ahead: P.Side, +blocks: List<&2, D.Block>, +half: Nat, +body: Nat, +tall: Nat) -> Data:
  +x = M.along_x(ahead)
  +a = K.count(s, ahead)
  +b = K.line_of(s, ahead)
  F.Some(Nat, g => F.Some(Bool, long => F.Both(F.Le(S.last(long, g), Nat.add(half, half)), F.No(H.asked(blocks, plan, x, a, b, half, body, tall, long, g)))))

# A sweep passes, or one of its moves hits a block.
def or_hits.on(+plan: P.Plan, +s: P.Spot, +ahead: P.Side, +blocks: List<&2, D.Block>, +half: Nat, +body: Nat, +tall: Nat, +fits: F.Le(1n+body, half),
    hits: S.Hits(Nat.add(half, half), blocks, V.tile_spot(M.along_x(ahead), False{}, K.count(s, ahead), K.line_of(s, ahead)), M.along_x(ahead), H.one(plan, M.along_x(ahead), K.count(s, ahead), K.line_of(s, ahead), half, body), H.two(plan, M.along_x(ahead), K.count(s, ahead), K.line_of(s, ahead), half, body), half, body, tall)) ->
    Hits(plan, s, ahead, blocks, half, body, tall):
  (+g, (+long, (+on, no))) = hits
  (g, (long, (on, %H.step_is(blocks, plan, M.along_x(ahead), K.count(s, ahead), K.line_of(s, ahead), half, body, tall, long, g, fits, on) : F.No(_)
    no)))

def passes(+plan: P.Plan, +s: P.Spot, +ahead: P.Side, +blocks: List<&2, D.Block>, +half: Nat, +body: Nat, +tall: Nat, +fits: F.Le(1n+body, half), never: Hits(plan, s, ahead, blocks, half, body, tall) -> Empty) -> Swept(plan, s, ahead, blocks, half, body, tall):
  +x = M.along_x(ahead)
  +a = K.count(s, ahead)
  +b = K.line_of(s, ahead)
  +start = V.tile_spot(x, False{}, a, b)
  +one = H.one(plan, x, a, b, half, body)
  +two = H.two(plan, x, a, b, half, body)
  +all = D.sweep(Nat.add(half, half), blocks, start, x, one, two, half, body, tall)
  S.swept.or(all, F.either(all), no => never(or_hits.on(plan, s, ahead, blocks, half, body, tall, fits, S.hits(Nat.add(half, half), blocks, start, x, one, two, half, body, tall, no))))

# A door that isn't on the way is never hit.
def off_hit(+plan: P.Plan, +s: P.Spot, +ahead: P.Side, +half: Nat, +body: Nat, +wide: Nat, +thick: Nat, +tall: Nat, +at: P.Spot, +side: P.Side, +room: Nat, +top: Nat, +joined: Nat, +space: F.Le(Nat.add(body, thick), half), +inside: F.Yes(P.inside(s, ahead)),
    +off: F.No(Z.on_way(W.Door{at, side, room, top}, s, ahead)), hits: Hits(plan, s, ahead, R.frame(M.along_x(side), D.corner(at, side, Nat.add(half, half)), half, wide, thick, P.height(plan, at), joined, room, top), half, body, tall)) -> Empty:
  (+g, (+long, (+on, +no))) = hits
  +x = M.along_x(ahead)
  +a = K.count(s, ahead)
  +b = K.line_of(s, ahead)
  +y = H.early(plan, x, a, b, half, body, long, g)
  +z = H.late(plan, x, a, b, half, body, long, g)
  B.clash(Z.on_way(W.Door{at, side, room, top}, s, ahead),
    on_way(s, ahead, at, side, room, top, F.true(P.inside(s, ahead), inside),
      R.hit_on(x, a, b, at, side, half, body, wide, thick, P.height(plan, at), joined, room, top, g, S.last(long, g), Nat.min(y, z), Nat.add(Nat.max(y, z), tall), space, on, no)), off)
