import Base
import ./connections.bend as C

# Connection laws over connections.bend (#51, #55): the 18 laws the owner
# approved on 2026-12-11, then laws that fix what each helper they name means.
# Changing a law, or a definition in this file, needs the owner's sign-off;
# docs/FORMAL-VERIFICATION.md records this file's SHA-256. Proofs live in
# CONNECTION_PROOF.bend.

def travel_same(a: C.Travel, b: C.Travel) -> Bool:
  match a b:
    case C.Walk{} C.Walk{}:
      True{}
    case C.Through{} C.Through{}:
      True{}
    case C.Portal{} C.Portal{}:
      True{}
    case _ _:
      False{}

def one_if(hit: Bool) -> Nat:
  match hit:
    case True{}:
      1n
    case False{}:
      0n

def count.one(+a: Nat, +b: Nat, +t: C.Travel, l: C.Link) -> Nat:
  match l:
    case C.Link{s, d, u}:
      one_if(Bool.and(Nat.is_eq(s, a), Bool.and(Nat.is_eq(d, b), travel_same(u, t))))

# How many links a -> b with travel t the list holds.
def count(ls: List<&2, C.Link>, +a: Nat, +b: Nat, +t: C.Travel) -> Nat:
  match ls:
    case Nil{}:
      0n
    case Con{l, rest}:
      Nat.add(count.one(a, b, t, l), count(rest, a, b, t))

def jump_count(js: List<&2, C.Jump>, +a: Nat, +b: Nat) -> Nat:
  match js:
    case Nil{}:
      0n
    case Con{C.Jump{s, d}, rest}:
      Nat.add(one_if(Bool.and(Nat.is_eq(s, a), Nat.is_eq(d, b))), jump_count(rest, a, b))

def Plan.jumps(m: C.Plan) -> List<&2, C.Jump>:
  match m:
    case C.Plan{_, _, _, js}:
      js

def is_portal(t: C.Travel) -> Bool:
  match t:
    case C.Portal{}:
      True{}
    case _:
      False{}

def is_none(x: Maybe<&2, C.Travel>) -> Bool:
  match x:
    case None{}:
      True{}
    case Some{_}:
      False{}

def door_or_walk(door: Bool) -> C.Travel:
  match door:
    case True{}:
      C.Through{}
    case False{}:
      C.Walk{}

def travel_is(x: Maybe<&2, C.Travel>, +t: C.Travel) -> Bool:
  match x:
    case None{}:
      False{}
    case Some{u}:
      travel_same(u, t)

def pair_count.one(+m: C.Plan, +fa: C.Floor, +fb: C.Floor, +a: Nat, +b: Nat, +t: C.Travel) -> Nat:
  one_if(Bool.and(Nat.is_eq(C.Floor.id(fa), a),
    Bool.and(Nat.is_eq(C.Floor.id(fb), b), travel_is(C.step(m, fa, fb), t))))

def pair_count.from(+m: C.Plan, +fa: C.Floor, fbs: List<&2, C.Floor>, +a: Nat, +b: Nat, +t: C.Travel) -> Nat:
  match fbs:
    case Nil{}:
      0n
    case Con{+fb, rest}:
      Nat.add(pair_count.one(m, fa, fb, a, b, t), pair_count.from(m, fa, rest, a, b, t))

# How many ordered pairs of m's floors, with IDs a and b, step gives travel t.
def pair_count(+m: C.Plan, fas: List<&2, C.Floor>, +a: Nat, +b: Nat, +t: C.Travel) -> Nat:
  match fas:
    case Nil{}:
      0n
    case Con{+fa, rest}:
      Nat.add(pair_count.from(m, fa, C.Plan.floors(m), a, b, t), pair_count(m, rest, a, b, t))

# Headings. Range, zero and successor together fix turn for every heading and turn.

law turn_range:
  for h: Nat
  for t: C.Int
  {Nat.is_lt(C.turn(h, t), 32n) == True{} : Bool}

law turn_zero:
  for h: Nat
  {C.turn(h, C.Pos{0n}) == Nat.mod(h, 32n) : Nat}

