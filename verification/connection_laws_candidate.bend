import Base
import ./connections.bend as C

# Candidate laws over connections.bend, for the owner's review (#51). None is
# proven or signed: each is an open claim, so `bend` reports one TODO per law.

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
