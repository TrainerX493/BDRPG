import Base
import ../portal-walk-162/model/prior_r3/port.bend as P
import ../portal-walk-162/model/domain.bend as D
import ../portal-walk-162/model/subject.bend as L
import ../portal-walk-162/model/authored_word_refinement.bend as A
import ../portal-walk-162/model/witnesses.bend as W
import ../wall-grazing-162/model/approved_contact/contact.bend as C
import ./fixture.bend as F

# EastEdge is the ordered logical edge (x,z) to (x,z+1) at level.
type EastEdge is Data:
  EastEdge{x: Nat, z: Nat, level: Nat}

type BoundaryId is Data:
  BoundaryId{bits: Word(64n)}

type Source is Data:
  FloorTop{tile: P.TileId}
  AuthoredWall{id: BoundaryId, owner: P.TileId, edge: EastEdge}

type Tagged is Data:
  Tagged{solid: C.Solid, source: Source}

type Prepared is Data:
  Prepared{snapshot: D.Snapshot, floors: List<&2, F.Cell>, dims: F.Dimensions,
    boxes: List<&2, Tagged>}

# D.Step knows only logical settlement. Here Landed before the sweep is
# provisional. A physical refusal must keep the actual input D.State.
type WalkObservation is Data:
  WalkClear{settled: D.Step, query: C.Query, clearance: C.Answer,
    arrival: C.Answer}
  WalkBlocked{selected: D.Selected, query: C.Query, first: C.Answer,
    source: Source, retained: D.State}
  LogicalRefusal{step: D.Step}
  ProjectionRefusal{retained: D.State}

type Observation is Data:
  Inadmissible{}
  Trace{portal: D.Step, before: C.Point, landing: C.Point,
    start_stand: C.Answer, landing_stand: C.Answer, body: C.Body,
    ordered_solids: List<&2, C.Solid>, walk: WalkObservation}

def floor_for_pw1(f: F.Cell) -> D.Floor:
  F.Cell{id, x, z, level} = f
  D.Floor{F.tile(id), P.Site{W.nonnegative_axis(x), W.nonnegative_axis(z)}, D.Level{level}}

def cells(s: F.Scene) -> List<&2, F.Cell>:
  F.Scene{a, b, c, _, _, _} = s
  [a, b, c]

def find_cell(fs: List<&2, F.Cell>, +id: P.TileId) -> Maybe<&2, F.Cell>:
  match fs:
    case Nil{}: None{}
    case Con{+f, rest}:
      Bool.pick(Maybe<&2, F.Cell>, P.same_tile(F.cell_id(f), id),
        Some{f}, find_cell(rest, id))

def east_edge(f: F.Cell) -> EastEdge:
  F.Cell{_, x, z, level} = f
  EastEdge{1n+x, z, level}

def same_edge(a: EastEdge, b: EastEdge) -> Bool:
  EastEdge{x, z, l} = a
  EastEdge{u, v, k} = b
  Nat.is_eq(x, u) && Nat.is_eq(z, v) && Nat.is_eq(l, k)

# These two authored cells must share exactly the eastward edge. No
# assumption about a compiled link or physical success enters this.
def east_pair(b: F.Cell, c: F.Cell) -> Bool:
  F.Cell{_, x, z, l} = b
  F.Cell{_, u, v, k} = c
  Nat.is_eq(1n+x, u) && Nat.is_eq(z, v) && Nat.is_eq(l, k)

def shared_edge(owner: F.Cell, west: F.Cell) -> D.SharedEdge:
  Bool.pick(D.SharedEdge, same_edge(east_edge(owner), east_edge(west)),
    D.Wall{}, D.NoBoundary{})

def logical(s: F.Scene, owner: F.Cell) -> D.Snapshot:
  F.Scene{a, +b, c, jump, _, _} = s
  D.AuthoredMap{floor_for_pw1(a), floor_for_pw1(b), floor_for_pw1(c),
    jump, shared_edge(owner, b)}