law turn_succ:
  for h: Nat
  for t: C.Int
  {C.turn(h, C.Int.succ(t)) == Nat.mod(1n+C.turn(h, t), 32n) : Nat}

# Continuation. These four fix choose in terms of member and arc.

law choose_requested:
  for exits: List<&2, Nat>
  for req: Nat
  for max: Nat
  for hit: {C.member(exits, req) == True{} : Bool}
  {C.choose(exits, req, max) == Some{req} : Maybe<&2, Nat>}

law choose_sound:
  for exits: List<&2, Nat>
  for req: Nat
  for max: Nat
  for c: Nat
  for got: {C.choose(exits, req, max) == Some{c} : Maybe<&2, Nat>}
  {Bool.and(C.member(exits, c), Nat.is_le(C.arc(c, req), max)) == True{} : Bool}

law choose_unique:
  for exits: List<&2, Nat>
  for req: Nat
  for max: Nat
  for c: Nat
  for d: Nat
  for miss: {C.member(exits, req) == False{} : Bool}
  for got: {C.choose(exits, req, max) == Some{c} : Maybe<&2, Nat>}
  for near: {Bool.and(C.member(exits, d), Nat.is_le(C.arc(d, req), max)) == True{} : Bool}
  {d == c : Nat}

law choose_ambiguous:
  for exits: List<&2, Nat>
  for req: Nat
  for max: Nat
  for c: Nat
  for none: {C.choose(exits, req, max) == None{} : Maybe<&2, Nat>}
  for near: {Bool.and(C.member(exits, c), Nat.is_le(C.arc(c, req), max)) == True{} : Bool}
  exs d: Nat
  {Bool.and(Bool.and(C.member(exits, d), Nat.is_le(C.arc(d, req), max)), Bool.not(Nat.is_eq(d, c)))
    == True{} : Bool}

# Elevation matching. dist is |a - b|: symmetric, unchanged by a shift, and n from 0 to n.

law dist_sym:
  for a: C.Int
  for b: C.Int
  {C.dist(a, b) == C.dist(b, a) : Nat}

law dist_shift:
  for a: C.Int
  for b: C.Int
  {C.dist(C.Int.succ(a), C.Int.succ(b)) == C.dist(a, b) : Nat}

law dist_from_zero:
  for n: Nat
  {C.dist(C.Pos{0n}, C.Pos{n}) == n : Nat}

# Directed connections.

# connect's walk and door links are exactly step over ordered pairs of floors.
law bridge:
  for m: C.Plan
  for a: Nat
  for b: Nat
  for t: C.Travel
  for walk: {is_portal(t) == False{} : Bool}
  {count(C.connect(m), a, b, t) == pair_count(m, C.Plan.floors(m), a, b, t) : Nat}

# Neighbour links are reciprocal, with the same travel both ways.
law reciprocal:
  for m: C.Plan
  for a: Nat
  for b: Nat
  for t: C.Travel
  for walk: {is_portal(t) == False{} : Bool}
  {count(C.connect(m), a, b, t) == count(C.connect(m), b, a, t) : Nat}

# Each jump yields exactly one portal link, in its own direction.
law one_way:
  for m: C.Plan
  for a: Nat
  for b: Nat
  {count(C.connect(m), a, b, C.Portal{}) == jump_count(Plan.jumps(m), a, b) : Nat}

# Every link of a valid plan joins two of its floors.
law reference_integrity:
  for m: C.Plan
  for ok: {C.valid(m) == True{} : Bool}
  for a: Nat
  for b: Nat
  for t: C.Travel
  for hit: {Nat.is_lt(0n, count(C.connect(m), a, b, t)) == True{} : Bool}
  {Bool.and(C.has_id(C.Plan.floors(m), a), C.has_id(C.Plan.floors(m), b)) == True{} : Bool}

