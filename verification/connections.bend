import Base

# Reference model for headings, elevation matching and directed connections (#51).
# Not owner-signed; candidate laws over it are in connection_laws_candidate.bend.

# Pos{n} is n and Neg{n} is -(n + 1), so every integer has one form.
type Int is Data:
  Pos{n: Nat}
  Neg{n: Nat}

def Int.succ(a: Int) -> Int:
  match a:
    case Pos{n}:
      Pos{1n+n}
    case Neg{0n}:
      Pos{0n}
    case Neg{1n+n}:
      Neg{n}

def Int.pred(a: Int) -> Int:
  match a:
    case Pos{0n}:
      Neg{0n}
    case Pos{1n+n}:
      Pos{n}
    case Neg{n}:
      Neg{1n+n}

def gap(+a: Nat, +b: Nat) -> Nat:
  Nat.add(Nat.sub(a, b), Nat.sub(b, a))

# |a - b|.
def dist(a: Int, b: Int) -> Nat:
  match a b:
    case Pos{m} Pos{n}:
      gap(m, n)
    case Neg{m} Neg{n}:
      gap(m, n)
    case Pos{m} Neg{n}:
      1n+Nat.add(m, n)
    case Neg{m} Pos{n}:
      1n+Nat.add(m, n)

def Int.same(a: Int, b: Int) -> Bool:
  Nat.is_eq(dist(a, b), 0n)

# Headings
# --------

# A heading is clockwise from north in 1/32 turns; only 0..31 are headings.
def heading_ok(h: Nat) -> Bool:
  Nat.is_lt(h, 32n)

def turn(h: Nat, t: Int) -> Nat:
  match t:
    case Pos{n}:
      Nat.mod(Nat.add(h, n), 32n)
    case Neg{n}:
      Nat.mod(Nat.add(h, Nat.sub(32n, Nat.mod(1n+n, 32n))), 32n)

# The shorter way round between two headings.
def arc(+a: Nat, +b: Nat) -> Nat:
  Nat.min(gap(a, b), Nat.sub(32n, gap(a, b)))

def member(xs: List<&2, Nat>, +y: Nat) -> Bool:
  match xs:
    case Nil{}:
      False{}
    case Con{h, t}:
      Bool.or(Nat.is_eq(h, y), member(t, y))

def keep(-A: Data, ok: Bool, h: A, r: List<&2, A>) -> List<&2, A>:
  match ok:
    case False{}:
      r
    case True{}:
      h <> r

# The exits within max of the requested heading.
def near(xs: List<&2, Nat>, +req: Nat, +max: Nat) -> List<&2, Nat>:
  match xs:
    case Nil{}:
      Nil{}
    case Con{+h, t}:
      keep(Nat, Nat.is_le(arc(h, req), max), h, near(t, req, max))

def all_same(xs: List<&2, Nat>, +y: Nat) -> Bool:
  match xs:
    case Nil{}:
      True{}
    case Con{h, t}:
      Bool.and(Nat.is_eq(h, y), all_same(t, y))

def only.pick(h: Nat, ok: Bool) -> Maybe<&2, Nat>:
  match ok:
    case True{}:
      Some{h}
    case False{}:
      None{}

# The one heading xs holds, however often; None when it holds none or several.
def only(xs: List<&2, Nat>) -> Maybe<&2, Nat>:
  match xs:
    case Nil{}:
      None{}
    case Con{+h, t}:
      only.pick(h, all_same(t, h))

def choose.pick(+exits: List<&2, Nat>, +req: Nat, +max: Nat, hit: Bool) -> Maybe<&2, Nat>:
  match hit:
    case True{}:
      Some{req}
    case False{}:
      only(near(exits, req, max))

# The requested heading when it is an exit, otherwise the only exit within max of it.
def choose(+exits: List<&2, Nat>, +req: Nat, +max: Nat) -> Maybe<&2, Nat>:
  choose.pick(exits, req, max, member(exits, req))

type HeadingRequest is Data:
  HeadingRequest{requested: Nat, chosen: Maybe<&2, Nat>}

def all_headings(xs: List<&2, Nat>) -> Bool:
  match xs:
    case Nil{}:
      True{}
    case Con{h, t}:
      Bool.and(heading_ok(h), all_headings(t))

def request_heading.check(+h: Nat, t: Int, +max: Nat, +exits: List<&2, Nat>, ok: Bool) -> Maybe<&2, HeadingRequest>:
  match ok:
    case False{}:
      None{}
    case True{}:
      +req = turn(h, t)
      Some{HeadingRequest{req, choose(exits, req, max)}}

