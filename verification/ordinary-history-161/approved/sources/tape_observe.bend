import Base
import ./tape_subject.bend as T

# The observer reads the candidate's stored tape. No expected-step import.
type Parts is Data:
  SplitTape{past_next: List<&2, T.Frame>, current: T.Frame, future_next: List<&2, T.Frame>}

type MapView is Data:
  ViewMap{key: Nat, door: U32, parts: Parts, can_undo: Bool, can_redo: Bool}

type Snapshot is Data:
  ViewSession{active: Nat, maps: List<&2, MapView>}

type Row is Data:
  TapeObservation{input: T.Input, before: Snapshot, decision: T.Feedback, after: Snapshot}

type Episode is Data:
  TapeEpisode{initial: Snapshot, rows: List<&2, Row>}

# Peeling the oldest frames onto a stack yields the correct next-first
# past. The unvisited suffix is already next-first for Redo.
def split_tape(frames: List<&2, T.Frame>, index: Nat, past: List<&2, T.Frame>) -> Maybe<&2, Parts>:
  match frames index:
    case current <> future 0n:
      Some{SplitTape{past, current, future}}
    case oldest <> rest 1n+i:
      split_tape(rest, i, oldest <> past)
    case Nil{} _:
      None{}

def read_map(+tape: T.MapTape) -> Maybe<&2, MapView>:
  T.StoredTape{k, door, frames, i} = tape
  do Maybe<&2, MapView>:
    parts : Parts <- split_tape(frames, i, Nil{})
    return ViewMap{k, door, parts, T.can_undo(tape), T.can_redo(tape)}

def read_maps(maps: List<&2, T.MapTape>) -> Maybe<&2, List<&2, MapView>>:
  match maps:
    case Nil{}:
      Some{Nil{}}
    case t <> rest:
      do Maybe<&2, List<&2, MapView>>:
        view : MapView <- read_map(t)
        peers : List<&2, MapView> <- read_maps(rest)
        return view <> peers

def read_state(s: T.Session) -> Maybe<&2, Snapshot>:
  T.TapeSession{a, _, maps} = s
  do Maybe<&2, Snapshot>:
    rows : List<&2, MapView> <- read_maps(maps)
    return ViewSession{a, rows}

def next_state(step: T.Step) -> T.Session:
  T.TapeStep{after, _} = step
  after

def read_row(input: T.Input, before: T.Session, step: T.Step) -> Maybe<&2, Row>:
  T.TapeStep{after, actual} = step
  do Maybe<&2, Row>:
    b : Snapshot <- read_state(before)
    a : Snapshot <- read_state(after)
    return TapeObservation{input, b, actual, a}

def prepend(row: Maybe<&2, Row>, tail: Maybe<&2, List<&2, Row>>) -> Maybe<&2, List<&2, Row>>:
  match row tail:
    case Some{r} Some{rs}:
      Some{r <> rs}
    case _ _:
      None{}

def read_steps(inputs: List<&2, T.Input>, +current: T.Session) -> Maybe<&2, List<&2, Row>>:
  match inputs:
    case Nil{}:
      Some{Nil{}}
    case +op <> rest:
      +result = {T.step(current, op) : T.Step}
      prepend(read_row(op, current, result), read_steps(rest, next_state(result)))

def from_start(start: Maybe<&2, T.Session>, inputs: List<&2, T.Input>) -> Maybe<&2, Episode>:
  match start:
    case None{}:
      None{}
    case Some{+s}:
      do Maybe<&2, Episode>:
        first : Snapshot <- read_state(s)
        later : List<&2, Row> <- read_steps(inputs, s)
        return TapeEpisode{first, later}

def observe_candidate(seed: T.Seed, inputs: List<&2, T.Input>) -> Maybe<&2, Episode>:
  from_start(T.start(seed), inputs)