# A wall on either face, or levels beyond the reach, leave no neighbour link.
law wall_blocks:
  for m: C.Plan
  for a: C.Floor
  for b: C.Floor
  for s: C.Side
  for beside: {C.side_to(a, b) == Some{s} : Maybe<&2, C.Side>}
  for wall: {Bool.or(C.is_wall(C.face_on(m, C.Plan.boundaries(m), C.edge(a, s))),
    C.is_wall(C.face_on(m, C.Plan.boundaries(m), C.edge(b, C.opposite(s))))) == True{} : Bool}
  {is_none(C.step(m, a, b)) == True{} : Bool}

law reach_blocks:
  for m: C.Plan
  for a: C.Floor
  for b: C.Floor
  for far: {C.matches(C.Plan.reach(m), C.Floor.level(a), C.Floor.level(b)) == False{} : Bool}
  {is_none(C.step(m, a, b)) == True{} : Bool}

# Floors whose columns are not cardinal neighbours get no neighbour link.
law apart_unlinked:
  for m: C.Plan
  for a: C.Floor
  for b: C.Floor
  for apart: {C.side_to(a, b) == None{} : Maybe<&2, C.Side>}
  {is_none(C.step(m, a, b)) == True{} : Bool}

# Neighbouring columns whose levels match and whose faces hold no wall link,
# through a door exactly when either face is a door.
law open_travel:
  for m: C.Plan
  for a: C.Floor
  for b: C.Floor
  for s: C.Side
  for beside: {C.side_to(a, b) == Some{s} : Maybe<&2, C.Side>}
  for near: {C.matches(C.Plan.reach(m), C.Floor.level(a), C.Floor.level(b)) == True{} : Bool}
  for clear: {Bool.or(C.is_wall(C.face_on(m, C.Plan.boundaries(m), C.edge(a, s))),
    C.is_wall(C.face_on(m, C.Plan.boundaries(m), C.edge(b, C.opposite(s))))) == False{} : Bool}
  {C.step(m, a, b) == Some{door_or_walk(Bool.or(C.is_door(C.face_on(m, C.Plan.boundaries(m), C.edge(a, s))),
    C.is_door(C.face_on(m, C.Plan.boundaries(m), C.edge(b, C.opposite(s))))))} : Maybe<&2, C.Travel>}

# What the helpers mean
# ---------------------

# Integers. Pos{n} is n and Neg{n} is -(n + 1). Int.succ adds one and
# Int.pred subtracts one; Int.same is equality.

law int_succ_pos:
  for n: Nat
  {C.Int.succ(C.Pos{n}) == C.Pos{1n+n} : C.Int}

law int_pred_neg:
  for n: Nat
  {C.Int.pred(C.Neg{n}) == C.Neg{1n+n} : C.Int}

law int_pred_succ:
  for a: C.Int
  {C.Int.pred(C.Int.succ(a)) == a : C.Int}

law int_succ_pred:
  for a: C.Int
  {C.Int.succ(C.Int.pred(a)) == a : C.Int}

law int_same_refl:
  for a: C.Int
  {C.Int.same(a, a) == True{} : Bool}

law int_same_eq:
  for a: C.Int
  for b: C.Int
  for e: {C.Int.same(a, b) == True{} : Bool}
  {a == b : C.Int}

# Headings. member is membership. arc is the shorter way round between two
# headings: symmetric, and min(k, 32 - k) for headings k apart below 32.

law member_one:
  for a: Nat
  for y: Nat
  {C.member([a], y) == Nat.is_eq(a, y) : Bool}

law member_append:
  for xs: List<&2, Nat>
  for ys: List<&2, Nat>
  for y: Nat
  {C.member(List.append(&2, Nat, xs, ys), y) == Bool.or(C.member(xs, y), C.member(ys, y)) : Bool}

law arc_sym:
  for a: Nat
  for b: Nat
  {C.arc(a, b) == C.arc(b, a) : Nat}

law arc_ahead:
  for a: Nat
  for k: Nat
  for below: {Nat.is_lt(Nat.add(a, k), 32n) == True{} : Bool}
  {C.arc(a, Nat.add(a, k)) == Nat.min(k, Nat.sub(32n, k)) : Nat}

# Elevation matching: levels match when they differ by at most the reach.