def request_heading(+h: Nat, t: Int, +max: Nat, +exits: List<&2, Nat>) -> Maybe<&2, HeadingRequest>:
  request_heading.check(h, t, max, exits, Bool.and(heading_ok(h), all_headings(exits)))

# Maps
# ----

type Side is Data:
  North{}
  East{}
  South{}
  West{}

type Face is Data:
  Wall{}
  Door{}
  Opening{}

type Travel is Data:
  Walk{}
  Through{}
  Portal{}

type Crossing is Data:
  OnFoot{}
  ViaDoor{id: Nat}
  ViaPortal{}

type Floor is Data:
  Floor{id: Nat, x: Int, z: Int, level: Int}

type Boundary is Data:
  Boundary{node: Nat, side: Side, face: Face}

type Jump is Data:
  Jump{src: Nat, dst: Nat}

type Plan is Data:
  Plan{reach: Nat, floors: List<&2, Floor>, boundaries: List<&2, Boundary>, jumps: List<&2, Jump>}

type Link is Data:
  Link{src: Nat, dst: Nat, travel: Travel}

type Connection is Data:
  Connection{src: Nat, dst: Nat, crossing: Crossing}

# An edge is named by its north-west end, its level and whether it runs north-south.
type Edge is Data:
  Edge{x: Int, z: Int, level: Int, upright: Bool}

def edge(f: Floor, s: Side) -> Edge:
  match f s:
    case Floor{_, x, z, l} North{}:
      Edge{x, z, l, False{}}
    case Floor{_, x, z, l} South{}:
      Edge{x, Int.succ(z), l, False{}}
    case Floor{_, x, z, l} West{}:
      Edge{x, z, l, True{}}
    case Floor{_, x, z, l} East{}:
      Edge{Int.succ(x), z, l, True{}}

def opposite(s: Side) -> Side:
  match s:
    case North{}:
      South{}
    case East{}:
      West{}
    case South{}:
      North{}
    case West{}:
      East{}

def Bool.same(a: Bool, b: Bool) -> Bool:
  match a b:
    case True{} True{}:
      True{}
    case False{} False{}:
      True{}
    case _ _:
      False{}

def edge_same(a: Edge, b: Edge) -> Bool:
  match a b:
    case Edge{x, z, l, u} Edge{x2, z2, l2, u2}:
      Bool.and(Bool.and(Int.same(x, x2), Int.same(z, z2)), Bool.and(Int.same(l, l2), Bool.same(u, u2)))

def Floor.id(f: Floor) -> Nat:
  match f:
    case Floor{id, _, _, _}:
      id

def floor_at.pick(f: Floor, hit: Bool, rest: Maybe<&2, Floor>) -> Maybe<&2, Floor>:
  match hit:
    case True{}:
      Some{f}
    case False{}:
      rest

def floor_at(fs: List<&2, Floor>, +id: Nat) -> Maybe<&2, Floor>:
  match fs:
    case Nil{}:
      None{}
    case Con{+f, t}:
      floor_at.pick(f, Nat.is_eq(Floor.id(f), id), floor_at(t, id))

def side_to.pick(sx: Bool, sz: Bool, e: Bool, w: Bool, s: Bool, n: Bool) -> Maybe<&2, Side>:
  match sx sz e w s n:
    case True{} _ _ _ True{} _:
      Some{South{}}
    case True{} _ _ _ _ True{}:
      Some{North{}}
    case _ True{} True{} _ _ _:
      Some{East{}}
    case _ True{} _ True{} _ _:
      Some{West{}}
    case _ _ _ _ _ _:
      None{}

# The side of a on which b's column lies, if the columns are cardinal neighbours.
def side_to(a: Floor, b: Floor) -> Maybe<&2, Side>:
  match a b:
    case Floor{_, +x, +z, _} Floor{_, +x2, +z2, _}:
      side_to.pick(Int.same(x, x2), Int.same(z, z2), Int.same(Int.succ(x), x2),
        Int.same(Int.pred(x), x2), Int.same(Int.succ(z), z2), Int.same(Int.pred(z), z2))

def Floor.level(f: Floor) -> Int:
  match f:
    case Floor{_, _, _, l}:
      l

# Elevation matching: two levels match when they differ by at most the reach.
def matches(+reach: Nat, a: Int, b: Int) -> Bool:
  Nat.is_le(dist(a, b), reach)

def Plan.floors(m: Plan) -> List<&2, Floor>:
  match m:
    case Plan{_, fs, _, _}:
      fs

def Plan.boundaries(m: Plan) -> List<&2, Boundary>:
  match m:
    case Plan{_, _, bs, _}:
      bs

def Plan.reach(m: Plan) -> Nat:
  match m:
    case Plan{r, _, _, _}:
      r