# Positive dimensions and a fitting, nonzero square body. In the only
# admitted eastward colevel pair, centre-to-centre support is the closed
# two-square strip: the radius fits each endpoint and the entire strip.
# This is not a proof of support on other authored geometries.
def fitting(d: F.Dimensions, w: F.EastWall) -> Bool:
  F.Dimensions{+half, pitch, +radius, height, wall_height} = d
  F.EastWall{_, _, +thick_half} = w
  Nat.is_lt(0n, half) && Nat.is_lt(0n, pitch) &&
    Nat.is_lt(0n, radius) && Nat.is_le(radius, half) &&
    Nat.is_lt(0n, height) && Nat.is_lt(0n, wall_height) &&
    Nat.is_lt(0n, thick_half) && Nat.is_le(thick_half, half)

def low(f: F.Cell, d: F.Dimensions) -> C.Point:
  F.Cell{_, x, z, level} = f
  F.Dimensions{half, pitch, _, _, _} = d
  +cell = Nat.double(half)
  C.Point{Nat.mul(x, cell), Nat.mul(level, pitch), Nat.mul(z, cell)}

def centre_from_low(d: F.Dimensions, p: C.Point) -> C.Point:
  F.Dimensions{+half, _, _, _, _} = d
  C.Point{x, y, z} = p
  C.Point{Nat.add(x, half), y, Nat.add(z, half)}

def centre(f: F.Cell, +d: F.Dimensions) -> C.Point:
  centre_from_low(d, low(f, d))

def body(d: F.Dimensions) -> C.Body:
  F.Dimensions{_, _, radius, height, _} = d
  C.Body{Nat.sub(radius, 1n), Nat.sub(height, 1n)}

# Flat slab top has zero y extent (allowed by the approved solid type).
# Tags are namespace-separated: even 2*Tile ID, odd 2*Boundary ID+1.
def slab(+f: F.Cell, +d: F.Dimensions) -> Tagged:
  F.Cell{+id, _, _, _} = f
  F.Dimensions{half, _, _, _, _} = d
  +span_pred = Nat.sub(Nat.double(half), 1n)
  Tagged{C.Solid{Nat.double(id), low(f, d), span_pred, 0n, span_pred},
    FloorTop{F.tile(id)}}

def east_wall_from_low(+owner: F.Cell, w: F.EastWall, +d: F.Dimensions,
    p: C.Point) -> Tagged:
  F.EastWall{+id, _, +half_thick} = w
  F.Dimensions{half, _, _, _, height} = d
  C.Point{x, y, z} = p
  +cell = Nat.double(half)
  Tagged{C.Solid{1n+Nat.double(id),
    C.Point{Nat.sub(Nat.add(x, cell), half_thick), y, z},
    Nat.sub(Nat.double(half_thick), 1n), height, Nat.sub(cell, 1n)},
    AuthoredWall{BoundaryId{W.bits64_small(id)}, F.cell_id(owner), east_edge(owner)}}

def east_wall(+owner: F.Cell, w: F.EastWall, +d: F.Dimensions) -> Tagged:
  east_wall_from_low(owner, w, d, low(owner, d))

def all_boxes(s: F.Scene, owner: F.Cell) -> List<&2, Tagged>:
  F.Scene{a, b, c, _, w, +d} = s
  [slab(a, d), slab(b, d), slab(c, d), east_wall(owner, w, d)]

def solids(bs: List<&2, Tagged>) -> List<&2, C.Solid>:
  match bs:
    case Nil{}: Nil{}
    case Con{Tagged{box, _}, rest}: box <> solids(rest)

# Use the very same ordered records that supplied the sweep; require both
# its original rank and the returned source tag before reading provenance.
def provenance(bs: List<&2, Tagged>, rank: Nat, +tag: Nat) -> Maybe<&2, Source>:
  match bs rank:
    case Nil{} _: None{}
    case Con{Tagged{C.Solid{t, _, _, _, _}, source}, _} 0n:
      Bool.pick(Maybe<&2, Source>, Nat.is_eq(t, tag), Some{source}, None{})
    case Con{_, rest} 1n+r:
      provenance(rest, r, tag)