law matches_dist:
  for r: Nat
  for a: C.Int
  for b: C.Int
  {C.matches(r, a, b) == Nat.is_le(C.dist(a, b), r) : Bool}

# Columns. North is z - 1 and east is x + 1. The column on each side of a
# floor, at any level, lies on that side, and only that column does.

law side_to_north:
  for i: Nat
  for x: C.Int
  for z: C.Int
  for l: C.Int
  for j: Nat
  for k: C.Int
  {C.side_to(C.Floor{i, x, z, l}, C.Floor{j, x, C.Int.pred(z), k}) == Some{C.North{}} : Maybe<&2, C.Side>}

law side_to_east:
  for i: Nat
  for x: C.Int
  for z: C.Int
  for l: C.Int
  for j: Nat
  for k: C.Int
  {C.side_to(C.Floor{i, x, z, l}, C.Floor{j, C.Int.succ(x), z, k}) == Some{C.East{}} : Maybe<&2, C.Side>}

law side_to_south:
  for i: Nat
  for x: C.Int
  for z: C.Int
  for l: C.Int
  for j: Nat
  for k: C.Int
  {C.side_to(C.Floor{i, x, z, l}, C.Floor{j, x, C.Int.succ(z), k}) == Some{C.South{}} : Maybe<&2, C.Side>}

law side_to_west:
  for i: Nat
  for x: C.Int
  for z: C.Int
  for l: C.Int
  for j: Nat
  for k: C.Int
  {C.side_to(C.Floor{i, x, z, l}, C.Floor{j, C.Int.pred(x), z, k}) == Some{C.West{}} : Maybe<&2, C.Side>}

law side_to_unique:
  for a: C.Floor
  for s: C.Side
  for i: Nat
  for x: C.Int
  for z: C.Int
  for l: C.Int
  for j: Nat
  for x2: C.Int
  for z2: C.Int
  for l2: C.Int
  for b: {C.side_to(a, C.Floor{i, x, z, l}) == Some{s} : Maybe<&2, C.Side>}
  for c: {C.side_to(a, C.Floor{j, x2, z2, l2}) == Some{s} : Maybe<&2, C.Side>}
  {x == x2 : C.Int} & {z == z2 : C.Int}

# If b lies on a's side s, a lies on b's opposite side.
law opposite_reverses:
  for a: C.Floor
  for b: C.Floor
  for s: C.Side
  for beside: {C.side_to(a, b) == Some{s} : Maybe<&2, C.Side>}
  {C.side_to(b, a) == Some{C.opposite(s)} : Maybe<&2, C.Side>}

# Edges. An edge is named by its west or north end, its level and whether it
# runs north-south, and edge_same is equality.

law edge_north:
  for i: Nat
  for x: C.Int
  for z: C.Int
  for l: C.Int
  {C.edge(C.Floor{i, x, z, l}, C.North{}) == C.Edge{x, z, l, False{}} : C.Edge}

law edge_east:
  for i: Nat
  for x: C.Int
  for z: C.Int
  for l: C.Int
  {C.edge(C.Floor{i, x, z, l}, C.East{}) == C.Edge{C.Int.succ(x), z, l, True{}} : C.Edge}

law edge_south:
  for i: Nat
  for x: C.Int
  for z: C.Int
  for l: C.Int
  {C.edge(C.Floor{i, x, z, l}, C.South{}) == C.Edge{x, C.Int.succ(z), l, False{}} : C.Edge}

law edge_west:
  for i: Nat
  for x: C.Int
  for z: C.Int
  for l: C.Int
  {C.edge(C.Floor{i, x, z, l}, C.West{}) == C.Edge{x, z, l, True{}} : C.Edge}

law edge_same_refl:
  for e: C.Edge
  {C.edge_same(e, e) == True{} : Bool}

law edge_same_eq:
  for e: C.Edge
  for d: C.Edge
  for hit: {C.edge_same(e, d) == True{} : Bool}
  {e == d : C.Edge}

# Faces. is_wall and is_door hold exactly for an authored wall or door.