def face_on.at(f: Maybe<&2, Floor>, s: Side, e: Edge) -> Bool:
  match f:
    case None{}:
      False{}
    case Some{g}:
      edge_same(edge(g, s), e)

def face_on.hit(+m: Plan, +n: Nat, s: Side, +e: Edge) -> Bool:
  face_on.at(floor_at(Plan.floors(m), n), s, e)

type PlacedFace is Data:
  PlacedFace{face: Face, id: Nat}

def face_on.pick(f: PlacedFace, hit: Bool, rest: Maybe<&2, PlacedFace>) -> Maybe<&2, PlacedFace>:
  match hit:
    case True{}:
      Some{f}
    case False{}:
      rest

def face_on.numbered(+m: Plan, bs: List<&2, Boundary>, +e: Edge, +id: Nat) -> Maybe<&2, PlacedFace>:
  match bs:
    case Nil{}:
      None{}
    case Con{Boundary{n, s, f}, t}:
      face_on.pick(PlacedFace{f, id}, face_on.hit(m, n, s, e), face_on.numbered(m, t, e, 1n+id))

def face_kind(f: Maybe<&2, PlacedFace>) -> Maybe<&2, Face>:
  match f:
    case None{}:
      None{}
    case Some{PlacedFace{f, _}}:
      Some{f}

def face_on(m: Plan, bs: List<&2, Boundary>, e: Edge) -> Maybe<&2, Face>:
  face_kind(face_on.numbered(m, bs, e, 1n))

def is_wall(f: Maybe<&2, Face>) -> Bool:
  match f:
    case Some{Wall{}}:
      True{}
    case _:
      False{}

def is_door(f: Maybe<&2, Face>) -> Bool:
  match f:
    case Some{Door{}}:
      True{}
    case _:
      False{}

def Int.is_le(a: Int, b: Int) -> Bool:
  match a b:
    case Pos{m} Pos{n}:
      Nat.is_le(m, n)
    case Neg{m} Neg{n}:
      Nat.is_le(n, m)
    case Neg{_} Pos{_}:
      True{}
    case Pos{_} Neg{_}:
      False{}

def crossing.pick(wall: Bool, lower: Maybe<&2, PlacedFace>, upper: Maybe<&2, PlacedFace>) -> Maybe<&2, Crossing>:
  match wall lower upper:
    case True{} _ _:
      None{}
    case False{} Some{PlacedFace{Door{}, id}} _:
      Some{ViaDoor{id}}
    case False{} _ Some{PlacedFace{Door{}, id}}:
      Some{ViaDoor{id}}
    case False{} _ _:
      Some{OnFoot{}}

def crossing.ordered(+lower: Maybe<&2, PlacedFace>, +upper: Maybe<&2, PlacedFace>) -> Maybe<&2, Crossing>:
  crossing.pick(Bool.or(is_wall(face_kind(lower)), is_wall(face_kind(upper))), lower, upper)

def crossing.faces(a: Maybe<&2, PlacedFace>, b: Maybe<&2, PlacedFace>, a_lower: Bool) -> Maybe<&2, Crossing>:
  match a_lower:
    case True{}:
      crossing.ordered(a, b)
    case False{}:
      crossing.ordered(b, a)

def crossing.side(+m: Plan, +a: Floor, +b: Floor, s: Maybe<&2, Side>, ok: Bool) -> Maybe<&2, Crossing>:
  match s ok:
    case Some{+s} True{}:
      crossing.faces(face_on.numbered(m, Plan.boundaries(m), edge(a, s), 1n),
        face_on.numbered(m, Plan.boundaries(m), edge(b, opposite(s)), 1n), Int.is_le(Floor.level(a), Floor.level(b)))
    case _ _:
      None{}

def crossing(+m: Plan, +a: Floor, +b: Floor) -> Maybe<&2, Crossing>:
  crossing.side(m, a, b, side_to(a, b), matches(Plan.reach(m), Floor.level(a), Floor.level(b)))

def travel_kind(c: Crossing) -> Travel:
  match c:
    case OnFoot{}:
      Walk{}
    case ViaDoor{_}:
      Through{}
    case ViaPortal{}:
      Portal{}

def step.kind(c: Maybe<&2, Crossing>) -> Maybe<&2, Travel>:
  match c:
    case None{}:
      None{}
    case Some{t}:
      Some{travel_kind(t)}

def step(m: Plan, a: Floor, b: Floor) -> Maybe<&2, Travel>:
  step.kind(crossing(m, a, b))

def put_step(a: Floor, b: Floor, t: Maybe<&2, Crossing>, r: List<&2, Connection>) -> List<&2, Connection>:
  match t:
    case None{}:
      r
    case Some{t}:
      Connection{Floor.id(a), Floor.id(b), t} <> r

