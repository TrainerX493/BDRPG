import Base
import ./approved_contact/contact.bend as C

type Frame is Data:
  Frame{world: Nat, map: Nat, revision: Nat, snapshot: Nat}

type Floor is Data:
  Floor{id: Nat, x: Nat, y: Nat, z: Nat}

type Wall is Data:
  SouthWall{owner: Nat, tag: Nat, thickness: Nat, half: Nat, height: Nat}

type Scene is Data:
  Scene{frame: Frame, west: Floor, east: Floor, wall: Wall, cell: Nat, half_cell: Nat, radius: Nat, body_height: Nat}

type Key is Data:
  Neighbor{from: Nat, to: Nat}

type State is Data:
  State{frame: Frame, tile: Nat, foot: C.Point}

type Step is Data:
  Walk{key: Key, next: State}
  BlockedWalk{key: Key, hit: C.Answer, unchanged: State}
  NotOffered{unchanged: State}

type Standing is Data:
  UnsupportedPose{}
  Standable{}
  StandingBlocked{hit: C.Answer}

type Trace is Data:
  OutAndBack{outbound: Step, standing: Standing, inbound: Step}
  Halted{outbound: Step}

# The candidate exposes only the two written-scope parameter cases.
type Width is Data:
  W500{}
  W600{}

def fixture_dims(+half_thickness: Nat, snapshot: Nat) -> Scene:
  Scene{Frame{7n, 11n, 13n, snapshot},
    Floor{23n, 0n, 0n, 0n}, Floor{61n, 2000n, 0n, 0n},
    SouthWall{61n, 83n, Nat.add(half_thickness, half_thickness), half_thickness, 3000n},
    2000n, 1000n, 750n, 1800n}

def fixture(width: Width) -> Scene:
  match width:
    case W500{}: fixture_dims(250n, 17n)
    case W600{}: fixture_dims(300n, 19n)

def centre(f: Floor, +half: Nat) -> C.Point:
  Floor{_, x, y, z} = f
  C.Point{Nat.add(x, half), y, Nat.add(z, half)}

def body(radius: Nat, height: Nat) -> C.Body:
  C.Body{Nat.sub(radius, 1n), Nat.sub(height, 1n)}

# The long axis is exactly the owning floor edge; thickness is only orthogonal.
def solid(east: Floor, wall: Wall, +cell: Nat) -> C.Solid:
  Floor{_, x, y, z} = east
  SouthWall{_, tag, width, half, height} = wall
  C.Solid{tag, C.Point{x, y, Nat.sub(Nat.add(z, cell), half)},
    Nat.sub(cell, 1n), height, Nat.sub(width, 1n)}

def same_foot(a: C.Point, b: C.Point) -> Bool:
  C.Point{x, y, z} = a
  C.Point{u, v, w} = b
  Nat.is_eq(x, u) && Nat.is_eq(y, v) && Nat.is_eq(z, w)

def same_frame(a: Frame, b: Frame) -> Bool:
  Frame{w, m, r, s} = a
  Frame{x, n, t, u} = b
  Nat.is_eq(w, x) && Nat.is_eq(m, n) && Nat.is_eq(r, t) && Nat.is_eq(s, u)

def state(frame: Frame, f: Floor, half: Nat) -> State:
  Floor{id, +x, +y, +z} = f
  State{frame, id, centre(Floor{0n, x, y, z}, half)}

def first_state(s: Scene) -> State:
  Scene{frame, west, _, _, _, half, _, _} = s
  state(frame, west, half)

# Only a colevel west/east pair enters this bounded subject. The sole
# authored wall is on the east tile's south side, not on the shared face.
def linked(west: Floor, east: Floor, wall: Wall, cell: Nat) -> Bool:
  Floor{a, x, y, z} = west
  Floor{+b, u, v, w} = east
  SouthWall{owner, _, _, _, _} = wall
  Nat.is_eq(owner, b) && Bool.not(Nat.is_eq(a, b)) &&
    Nat.is_eq(Nat.add(x, cell), u) && Nat.is_eq(y, v) && Nat.is_eq(z, w)

def pair_key(a: Nat, b: Nat, key: Key) -> Bool:
  Neighbor{x, y} = key
  Nat.is_eq(a, x) && Nat.is_eq(b, y)

def id_of(f: Floor) -> Nat:
  Floor{id, _, _, _} = f
  id

def valid_origin(s: State, frame: Frame, +from: Floor, half: Nat) -> Bool:
  State{at, tile, foot} = s
  same_frame(at, frame) && Nat.is_eq(tile, id_of(from)) &&
    same_foot(foot, centre(from, half))

# With the linked equal-square pair above, the x-axis centre segment is
# supported iff the common square body fits the strip. This is not collision.
def supported(+radius: Nat, half: Nat, height: Nat) -> Bool:
  Nat.is_lt(0n, radius) && Nat.is_lt(radius, half) && Nat.is_lt(0n, height)

def projected_body(s: Scene) -> C.Body:
  Scene{_, _, _, _, _, _, radius, height} = s
  body(radius, height)

def projected_wall(s: Scene) -> C.Solid:
  Scene{_, _, e, wall, cell, _, _, _} = s
  solid(e, wall, cell)

def stationary_collision(+s: Scene, pose: State) -> C.Answer:
  State{_, _, foot} = pose
  C.first(projected_body(s), [projected_wall(s)], C.Stand{foot})