law is_wall_wall:
  {C.is_wall(Some{C.Wall{}}) == True{} : Bool}

law is_wall_only:
  for f: Maybe<&2, C.Face>
  for hit: {C.is_wall(f) == True{} : Bool}
  {f == Some{C.Wall{}} : Maybe<&2, C.Face>}

law is_door_door:
  {C.is_door(Some{C.Door{}}) == True{} : Bool}

law is_door_only:
  for f: Maybe<&2, C.Face>
  for hit: {C.is_door(f) == True{} : Bool}
  {f == Some{C.Door{}} : Maybe<&2, C.Face>}

# floor_at finds the first floor with an ID.

law floor_at_hit:
  for i: Nat
  for x: C.Int
  for z: C.Int
  for l: C.Int
  {C.floor_at([C.Floor{i, x, z, l}], i) == Some{C.Floor{i, x, z, l}} : Maybe<&2, C.Floor>}

law floor_at_miss:
  for i: Nat
  for x: C.Int
  for z: C.Int
  for l: C.Int
  for n: Nat
  for miss: {Nat.is_eq(i, n) == False{} : Bool}
  {C.floor_at([C.Floor{i, x, z, l}], n) == None{} : Maybe<&2, C.Floor>}

law floor_at_append:
  for fs: List<&2, C.Floor>
  for gs: List<&2, C.Floor>
  for n: Nat
  {C.floor_at(List.append(&2, C.Floor, fs, gs), n)
    == Maybe.or(&2, C.Floor, C.floor_at(fs, n), C.floor_at(gs, n)) : Maybe<&2, C.Floor>}

# face_on gives the face of the first boundary on an edge. A boundary lies on
# the edge of its side of the floor its node names.

law face_on_hit:
  for m: C.Plan
  for n: Nat
  for s: C.Side
  for f: C.Face
  for g: C.Floor
  for e: C.Edge
  for at: {C.floor_at(C.Plan.floors(m), n) == Some{g} : Maybe<&2, C.Floor>}
  for on: {C.edge_same(C.edge(g, s), e) == True{} : Bool}
  {C.face_on(m, [C.Boundary{n, s, f}], e) == Some{f} : Maybe<&2, C.Face>}

law face_on_off_edge:
  for m: C.Plan
  for n: Nat
  for s: C.Side
  for f: C.Face
  for g: C.Floor
  for e: C.Edge
  for at: {C.floor_at(C.Plan.floors(m), n) == Some{g} : Maybe<&2, C.Floor>}
  for off: {C.edge_same(C.edge(g, s), e) == False{} : Bool}
  {C.face_on(m, [C.Boundary{n, s, f}], e) == None{} : Maybe<&2, C.Face>}

law face_on_no_floor:
  for m: C.Plan
  for n: Nat
  for s: C.Side
  for f: C.Face
  for e: C.Edge
  for none: {C.floor_at(C.Plan.floors(m), n) == None{} : Maybe<&2, C.Floor>}
  {C.face_on(m, [C.Boundary{n, s, f}], e) == None{} : Maybe<&2, C.Face>}

law face_on_append:
  for m: C.Plan
  for bs: List<&2, C.Boundary>
  for cs: List<&2, C.Boundary>
  for e: C.Edge
  {C.face_on(m, List.append(&2, C.Boundary, bs, cs), e)
    == Maybe.or(&2, C.Face, C.face_on(m, bs, e), C.face_on(m, cs, e)) : Maybe<&2, C.Face>}

# Fields.

law floor_fields:
  for i: Nat
  for x: C.Int
  for z: C.Int
  for l: C.Int
  {(C.Floor.id(C.Floor{i, x, z, l}), C.Floor.level(C.Floor{i, x, z, l})) == (i, l) : Nat & C.Int}

law plan_fields:
  for m: C.Plan
  {C.Plan{C.Plan.reach(m), C.Plan.floors(m), C.Plan.boundaries(m), Plan.jumps(m)} == m : C.Plan}

