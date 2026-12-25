import Base
import ./map.bend as P
import ../highest-support-162/subject.bend as S

# How the game turns a painted map into the height of the body and a verdict on each way,
# step by step. In the Rust code, src/navigation.rs finds the links,
# src/navigation/grade.rs infers the ramps, and src/navigation/profile.rs does the rest.

# ---------------- Links and ramps ----------------

# The player can try to walk from this tile to the next one on this side.
def link(+plan: P.Plan, +s: P.Spot, +side: P.Side) -> Bool:
  P.Plan{_, _, reach, _} = plan
  +h = P.height(plan, s)
  +k = P.height(plan, P.next(s, side))
  P.painted(plan, s) && P.inside(s, side) && P.painted(plan, P.next(s, side))
    && Nat.is_le(Nat.max(Nat.sub(h, k), Nat.sub(k, h)), reach) && Bool.not(P.walled(plan, s, side))

# A ramp starts on tile `low` and goes up to the next tile on the side `up`.
type Ramp is Data:
  Ramp{low: P.Spot, up: P.Side}

def rising.add(+plan: P.Plan, +s: P.Spot, +side: P.Side, +rest: List<&2, Ramp>) -> List<&2, Ramp>:
  Bool.pick(List<&2, Ramp>,
    link(plan, s, side) && Nat.is_lt(P.height(plan, s), P.height(plan, P.next(s, side))),
    Ramp{s, side} <> rest, rest)

# The ways up from a tile, each as the ramp it would be.
def rising(+plan: P.Plan, +s: P.Spot) -> List<&2, Ramp>:
  rising.add(plan, s, P.East{}, rising.add(plan, s, P.South{},
    rising.add(plan, s, P.West{}, rising.add(plan, s, P.North{}, Nil{}))))

def infer.one(+plan: P.Plan, ways: List<&2, Ramp>) -> List<&2, Ramp>:
  P.Plan{_, _, _, steep} = plan
  match ways:
    case Con{Ramp{+s, +up}, Nil{}}:
      Bool.pick(List<&2, Ramp>,
        Nat.is_le(Nat.sub(P.height(plan, P.next(s, up)), P.height(plan, s)), steep), [Ramp{s, up}], Nil{})
    case _:
      Nil{}

# Every tile with Smooth uphill gets a ramp if it has one way up that isn't too steep.
def infer(+plan: P.Plan, tiles: List<&2, P.Tile>) -> List<&2, Ramp>:
  match tiles:
    case Nil{}:
      Nil{}
    case Con{P.Tile{+s, _, _}, rest}:
      List.append(&2, Ramp,
        Bool.pick(List<&2, Ramp>, P.smooth(plan, s), infer.one(plan, rising(plan, s)), Nil{}),
        infer(plan, rest))

def along_x(side: P.Side) -> Bool:
  match side:
    case P.East{}:
      True{}
    case P.West{}:
      True{}
    case _:
      False{}

def same(a: Bool, b: Bool) -> Bool:
  Bool.not(Bool.xor(a, b))

# Some ramp along x, or else along z, starts or ends on this tile.
def meets(ramps: List<&2, Ramp>, +s: P.Spot, +x_axis: Bool) -> Bool:
  match ramps:
    case Nil{}:
      False{}
    case Con{Ramp{+low, +up}, rest}:
      (same(along_x(up), x_axis) && (P.same_spot(low, s) || P.same_spot(P.next(low, up), s)))
        || meets(rest, s, x_axis)

def junction(+ramps: List<&2, Ramp>, +s: P.Spot) -> Bool:
  meets(ramps, s, True{}) && meets(ramps, s, False{})

# Drops every ramp that has a junction at one of its ends.
def remove_junctions(+all: List<&2, Ramp>, ramps: List<&2, Ramp>) -> List<&2, Ramp>:
  match ramps:
    case Nil{}:
      Nil{}
    case Con{Ramp{+low, +up}, rest}:
      +kept = remove_junctions(all, rest)
      Bool.pick(List<&2, Ramp>, junction(all, low) || junction(all, P.next(low, up)),
        kept, Ramp{low, up} <> kept)

def ramps(+plan: P.Plan) -> List<&2, Ramp>:
  P.Plan{tiles, _, _, _} = plan
  +all = infer(plan, tiles)
  remove_junctions(all, all)

