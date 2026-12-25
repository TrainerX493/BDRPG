import Base
import ../highest-support-162/subject.bend as S
import ../highest-support-162/order.bend as O
import ./map.bend as P
import ./subject.bend as M
import ./statements.bend as L
import ./numbers.bend as N
import ./logic.bend as B
import ./kept.bend as K
import ./raise.bend as R
import ./tile.bend as T
import ./shape.bend as C

# The model's pieces for a painted tile have the shape of that tile's painted floor.

# The floor of a tile as seen on a way along x or along z: `rx` when it has a ramp along x.
def view(rx: Bool, x_axis: Bool, h: Nat, west: Nat, east: Nat, north: Nat, south: Nat) -> T.Face:
  match rx x_axis:
    case True{} True{}:
      T.Face{True{}, h, west, east}
    case True{} False{}:
      T.Face{False{}, h, west, east}
    case False{} True{}:
      T.Face{False{}, h, north, south}
    case False{} False{}:
      T.Face{True{}, h, north, south}

def ramp_x(+plan: P.Plan, +s: P.Spot) -> Bool:
  L.ramp(plan, s, P.East{}) || L.ramp(plan, s, P.West{})

def ramp_z(+plan: P.Plan, +s: P.Spot) -> Bool:
  L.ramp(plan, s, P.South{}) || L.ramp(plan, s, P.North{})

def face(+plan: P.Plan, +s: P.Spot, x_axis: Bool) -> T.Face:
  view(ramp_x(plan, s), x_axis, P.height(plan, s), L.toward(plan, s, P.West{}), L.toward(plan, s, P.East{}),
    L.toward(plan, s, P.North{}), L.toward(plan, s, P.South{}))

# The place `u` along and `v` across is `p` from the west edge and `q` from the north edge.
def floor_view(rx: Bool, x_axis: Bool, +half: Nat, +h: Nat, +west: Nat, +east: Nat, +north: Nat, +south: Nat, +u: Nat, +v: Nat) ->
    {T.at(view(rx, x_axis, h, west, east, north, south), half, u, v) ==
      Bool.pick(Nat, rx, L.line(half, h, west, east, Bool.pick(Nat, x_axis, u, v)), L.line(half, h, north, south, Bool.pick(Nat, x_axis, v, u))) : Nat}:
  match rx x_axis:
    case True{} True{}:
      {==}
    case True{} False{}:
      {==}
    case False{} True{}:
      {==}
    case False{} False{}:
      {==}

def floor(+plan: P.Plan, +s: P.Spot, +x_axis: Bool, +half: Nat, +u: Nat, +v: Nat) ->
    {T.at(face(plan, s, x_axis), half, u, v) == L.floor(plan, s, half, Bool.pick(Nat, x_axis, u, v), Bool.pick(Nat, x_axis, v, u)) : Nat}:
  floor_view(ramp_x(plan, s), x_axis, half, P.height(plan, s), L.toward(plan, s, P.West{}), L.toward(plan, s, P.East{}),
    L.toward(plan, s, P.North{}), L.toward(plan, s, P.South{}), u, v)

# ---------------- The model's profile ----------------

def profile_of(rx: Bool, rz: Bool, west: Nat, east: Nat, north: Nat, south: Nat) -> Maybe<&2, M.Profile>:
  Bool.pick(Maybe<&2, M.Profile>, rx, Some{M.Profile{True{}, west, east}},
    Bool.pick(Maybe<&2, M.Profile>, rz, Some{M.Profile{False{}, north, south}}, None{}))

def painted_profile(+plan: P.Plan, +s: P.Spot) -> Maybe<&2, M.Profile>:
  profile_of(ramp_x(plan, s), ramp_z(plan, s), L.toward(plan, s, P.West{}), L.toward(plan, s, P.East{}),
    L.toward(plan, s, P.North{}), L.toward(plan, s, P.South{}))

def profile(+plan: P.Plan, +s: P.Spot) -> {M.profile(plan, M.ramps(plan), s) == painted_profile(plan, s) : Maybe<&2, M.Profile>}:
  +rs = M.ramps(plan)
  %K.meets_x(plan, s) : {M.profile(plan, rs, s) == profile_of(_, ramp_z(plan, s), L.toward(plan, s, P.West{}), L.toward(plan, s, P.East{}),
    L.toward(plan, s, P.North{}), L.toward(plan, s, P.South{})) : Maybe<&2, M.Profile>}
  %K.meets_z(plan, s) : {M.profile(plan, rs, s) == profile_of(M.meets(rs, s, True{}), _, L.toward(plan, s, P.West{}), L.toward(plan, s, P.East{}),
    L.toward(plan, s, P.North{}), L.toward(plan, s, P.South{})) : Maybe<&2, M.Profile>}
  %K.heads(plan, s, P.West{}) : {M.profile(plan, rs, s) == profile_of(M.meets(rs, s, True{}), M.meets(rs, s, False{}), _, L.toward(plan, s, P.East{}),
    L.toward(plan, s, P.North{}), L.toward(plan, s, P.South{})) : Maybe<&2, M.Profile>}
  %K.heads(plan, s, P.East{}) : {M.profile(plan, rs, s) == profile_of(M.meets(rs, s, True{}), M.meets(rs, s, False{}), M.heads(plan, rs, s, P.West{}), _,
    L.toward(plan, s, P.North{}), L.toward(plan, s, P.South{})) : Maybe<&2, M.Profile>}
  %K.heads(plan, s, P.North{}) : {M.profile(plan, rs, s) == profile_of(M.meets(rs, s, True{}), M.meets(rs, s, False{}), M.heads(plan, rs, s, P.West{}), M.heads(plan, rs, s, P.East{}),
    _, L.toward(plan, s, P.South{})) : Maybe<&2, M.Profile>}
  %K.heads(plan, s, P.South{}) : {M.profile(plan, rs, s) == profile_of(M.meets(rs, s, True{}), M.meets(rs, s, False{}), M.heads(plan, rs, s, P.West{}), M.heads(plan, rs, s, P.East{}),
    M.heads(plan, rs, s, P.North{}), _) : Maybe<&2, M.Profile>}
  {==}