def steps_from(+m: Plan, +a: Floor, bs: List<&2, Floor>) -> List<&2, Connection>:
  match bs:
    case Nil{}:
      Nil{}
    case Con{+b, t}:
      put_step(a, b, crossing(m, a, b), steps_from(m, a, t))

def steps(+m: Plan, as: List<&2, Floor>) -> List<&2, Connection>:
  match as:
    case Nil{}:
      Nil{}
    case Con{+a, t}:
      List.append(&2, Connection, steps_from(m, a, Plan.floors(m)), steps(m, t))

def jumps(js: List<&2, Jump>) -> List<&2, Connection>:
  match js:
    case Nil{}:
      Nil{}
    case Con{Jump{s, d}, t}:
      Connection{s, d, ViaPortal{}} <> jumps(t)

def connections(+m: Plan) -> List<&2, Connection>:
  match m:
    case Plan{_, fs, _, js}:
      List.append(&2, Connection, steps(m, fs), jumps(js))

def links(ls: List<&2, Connection>) -> List<&2, Link>:
  match ls:
    case Nil{}:
      Nil{}
    case Con{Connection{src, dst, c}, t}:
      Link{src, dst, travel_kind(c)} <> links(t)

def connect(m: Plan) -> List<&2, Link>:
  links(connections(m))

# Validity
# --------

def has_id(fs: List<&2, Floor>, +id: Nat) -> Bool:
  match fs:
    case Nil{}:
      False{}
    case Con{f, t}:
      Bool.or(Nat.is_eq(Floor.id(f), id), has_id(t, id))

def same_cell(a: Floor, b: Floor) -> Bool:
  match a b:
    case Floor{_, x, z, l} Floor{_, x2, z2, l2}:
      Bool.and(Int.same(x, x2), Bool.and(Int.same(z, z2), Int.same(l, l2)))

def clear_of(+a: Floor, fs: List<&2, Floor>) -> Bool:
  match fs:
    case Nil{}:
      True{}
    case Con{+f, t}:
      Bool.and(Bool.and(Bool.not(Nat.is_eq(Floor.id(a), Floor.id(f))), Bool.not(same_cell(a, f))),
        clear_of(a, t))

# No two floors share an ID or a cell.
def floors_ok(fs: List<&2, Floor>) -> Bool:
  match fs:
    case Nil{}:
      True{}
    case Con{+f, +t}:
      Bool.and(clear_of(f, t), floors_ok(t))

def boundary_edge.at(f: Maybe<&2, Floor>, s: Side) -> Maybe<&2, Edge>:
  match f:
    case None{}:
      None{}
    case Some{g}:
      Some{edge(g, s)}

def boundary_edge(+fs: List<&2, Floor>, b: Boundary) -> Maybe<&2, Edge>:
  match b:
    case Boundary{n, s, _}:
      boundary_edge.at(floor_at(fs, n), s)

def edge_free.one(e: Edge, o: Maybe<&2, Edge>) -> Bool:
  match o:
    case None{}:
      True{}
    case Some{d}:
      Bool.not(edge_same(e, d))

def edge_free(+e: Edge, +fs: List<&2, Floor>, bs: List<&2, Boundary>) -> Bool:
  match bs:
    case Nil{}:
      True{}
    case Con{b, t}:
      Bool.and(edge_free.one(e, boundary_edge(fs, b)), edge_free(e, fs, t))

def boundaries_ok.one(e: Maybe<&2, Edge>, +fs: List<&2, Floor>, bs: List<&2, Boundary>) -> Bool:
  match e:
    case None{}:
      False{}
    case Some{+d}:
      edge_free(d, fs, bs)

# Every boundary names a floor, and no two boundaries name the same edge.
def boundaries_ok(+fs: List<&2, Floor>, bs: List<&2, Boundary>) -> Bool:
  match bs:
    case Nil{}:
      True{}
    case Con{+b, +t}:
      Bool.and(boundaries_ok.one(boundary_edge(fs, b), fs, t), boundaries_ok(fs, t))

def jumps_ok(+fs: List<&2, Floor>, js: List<&2, Jump>) -> Bool:
  match js:
    case Nil{}:
      True{}
    case Con{Jump{s, d}, t}:
      Bool.and(Bool.and(has_id(fs, s), has_id(fs, d)), jumps_ok(fs, t))

def valid(m: Plan) -> Bool:
  match m:
    case Plan{_, +fs, bs, js}:
      Bool.and(floors_ok(fs), Bool.and(boundaries_ok(fs, bs), jumps_ok(fs, js)))