# ---------------- The floor of one tile, as straight pieces ----------------

# A tile with a ramp slopes along one axis. `back` and `front` are the heights it heads for at
# the centers of the tiles before it (west or north) and after it (east or south).
type Profile is Data:
  Profile{x_axis: Bool, back: Nat, front: Nat}

def same_side(a: P.Side, b: P.Side) -> Bool:
  match a b:
    case P.East{} P.East{}:
      True{}
    case P.South{} P.South{}:
      True{}
    case P.West{} P.West{}:
      True{}
    case P.North{} P.North{}:
      True{}
    case _ _:
      False{}

# The height at the other end of the ramp on this side, or this tile's own without one.
def heads(+plan: P.Plan, ramps: List<&2, Ramp>, +s: P.Spot, +side: P.Side) -> Nat:
  match ramps:
    case Nil{}:
      P.height(plan, s)
    case Con{Ramp{+low, +up}, rest}:
      Bool.pick(Nat, P.same_spot(low, s) && same_side(up, side), P.height(plan, P.next(low, up)),
        Bool.pick(Nat, P.same_spot(P.next(low, up), s) && same_side(P.opposite(up), side), P.height(plan, low),
          heads(plan, rest, s, side)))

def profile(+plan: P.Plan, +ramps: List<&2, Ramp>, +s: P.Spot) -> Maybe<&2, Profile>:
  Bool.pick(Maybe<&2, Profile>, meets(ramps, s, True{}),
    Some{Profile{True{}, heads(plan, ramps, s, P.West{}), heads(plan, ramps, s, P.East{})}},
    Bool.pick(Maybe<&2, Profile>, meets(ramps, s, False{}),
      Some{Profile{False{}, heads(plan, ramps, s, P.North{}), heads(plan, ramps, s, P.South{})}},
      None{}))

# From here on, heights are times a whole tile, `half + half`.

# How far a ramp lifts a body that is centered on its tile.
def raise(+h: Nat, back: Nat, front: Nat, body: Nat) -> Nat:
  Nat.mul(body, Nat.max(Nat.sub(back, h), Nat.sub(front, h)))

def level(+half: Nat, +h: Nat) -> Nat:
  Nat.mul(h, Nat.add(half, half))

# The tile's back half, from its edge at `start` to its center.
def back_half(+start: Nat, +half: Nat, +h: Nat, +back: Nat) -> S.Patch:
  Bool.pick(S.Patch, Nat.is_le(back, h),
    S.Rising{start, half, Nat.mul(Nat.add(h, back), half), Nat.sub(h, back)},
    S.Falling{start, half, level(half, h), Nat.sub(back, h)})

# The tile's front half, from its center to its other edge.
def front_half(+start: Nat, +half: Nat, +h: Nat, +front: Nat) -> S.Patch:
  Bool.pick(S.Patch, Nat.is_le(h, front),
    S.Rising{Nat.add(start, half), half, level(half, h), Nat.sub(front, h)},
    S.Falling{Nat.add(start, half), half, Nat.mul(Nat.add(h, front), half), Nat.sub(h, front)})

# A ramp along the walk gives two sloped halves. A ramp across the walk raises the whole
# tile, because the body always covers the same part of it.
def pieces(shape: Maybe<&2, Profile>, +x_axis: Bool, +start: Nat, +half: Nat, +body: Nat, +h: Nat) -> List<&2, S.Patch>:
  match shape:
    case None{}:
      [S.Rising{start, Nat.add(half, half), level(half, h), 0n}]
    case Some{Profile{axis, +back, +front}}:
      Bool.pick(List<&2, S.Patch>, same(axis, x_axis),
        [back_half(start, half, h, back), front_half(start, half, h, front)],
        [S.Rising{start, Nat.add(half, half), Nat.add(level(half, h), raise(h, back, front, body)), 0n}])

def tile(+plan: P.Plan, +ramps: List<&2, Ramp>, +s: P.Spot, x_axis: Bool, start: Nat, half: Nat, body: Nat) -> List<&2, S.Patch>:
  pieces(profile(plan, ramps, s), x_axis, start, half, body, P.height(plan, s))

# ---------------- Two tiles in a row ----------------

# A way west or north is worked out from its other end, as a way east or south.
def forward(side: P.Side) -> Bool:
  match side:
    case P.East{}:
      True{}
    case P.South{}:
      True{}
    case _:
      False{}

