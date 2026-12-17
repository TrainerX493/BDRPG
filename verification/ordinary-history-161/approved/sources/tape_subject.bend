import Base

# Pure candidate, not a specification or proof. One oldest-first tape per map.
type FrameId is Data:
  FrameToken{serial: Nat}

type Revision is Data:
  RevisionTag{number: Nat}

type Frame is Data:
  AuthoredHeight{id: FrameId, revision: Revision, wall: U32}

type MapTape is Data:
  StoredTape{key: Nat, door: U32, frames: List<&2, Frame>, cursor: Nat}

type Session is Data:
  TapeSession{active: Nat, next_commit: Nat, maps: List<&2, MapTape>}

type SeedMap is Data:
  StartingMap{key: Nat, door: U32, wall: U32}

type Seed is Data:
  StartingSession{open: Nat, maps: List<&2, SeedMap>}

type Edit is Data:
  Height{millimeters: U32}
  Undo{}
  Redo{}

type Input is Data:
  OpenMap{key: Nat}
  BoundToActive{key: Nat, edit: Edit}

type Status is Data:
  HeightRecorded{}
  SameHeight{}
  InvalidHeight{}
  UndoRestored{}
  RedoRestored{}
  UndoUnavailable{}
  RedoUnavailable{}

type Ineligible is Data:
  NoSuchMap{}
  WrongActiveMap{}
  InvalidTapeState{}

type Feedback is Data:
  Opened{used_key: Nat}
  Completed{used_key: Nat, used_edit: Edit, status: Status}
  NotEligible{reason: Ineligible}

type Step is Data:
  TapeStep{next: Session, feedback: Feedback}

type MapEffect is Data:
  Unchanged{status: Status}
  Moved{map: MapTape, status: Status}
  Branched{map: MapTape}
  BrokenTape{}

def tape_key(tape: MapTape) -> Nat:
  StoredTape{k, _, _, _} = tape
  k

def accepts_height(door: U32, +wall: U32) -> Bool:
  Bool.and(U32.is_gt(wall, door), Bool.not(U32.is_gt(wall, 100000)))

def prefer_map(hit: Bool, here: MapTape, rest: Maybe<&2, MapTape>) -> Maybe<&2, MapTape>:
  match hit:
    case True{}:
      Some{here}
    case False{}:
      rest

def find_map(maps: List<&2, MapTape>, +key: Nat) -> Maybe<&2, MapTape>:
  match maps:
    case Nil{}:
      None{}
    case +m <> tail:
      prefer_map(Nat.is_eq(tape_key(m), key), m, find_map(tail, key))

def seed_frame(wall: U32, +serial: Nat) -> Frame:
  AuthoredHeight{FrameToken{serial}, RevisionTag{serial}, wall}

def initial_tape(ok: Bool, k: Nat, door: U32, h: U32,
    maps: List<&2, MapTape>) -> Maybe<&2, List<&2, MapTape>>:
  match ok:
    case True{}:
      tape = {StoredTape{k, door, seed_frame(h, 0n) <> Nil{}, 0n} : MapTape}
      Some{tape <> maps}
    case False{}:
      None{}

def insert_seed(tail: Maybe<&2, List<&2, MapTape>>, ok: Bool, +k: Nat, door: U32,
    h: U32) -> Maybe<&2, List<&2, MapTape>>:
  match tail ok:
    case Some{+maps} True{}:
      initial_tape(Maybe.is_none(&2, MapTape, find_map(maps, k)), k, door, h, maps)
    case _ _:
      None{}

def seed_maps(maps: List<&2, SeedMap>) -> Maybe<&2, List<&2, MapTape>>:
  match maps:
    case Nil{}:
      Some{Nil{}}
    case StartingMap{k, +d, +h} <> tail:
      ok = {Bool.and(U32.is_gt(d, 0), accepts_height(d, h)) : Bool}
      insert_seed(seed_maps(tail), ok, k, d, h)

def start_session(open_found: Bool, a: Nat, maps: List<&2, MapTape>) -> Maybe<&2, Session>:
  match open_found:
    case True{}:
      Some{TapeSession{a, 1n, maps}}
    case False{}:
      None{}

def start_checked(maps: Maybe<&2, List<&2, MapTape>>, +a: Nat) -> Maybe<&2, Session>:
  match maps:
    case None{}:
      None{}
    case Some{+rows}:
      start_session(Maybe.is_some(&2, MapTape, find_map(rows, a)), a, rows)

def start(seed: Seed) -> Maybe<&2, Session>:
  StartingSession{a, maps} = seed
  start_checked(seed_maps(maps), a)

def frame_at(frames: List<&2, Frame>, index: Nat) -> Maybe<&2, Frame>:
  match frames index:
    case f <> _ 0n:
      Some{f}
    case _ <> rest 1n+i:
      frame_at(rest, i)
    case Nil{} _:
      None{}

def can_undo(tape: MapTape) -> Bool:
  StoredTape{_, _, _, i} = tape
  Nat.is_gt(i, 0n)

def can_redo(tape: MapTape) -> Bool:
  StoredTape{_, _, frames, i} = tape
  Maybe.is_some(&2, Frame, frame_at(frames, 1n+i))

def new_head(tape: MapTape, i: Nat) -> MapTape:
  StoredTape{k, d, fs, _} = tape
  StoredTape{k, d, fs, i}

def undo_at(i: Nat, tape: MapTape) -> MapEffect:
  match i:
    case 0n:
      Unchanged{UndoUnavailable{}}
    case 1n+p:
      Moved{new_head(tape, p), UndoRestored{}}