# Counting. A one-element list counts 1 for its own link or jump and 0 for any
# other, and counts add over joined lists. pair_count.from counts fa's pairs
# with the floors in a list.

law count_hit:
  for a: Nat
  for b: Nat
  for t: C.Travel
  {count([C.Link{a, b, t}], a, b, t) == 1n : Nat}

law count_miss:
  for s: Nat
  for d: Nat
  for u: C.Travel
  for a: Nat
  for b: Nat
  for t: C.Travel
  for other: {C.Link{s, d, u} != C.Link{a, b, t} : C.Link}
  {count([C.Link{s, d, u}], a, b, t) == 0n : Nat}

law count_append:
  for ls: List<&2, C.Link>
  for ks: List<&2, C.Link>
  for a: Nat
  for b: Nat
  for t: C.Travel
  {count(List.append(&2, C.Link, ls, ks), a, b, t) == Nat.add(count(ls, a, b, t), count(ks, a, b, t)) : Nat}

law jump_count_hit:
  for a: Nat
  for b: Nat
  {jump_count([C.Jump{a, b}], a, b) == 1n : Nat}

law jump_count_miss:
  for s: Nat
  for d: Nat
  for a: Nat
  for b: Nat
  for other: {C.Jump{s, d} != C.Jump{a, b} : C.Jump}
  {jump_count([C.Jump{s, d}], a, b) == 0n : Nat}

law jump_count_append:
  for js: List<&2, C.Jump>
  for ks: List<&2, C.Jump>
  for a: Nat
  for b: Nat
  {jump_count(List.append(&2, C.Jump, js, ks), a, b) == Nat.add(jump_count(js, a, b), jump_count(ks, a, b)) : Nat}

law pair_count_append:
  for m: C.Plan
  for fas: List<&2, C.Floor>
  for gas: List<&2, C.Floor>
  for a: Nat
  for b: Nat
  for t: C.Travel
  {pair_count(m, List.append(&2, C.Floor, fas, gas), a, b, t)
    == Nat.add(pair_count(m, fas, a, b, t), pair_count(m, gas, a, b, t)) : Nat}

law pair_count_one:
  for m: C.Plan
  for fa: C.Floor
  for a: Nat
  for b: Nat
  for t: C.Travel
  {pair_count(m, [fa], a, b, t) == pair_count.from(m, fa, C.Plan.floors(m), a, b, t) : Nat}

law pair_count_from_append:
  for m: C.Plan
  for fa: C.Floor
  for fbs: List<&2, C.Floor>
  for gbs: List<&2, C.Floor>
  for a: Nat
  for b: Nat
  for t: C.Travel
  {pair_count.from(m, fa, List.append(&2, C.Floor, fbs, gbs), a, b, t)
    == Nat.add(pair_count.from(m, fa, fbs, a, b, t), pair_count.from(m, fa, gbs, a, b, t)) : Nat}

law pair_count_from_linked:
  for m: C.Plan
  for fa: C.Floor
  for fb: C.Floor
  for u: C.Travel
  for a: Nat
  for b: Nat
  for t: C.Travel
  for linked: {C.step(m, fa, fb) == Some{u} : Maybe<&2, C.Travel>}
  {pair_count.from(m, fa, [fb], a, b, t) == count([C.Link{C.Floor.id(fa), C.Floor.id(fb), u}], a, b, t) : Nat}

law pair_count_from_unlinked:
  for m: C.Plan
  for fa: C.Floor
  for fb: C.Floor
  for a: Nat
  for b: Nat
  for t: C.Travel
  for unlinked: {C.step(m, fa, fb) == None{} : Maybe<&2, C.Travel>}
  {pair_count.from(m, fa, [fb], a, b, t) == 0n : Nat}

# Validity. has_id is ID membership. A plan is valid when no two floors share
# an ID or a cell, every boundary names a floor, no two boundaries name one
# edge, and every jump joins two floors.

law has_id_one:
  for i: Nat
  for x: C.Int
  for z: C.Int
  for l: C.Int
  for n: Nat
  {C.has_id([C.Floor{i, x, z, l}], n) == Nat.is_eq(i, n) : Bool}