def first(+plan: P.Plan, +ramps: List<&2, Ramp>, +s: P.Spot, +ahead: P.Side, +half: Nat, body: Nat) -> List<&2, S.Patch>:
  tile(plan, ramps, Bool.pick(P.Spot, forward(ahead), s, P.next(s, ahead)), along_x(ahead), 0n, half, body)

def second(+plan: P.Plan, +ramps: List<&2, Ramp>, +s: P.Spot, +ahead: P.Side, +half: Nat, body: Nat) -> List<&2, S.Patch>:
  tile(plan, ramps, Bool.pick(P.Spot, forward(ahead), P.next(s, ahead), s), along_x(ahead),
    Nat.add(half, half), half, body)

# The height of a body that is `at` steps past the center of the first tile (HS1's model).
def base(floors: List<&2, S.Patch>, +half: Nat, +body: Nat, at: Nat) -> Maybe<&2, Nat>:
  S.body_base(floors, Nat.sub(Nat.add(half, at), body), Nat.add(body, body))

# The height changes at once by more than the limit, up or down.
def too_high(old: Maybe<&2, Nat>, new: Maybe<&2, Nat>, limit: Nat) -> Bool:
  match old new:
    case Some{+a} Some{+b}:
      Nat.is_lt(limit, Nat.max(Nat.sub(a, b), Nat.sub(b, a)))
    case _ _:
      False{}

# That can happen where the body comes to the second tile, and where it leaves the first.
def jumps(+one: List<&2, S.Patch>, +two: List<&2, S.Patch>, +half: Nat, +body: Nat, +limit: Nat) -> Bool:
  +both = List.append(&2, S.Patch, one, two)
  +comes = Nat.sub(half, body)
  +leaves = Nat.add(half, body)
  too_high(base(one, half, body, comes), base(both, half, body, comes), limit)
    || too_high(base(both, half, body, leaves), base(two, half, body, leaves), limit)

# ---------------- The answers ----------------

def standing(shape: Maybe<&2, Profile>, +half: Nat, +body: Nat, +h: Nat) -> Nat:
  match shape:
    case None{}:
      level(half, h)
    case Some{Profile{_, back, front}}:
      Nat.add(level(half, h), raise(h, back, front, body))

def player.on(+plan: P.Plan, +ramps: List<&2, Ramp>, +s: P.Spot, place: P.Place, +half: Nat, +body: Nat) -> Maybe<&2, Nat>:
  match place:
    case P.Standing{}:
      Bool.pick(Maybe<&2, Nat>, P.painted(plan, s),
        Some{standing(profile(plan, ramps, s), half, body, P.height(plan, s))}, None{})
    case P.Walking{+ahead, +gone}:
      +tile = Nat.add(half, half)
      Bool.pick(Maybe<&2, Nat>, link(plan, s, ahead) && Nat.is_le(gone, tile),
        base(List.append(&2, S.Patch, first(plan, ramps, s, ahead, half, body), second(plan, ramps, s, ahead, half, body)),
          half, body, Bool.pick(Nat, forward(ahead), gone, Nat.sub(tile, gone))),
        None{})

def blocked.on(+plan: P.Plan, +ramps: List<&2, Ramp>, +s: P.Spot, +ahead: P.Side, +half: Nat, +body: Nat, step: Nat) -> Bool:
  link(plan, s, ahead)
    && (Maybe.is_some(&2, Profile, profile(plan, ramps, s))
      || Maybe.is_some(&2, Profile, profile(plan, ramps, P.next(s, ahead))))
    && jumps(first(plan, ramps, s, ahead, half, body), second(plan, ramps, s, ahead, half, body),
      half, body, Nat.mul(step, Nat.add(half, half)))

# How high the player stands, or None when the player can't be there.
def player(+plan: P.Plan, +s: P.Spot, place: P.Place, +half: Nat, +body: Nat) -> Maybe<&2, Nat>:
  player.on(plan, ramps(plan), s, place, half, body)

# Whether a step blocks the way from this tile to the next one on this side.
def blocked(+plan: P.Plan, +s: P.Spot, +ahead: P.Side, +half: Nat, +body: Nat, step: Nat) -> Bool:
  blocked.on(plan, ramps(plan), s, ahead, half, body, step)