def redo_at(next: Maybe<&2, Frame>, i: Nat, tape: MapTape) -> MapEffect:
  match next:
    case Some{_}:
      Moved{new_head(tape, i), RedoRestored{}}
    case None{}:
      Unchanged{RedoUnavailable{}}

# A new tape consists of the prefix through the current head followed by
# one fresh frame. A full retained past needs one oldest-frame eviction.
def finish_branch(full: Bool, +i: Nat, frames: List<&2, Frame>, k: Nat, d: U32) -> MapEffect:
  match full:
    case True{}:
      Branched{StoredTape{k, d, List.drop(&2, Frame, frames, 1n), i}}
    case False{}:
      Branched{StoredTape{k, d, frames, 1n+i}}

def append_height(tape: MapTape, h: U32, n: Nat) -> MapEffect:
  StoredTape{k, d, fs, +i} = tape
  prefix = {List.take(&2, Frame, fs, 1n+i) : List<&2, Frame>}
  extended = {List.append(&2, Frame, prefix, seed_frame(h, n) <> Nil{}) : List<&2, Frame>}
  finish_branch(Nat.is_eq(i, 50n), i, extended, k, d)

def offer_height(valid: Bool, same: Bool, m: MapTape, h: U32, n: Nat) -> MapEffect:
  match valid same:
    case False{} _:
      Unchanged{InvalidHeight{}}
    case True{} True{}:
      Unchanged{SameHeight{}}
    case True{} False{}:
      append_height(m, h, n)

def door_of(tape: MapTape) -> U32:
  StoredTape{_, d, _, _} = tape
  d

def head_index(tape: MapTape) -> Nat:
  StoredTape{_, _, _, i} = tape
  i

def redo_tape(+m: MapTape) -> MapEffect:
  StoredTape{_, _, fs, i} = m
  +next = {1n+i : Nat}
  redo_at(frame_at(fs, next), next, m)

def at_head(current: Maybe<&2, Frame>, +m: MapTape, op: Edit, n: Nat) -> MapEffect:
  match current op:
    case None{} _:
      BrokenTape{}
    case Some{AuthoredHeight{_, _, old}} Height{+h}:
      offer_height(accepts_height(door_of(m), h), U32.is_eq(old, h), m, h, n)
    case Some{_} Undo{}:
      undo_at(head_index(m), m)
    case Some{_} Redo{}:
      redo_tape(m)

def edit_map(+m: MapTape, edit: Edit, serial: Nat) -> MapEffect:
  StoredTape{_, _, fs, i} = m
  at_head(frame_at(fs, i), m, edit, serial)

def choose_map(hit: Bool, chosen: MapTape, old: MapTape) -> MapTape:
  match hit:
    case True{}:
      chosen
    case False{}:
      old

def replace_map(maps: List<&2, MapTape>, +key: Nat, +chosen: MapTape) -> List<&2, MapTape>:
  match maps:
    case Nil{}:
      Nil{}
    case +m <> tail:
      choose_map(Nat.is_eq(tape_key(m), key), chosen, m) <> replace_map(tail, key, chosen)

def clock_after(commit: Bool, n: Nat) -> Nat:
  match commit:
    case True{}:
      1n+n
    case False{}:
      n

def with_tape(s: Session, +replacement: MapTape, commit: Bool) -> Session:
  TapeSession{a, n, maps} = s
  TapeSession{a, clock_after(commit, n), replace_map(maps, tape_key(replacement), replacement)}

def accept_effect(effect: MapEffect, s: Session, used: Nat, op: Edit) -> Step:
  match effect:
    case Unchanged{status}:
      TapeStep{s, Completed{used, op, status}}
    case Moved{m, status}:
      TapeStep{with_tape(s, m, False{}), Completed{used, op, status}}
    case Branched{m}:
      TapeStep{with_tape(s, m, True{}), Completed{used, op, HeightRecorded{}}}
    case BrokenTape{}:
      TapeStep{s, NotEligible{InvalidTapeState{}}}

def use_target(found: Maybe<&2, MapTape>, s: Session, +op: Edit) -> Step:
  match found:
    case Some{+m}:
      TapeSession{a, +n, maps} = s
      current = {TapeSession{a, n, maps} : Session}
      accept_effect(edit_map(m, op, n), current, tape_key(m), op)
    case None{}:
      TapeStep{s, NotEligible{NoSuchMap{}}}

def bound_target(active_match: Bool, +s: Session, op: Edit) -> Step:
  match active_match:
    case True{}:
      TapeSession{a, _, maps} = s
      use_target(find_map(maps, a), s, op)
    case False{}:
      TapeStep{s, NotEligible{WrongActiveMap{}}}

def finish_open(found: Maybe<&2, MapTape>, s: Session) -> Step:
  match found:
    case Some{m}:
      TapeSession{_, n, maps} = s
      +used = {tape_key(m) : Nat}
      TapeStep{TapeSession{used, n, maps}, Opened{used}}
    case None{}:
      TapeStep{s, NotEligible{NoSuchMap{}}}

def step(s: Session, input: Input) -> Step:
  match s input:
    case TapeSession{a, n, +maps} OpenMap{to}:
      finish_open(find_map(maps, to), TapeSession{a, n, maps})
    case TapeSession{+a, n, maps} BoundToActive{k, op}:
      bound_target(Nat.is_eq(a, k), TapeSession{a, n, maps}, op)