def prepare_when(allowed: Bool, +s: F.Scene, owner: F.Cell,
    snapshot: D.Snapshot) -> Maybe<&2, Prepared>:
  match allowed:
    case False{}: None{}
    case True{}:
      F.Scene{_, _, _, _, _, dims} = s
      Some{Prepared{snapshot, cells(s), dims, all_boxes(s, owner)}}

def prepare_owner(found: Maybe<&2, F.Cell>, +s: F.Scene) -> Maybe<&2, Prepared>:
  match found:
    case None{}: None{}
    case Some{+owner}:
      F.Scene{_, b, c, _, w, dims} = s
      +snap = logical(s, owner)
      prepare_when(east_pair(b, c) && fitting(dims, w) && A.admitted_fast(snap),
        s, owner, snap)

def prepare(+s: F.Scene) -> Maybe<&2, Prepared>:
  F.Scene{_, _, _, _, F.EastWall{_, owner, _}, _} = s
  prepare_owner(find_cell(cells(s), F.tile(owner)), s)

def point_found(f: Maybe<&2, F.Cell>, dims: F.Dimensions) -> Maybe<&2, C.Point>:
  match f:
    case None{}: None{}
    case Some{cell}: Some{centre(cell, dims)}

# Resolve a physical centre using the actual full-width typed current ID.
def point_at(fs: List<&2, F.Cell>, dims: F.Dimensions, state: D.State) -> Maybe<&2, C.Point>:
  D.At{current} = state
  point_found(find_cell(fs, current), dims)

def standing(bs: List<&2, Tagged>, dims: F.Dimensions, at: C.Point) -> C.Answer:
  C.first(body(dims), solids(bs), C.Stand{at})

def east_route(p: C.Point, q: C.Point, dims: F.Dimensions) -> Bool:
  C.Point{x, y, z} = p
  C.Point{u, v, w} = q
  F.Dimensions{half, _, _, _, _} = dims
  Nat.is_eq(Nat.add(x, Nat.double(half)), u) &&
    Nat.is_eq(y, v) && Nat.is_eq(z, w)

def landed_if(arrival: C.Answer, settled: D.Step, query: C.Query, retained: D.State) -> WalkObservation:
  match arrival:
    case C.Clear{}: WalkClear{settled, query, C.Clear{}, C.Clear{}}
    case C.Blocked{_, _, _, _}: ProjectionRefusal{retained}

def named_block(found: Maybe<&2, Source>, row: D.Selected,
    query: C.Query, hit: C.Answer, retained: D.State) -> WalkObservation:
  match found:
    case None{}: ProjectionRefusal{retained}
    case Some{source}: WalkBlocked{row, query, hit, source, retained}

def after_sweep(hit: C.Answer, bs: List<&2, Tagged>, dims: F.Dimensions,
    row: D.Selected, query: C.Query, to: C.Point, retained: D.State,
    next: D.State) -> WalkObservation:
  match hit:
    case C.Clear{}:
      landed_if(standing(bs, dims, to), D.Landed{row, next}, query, retained)
    case C.Blocked{leg, distance, +rank, +tag}:
      named_block(provenance(bs, rank, tag), row, query,
        C.Blocked{leg, distance, rank, tag}, retained)

def sweep_when(ok: Bool, +bs: List<&2, Tagged>, +dims: F.Dimensions,
    row: D.Selected, from: C.Point, +to: C.Point, retained: D.State,
    next: D.State) -> WalkObservation:
  match ok:
    case False{}: ProjectionRefusal{retained}
    case True{}:
      C.Point{x, _, _} = to
      +query = {C.Route{from, [C.X{x}]} : C.Query}
      after_sweep(C.first(body(dims), solids(bs), query), bs, dims,
        row, query, to, retained, next)