law has_id_append:
  for fs: List<&2, C.Floor>
  for gs: List<&2, C.Floor>
  for n: Nat
  {C.has_id(List.append(&2, C.Floor, fs, gs), n) == Bool.or(C.has_id(fs, n), C.has_id(gs, n)) : Bool}

law jumps_ok_nil:
  for fs: List<&2, C.Floor>
  {C.jumps_ok(fs, Nil{}) == True{} : Bool}

law jumps_ok_one:
  for fs: List<&2, C.Floor>
  for s: Nat
  for d: Nat
  {C.jumps_ok(fs, [C.Jump{s, d}]) == Bool.and(C.has_id(fs, s), C.has_id(fs, d)) : Bool}

law jumps_ok_append:
  for fs: List<&2, C.Floor>
  for js: List<&2, C.Jump>
  for ks: List<&2, C.Jump>
  {C.jumps_ok(fs, List.append(&2, C.Jump, js, ks)) == Bool.and(C.jumps_ok(fs, js), C.jumps_ok(fs, ks)) : Bool}

law floors_ok_nil:
  {C.floors_ok(Nil{}) == True{} : Bool}

law floors_ok_pair:
  for i: Nat
  for x: C.Int
  for z: C.Int
  for l: C.Int
  for j: Nat
  for x2: C.Int
  for z2: C.Int
  for l2: C.Int
  {C.floors_ok([C.Floor{i, x, z, l}, C.Floor{j, x2, z2, l2}])
    == Bool.and(Bool.not(Nat.is_eq(i, j)),
      Bool.not(Bool.and(C.Int.same(x, x2), Bool.and(C.Int.same(z, z2), C.Int.same(l, l2))))) : Bool}

# A list is fine when its first two floors are, and each of them with the rest.
law floors_ok_split:
  for f: C.Floor
  for g: C.Floor
  for hs: List<&2, C.Floor>
  {C.floors_ok(f <> g <> hs) == Bool.and(C.floors_ok([f, g]), Bool.and(C.floors_ok(f <> hs), C.floors_ok(g <> hs))) : Bool}

law boundaries_ok_nil:
  for fs: List<&2, C.Floor>
  {C.boundaries_ok(fs, Nil{}) == True{} : Bool}

law boundaries_ok_one:
  for fs: List<&2, C.Floor>
  for n: Nat
  for s: C.Side
  for f: C.Face
  {C.boundaries_ok(fs, [C.Boundary{n, s, f}]) == C.has_id(fs, n) : Bool}

law boundaries_ok_pair:
  for fs: List<&2, C.Floor>
  for n: Nat
  for s: C.Side
  for f: C.Face
  for g: C.Floor
  for n2: Nat
  for s2: C.Side
  for f2: C.Face
  for g2: C.Floor
  for at: {C.floor_at(fs, n) == Some{g} : Maybe<&2, C.Floor>}
  for at2: {C.floor_at(fs, n2) == Some{g2} : Maybe<&2, C.Floor>}
  {C.boundaries_ok(fs, [C.Boundary{n, s, f}, C.Boundary{n2, s2, f2}])
    == Bool.not(C.edge_same(C.edge(g, s), C.edge(g2, s2))) : Bool}

law boundaries_ok_split:
  for fs: List<&2, C.Floor>
  for b: C.Boundary
  for c: C.Boundary
  for rest: List<&2, C.Boundary>
  {C.boundaries_ok(fs, b <> c <> rest)
    == Bool.and(C.boundaries_ok(fs, [b, c]), Bool.and(C.boundaries_ok(fs, b <> rest), C.boundaries_ok(fs, c <> rest))) : Bool}

law valid_parts:
  for r: Nat
  for fs: List<&2, C.Floor>
  for bs: List<&2, C.Boundary>
  for js: List<&2, C.Jump>
  {C.valid(C.Plan{r, fs, bs, js})
    == Bool.and(C.floors_ok(fs), Bool.and(C.boundaries_ok(fs, bs), C.jumps_ok(fs, js))) : Bool}