# Exact whole-square containment on the closed top, without saturated subtraction.
def axis_supported(+center: Nat, +low: Nat, +cell: Nat, +radius: Nat) -> Bool:
  Nat.is_le(Nat.add(low, radius), center) &&
    Nat.is_le(Nat.add(center, radius), Nat.add(low, cell))

# No Y comparison here: the top-support predicate owns foot-plane admission.
def same_horizontal(a: C.Point, b: C.Point) -> Bool:
  C.Point{x, _, z} = a
  C.Point{u, _, w} = b
  Nat.is_eq(x, u) && Nat.is_eq(z, w)

def stationary_anchor(s: State, frame: Frame, +f: Floor, half: Nat) -> Bool:
  State{at, tile, foot} = s
  same_frame(at, frame) && Nat.is_eq(tile, id_of(f)) &&
    same_horizontal(foot, centre(f, half))

def floor_top(f: Floor, foot: C.Point, +cell: Nat, +radius: Nat) -> Bool:
  Floor{_, x, y, z} = f
  C.Point{u, v, w} = foot
  Nat.is_eq(y, v) && axis_supported(u, x, cell, radius) &&
    axis_supported(w, z, cell, radius)

def stationary_on(+pose: State, +frame: Frame, +f: Floor, half: Nat, cell: Nat, radius: Nat) -> Bool:
  State{_, _, foot} = pose
  stationary_anchor(pose, frame, f, half) && floor_top(f, foot, cell, radius)

def stationary_selected(western: Bool, pose: State, frame: Frame, a: Floor, b: Floor, half: Nat, cell: Nat, radius: Nat) -> Bool:
  match western:
    case True{}: stationary_on(pose, frame, a, half, cell, radius)
    case False{}: stationary_on(pose, frame, b, half, cell, radius)

def stationary_supported(enabled: Bool, +pose: State, frame: Frame, +a: Floor, b: Floor, half: Nat, cell: Nat, radius: Nat) -> Bool:
  match enabled:
    case False{}: False{}
    case True{}:
      State{_, tile, _} = pose
      stationary_selected(Nat.is_eq(tile, id_of(a)), pose, frame, a, b, half, cell, radius)

def supported_stationary(s: Scene, pose: State) -> Bool:
  Scene{frame, a, b, _, +cell, +half, +radius, height} = s
  stationary_supported(supported(radius, half, height), pose, frame, a, b, half, cell, radius)

def standing_answer(hit: C.Answer) -> Standing:
  match hit:
    case C.Clear{}: Standable{}
    case C.Blocked{l, d, r, w}: StandingBlocked{C.Blocked{l, d, r, w}}

def stationary_when(enabled: Bool, s: Scene, pose: State) -> Standing:
  match enabled:
    case False{}: UnsupportedPose{}
    case True{}: standing_answer(stationary_collision(s, pose))

def stationary(+s: Scene, +pose: State) -> Standing:
  stationary_when(supported_stationary(s, pose), s, pose)

def x_of(p: C.Point) -> Nat:
  C.Point{x, _, _} = p
  x

def step_answer(hit: C.Answer, key: Key, at: State, next: State) -> Step:
  match hit:
    case C.Clear{}: Walk{key, next}
    case C.Blocked{l, d, r, w}: BlockedWalk{key, C.Blocked{l, d, r, w}, at}

def step_when(enabled: Bool, +s: Scene, +at: State, key: Key, +to: Floor) -> Step:
  match enabled:
    case False{}: NotOffered{at}
    case True{}:
      Scene{frame, _, _, _, _, +half, _, _} = s
      State{_, _, foot} = at
      x = x_of(centre(to, half))
      hit = C.first(projected_body(s), [projected_wall(s)], C.Route{foot, [C.X{x}]})
      step_answer(hit, key, at, state(frame, to, half))

def step_ready(+s: Scene, +at: State, key: Key, from: Floor, to: Floor) -> Step:
  Scene{frame, _, _, _, _, +half, radius, height} = s
  step_when(valid_origin(at, frame, from, half) && supported(radius, half, height), s, at, key, to)

def follow_key(out: Bool, ret: Bool, s: Scene, at: State, key: Key, a: Floor, b: Floor) -> Step:
  match out ret:
    case True{} _: step_ready(s, at, key, a, b)
    case False{} True{}: step_ready(s, at, key, b, a)
    case False{} False{}: NotOffered{at}

def follow_when(enabled: Bool, s: Scene, at: State, +key: Key, +a: Floor, +b: Floor) -> Step:
  match enabled:
    case False{}: NotOffered{at}
    case True{}:
      +i = id_of(a)
      +j = id_of(b)
      follow_key(pair_key(i, j, key), pair_key(j, i, key), s, at, key, a, b)

def follow(+s: Scene, at: State, key: Key) -> Step:
  Scene{_, +a, +b, wall, cell, _, _, _} = s
  follow_when(linked(a, b, wall, cell), s, at, key, a, b)

def resume(outbound: Step, +s: Scene, ret: Key) -> Trace:
  match outbound:
    case Walk{key, +committed}:
      OutAndBack{Walk{key, committed}, stationary(s, committed), follow(s, committed, ret)}
    case BlockedWalk{k, h, a}: Halted{BlockedWalk{k, h, a}}
    case NotOffered{a}: Halted{NotOffered{a}}

def run(+s: Scene) -> Trace:
  Scene{_, +a, +b, _, _, _, _, _} = s
  out = {Neighbor{id_of(a), id_of(b)} : Key}
  ret = {Neighbor{id_of(b), id_of(a)} : Key}
  resume(follow(s, first_state(s), out), s, ret)