def sweep_points(from: Maybe<&2, C.Point>, to: Maybe<&2, C.Point>,
    bs: List<&2, Tagged>, +dims: F.Dimensions, row: D.Selected,
    retained: D.State, next: D.State) -> WalkObservation:
  match from to:
    case Some{+p} Some{+q}:
      sweep_when(east_route(p, q, dims), bs, dims, row, p, q, retained, next)
    case _ _: ProjectionRefusal{retained}

def settle_walk(provisional: D.Step, fs: List<&2, F.Cell>,
    dims: F.Dimensions, bs: List<&2, Tagged>, retained: D.State) -> WalkObservation:
  match provisional:
    case D.MissingLink{k, at}: LogicalRefusal{D.MissingLink{k, at}}
    case D.WrongOrigin{row, at}: LogicalRefusal{D.WrongOrigin{row, at}}
    case D.Landed{D.Link{k, u, v, D.ViaPortal{}}, _}: ProjectionRefusal{retained}
    case D.Landed{D.Link{k, u, v, D.Walk{}}, next}:
      +authored = fs
      +physical = dims
      +before = retained
      +after = next
      sweep_points(point_at(authored, physical, before), point_at(authored, physical, after),
        bs, physical, D.Link{k, u, v, D.Walk{}}, before, after)

# Unchanged PW1 follow uses select of the actual compiled route table and
# settle of that actual entry against the actual current Tile ID.
def walk(+cat: L.Catalog, +g: Prepared, +at: D.State, ask: D.Key) -> WalkObservation:
  Prepared{_, fs, dims, bs} = g
  settle_walk(L.follow(cat, ask, at), fs, dims, bs, at)

def after_stand(initial: C.Answer, arrival: C.Answer, portal: D.Step,
    before: C.Point, landing: C.Point, at: D.State,
    +g: Prepared, cat: L.Catalog, ask: D.Key) -> Observation:
  match initial arrival:
    case C.Clear{} C.Clear{}:
      Prepared{_, _, dims, bs} = g
      Trace{portal, before, landing, C.Clear{}, C.Clear{},
        body(dims), solids(bs), walk(cat, g, at, ask)}
    case _ _: Inadmissible{}

def portal_points(before: Maybe<&2, C.Point>, landing: Maybe<&2, C.Point>,
    portal: D.Step, at: D.State, +g: Prepared, cat: L.Catalog, ask: D.Key) -> Observation:
  match before landing:
    case Some{+p} Some{+q}:
      Prepared{_, _, +dims, +bs} = g
      after_stand(standing(bs, dims, p), standing(bs, dims, q),
        portal, p, q, at, g, cat, ask)
    case _ _: Inadmissible{}

def resume(portal: D.Step, initial: D.State, +g: Prepared, cat: L.Catalog, ask: D.Key) -> Observation:
  match portal:
    case D.Landed{D.Link{k, u, v, D.ViaPortal{}}, next}:
      Prepared{_, +fs, +dims, _} = g
      +actual = {D.Landed{D.Link{k, u, v, D.ViaPortal{}}, next} : D.Step}
      +landed = D.state_after(actual)
      portal_points(point_at(fs, dims, initial), point_at(fs, dims, landed),
        actual, landed, g, cat, ask)
    case _: Inadmissible{}

def run_ready(found: Maybe<&2, Prepared>, initial: D.State,
    portal: D.Key, ask: D.Key) -> Observation:
  match found:
    case None{}: Inadmissible{}
    case Some{+g}:
      Prepared{snap, _, _, _} = g
      +cat = L.compile(snap)
      +start = initial
      resume(L.follow(cat, portal, start), start, g, cat, ask)

def run(+s: F.Scene, portal: D.Key, ask: D.Key) -> Observation:
  F.Scene{a, _, _, _, _, _} = s
  run_ready(prepare(s), D.At{F.cell_id(a)}, portal, ask)