# Without a ramp on this side the floor stays level.
def stays(+plan: P.Plan, +s: P.Spot, +side: P.Side, no: B.No(L.ramp(plan, s, side))) -> {L.toward(plan, s, side) == P.height(plan, s) : Nat}:
  %Equal.sym(Bool, L.ramp(plan, s, side), False{}, no) :
    {Bool.pick(Nat, _, P.height(plan, P.next(s, side)), P.height(plan, s)) == P.height(plan, s) : Nat}
  {==}

def LevelZ(-rz: Bool, -h: Nat, -north: Nat, -south: Nat) -> Type:
  B.No(rz) -> Pair({north == h : Nat}, {south == h : Nat})

def level_z.on(+plan: P.Plan, +s: P.Spot, no: Pair(B.No(L.ramp(plan, s, P.South{})), B.No(L.ramp(plan, s, P.North{})))) ->
    Pair({L.toward(plan, s, P.North{}) == P.height(plan, s) : Nat}, {L.toward(plan, s, P.South{}) == P.height(plan, s) : Nat}):
  (south, north) = no
  (stays(plan, s, P.North{}, north), stays(plan, s, P.South{}, south))

def level_z(+plan: P.Plan, +s: P.Spot) -> LevelZ(ramp_z(plan, s), P.height(plan, s), L.toward(plan, s, P.North{}), L.toward(plan, s, P.South{})):
  no => level_z.on(plan, s, K.neither(L.ramp(plan, s, P.South{}), L.ramp(plan, s, P.North{}), no))

# ---------------- The shape ----------------

def no_ramp(+start: Nat, +half: Nat, +body: Nat, +h: Nat, +along: Bool, -north: Nat, -south: Nat,
    level: Pair({north == h : Nat}, {south == h : Nat}), fits: L.AtMost(body, half)) ->
    T.Shape(T.Face{along, h, north, south}, C.flat(start, half, M.level(half, h)), start, half, body):
  (n, s) = level
  %Equal.sym(Nat, north, h, n) : T.Shape(T.Face{along, h, _, south}, C.flat(start, half, M.level(half, h)), start, half, body)
  %Equal.sym(Nat, south, h, s) : T.Shape(T.Face{along, h, h, _}, C.flat(start, half, M.level(half, h)), start, half, body)
  C.level(start, half, body, h, along, fits)

def shape.on(rx: Bool, rz: Bool, x_axis: Bool, +start: Nat, +half: Nat, +body: Nat, +h: Nat, +west: Nat, +east: Nat, +north: Nat, +south: Nat,
    level: LevelZ(rz, h, north, south), fits: L.AtMost(body, half)) ->
    T.Shape(view(rx, x_axis, h, west, east, north, south),
      M.pieces(profile_of(rx, rz, west, east, north, south), x_axis, start, half, body, h), start, half, body):
  match rx rz x_axis:
    case True{} _ True{}:
      C.along(start, half, body, h, west, east)
    case True{} _ False{}:
      C.across(start, half, body, h, west, east, N.two(Bool, Nat.is_le(body, half), True{}, fits))
    case False{} True{} True{}:
      C.across(start, half, body, h, north, south, N.two(Bool, Nat.is_le(body, half), True{}, fits))
    case False{} True{} False{}:
      C.along(start, half, body, h, north, south)
    case False{} False{} True{}:
      no_ramp(start, half, body, h, False{}, north, south, level({==}), fits)
    case False{} False{} False{}:
      no_ramp(start, half, body, h, True{}, north, south, level({==}), fits)

def shape(+plan: P.Plan, +s: P.Spot, +x_axis: Bool, +start: Nat, +half: Nat, +body: Nat, fits: L.AtMost(body, half)) ->
    T.Shape(face(plan, s, x_axis), M.tile(plan, M.ramps(plan), s, x_axis, start, half, body), start, half, body):
  %Equal.sym(Maybe<&2, M.Profile>, M.profile(plan, M.ramps(plan), s), painted_profile(plan, s), profile(plan, s)) :
    T.Shape(face(plan, s, x_axis), M.pieces(_, x_axis, start, half, body, P.height(plan, s)), start, half, body)
  shape.on(ramp_x(plan, s), ramp_z(plan, s), x_axis, start, half, body, P.height(plan, s), L.toward(plan, s, P.West{}), L.toward(plan, s, P.East{}),
    L.toward(plan, s, P.North{}), L.toward(plan, s, P.South{}), level_z(plan, s), fits)
