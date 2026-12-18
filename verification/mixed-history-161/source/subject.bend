import Base
import ./port.bend as K

# Subject: two stacks per map, all internal stack heads nearest to current.
# Neither the reference, admission, nor any expected results are imported.
type History is Data:
  Stacks{past_nearest: List<&2, K.Frame>, current: K.Frame,
    future_nearest: List<&2, K.Frame>}

type World is Data:
  Live{opened: K.MapKey, a: History, b: History}

type Draft is Data:
  Keep{outcome: K.Outcome}
  Branch{data: K.Authored}

type Local is Data:
  MapEffect{history: History, outcome: K.Outcome}

type Advance is Data:
  Advanced{after: World, receipt: K.Receipt}

def strip_intent(request: K.Request) -> K.Call:
  match request:
    case K.Open{destination}:
      K.Switch{destination}
    case K.Intended{_, operation}:
      K.OnCurrent{operation}

def local_tile(payload: K.Payload, +tile: U32) -> Bool:
  match payload:
    case K.DisjointA{}:
      Bool.or(U32.is_eq(tile, 7), U32.is_eq(tile, 9))
    case K.SharedA{}:
      Bool.or(U32.is_eq(tile, 7), U32.is_eq(tile, 18))
    case K.SeedB{}:
      Bool.or(U32.is_eq(tile, 16), U32.is_eq(tile, 18))

def same_direction(x: K.Facing, y: K.Facing) -> Bool:
  match x y:
    case K.North{} K.North{}:
      True{}
    case K.East{} K.East{}:
      True{}
    case K.South{} K.South{}:
      True{}
    case K.West{} K.West{}:
      True{}
    case _ _:
      False{}

def height_decision(valid: Bool, equal: Bool, proposed: K.Authored) -> Draft:
  match valid equal:
    case False{} _:
      Keep{K.OutOfRange{}}
    case True{} True{}:
      Keep{K.Unchanged{}}
    case True{} False{}:
      Branch{proposed}

def propose_height(current: K.Authored, +mm: U32) -> Draft:
  K.Fields{payload, old, start, facing} = current
  height_decision(Bool.and(U32.is_gt(mm, 2200), U32.is_le(mm, 100000)),
    U32.is_eq(old, mm), K.Fields{payload, mm, start, facing})

def start_decision(known: Bool, equal: Bool, tile: U32, proposed: K.Authored) -> Draft:
  match known equal:
    case False{} _:
      Keep{K.NoLocalTile{tile}}
    case True{} True{}:
      Keep{K.Unchanged{}}
    case True{} False{}:
      Branch{proposed}

def propose_start(current: K.Authored, +tile: U32) -> Draft:
  K.Fields{+payload, h, old, _} = current
  start_decision(local_tile(payload, tile), U32.is_eq(old, tile), tile,
    K.Fields{payload, h, tile, K.North{}})

def facing_decision(known: Bool, at_start: Bool, equal: Bool, tile: U32,
    proposed: K.Authored) -> Draft:
  match known at_start equal:
    case False{} _ _:
      Keep{K.NoLocalTile{tile}}
    case True{} False{} _:
      Keep{K.NotStart{tile}}
    case True{} True{} True{}:
      Keep{K.Unchanged{}}
    case True{} True{} False{}:
      Branch{proposed}

def propose_facing(current: K.Authored, +tile: U32, +new_facing: K.Facing) -> Draft:
  K.Fields{+payload, h, +start, old_facing} = current
  facing_decision(local_tile(payload, tile), U32.is_eq(start, tile),
    same_direction(old_facing, new_facing), tile, K.Fields{payload, h, start, new_facing})

def current_fields(history: History) -> K.Authored:
  Stacks{_, K.StoredFrame{_, _, data}, _} = history
  data

def record(draft: Draft, history: History, +key: K.MapKey, +row: Nat) -> Local:
  match draft:
    case Keep{outcome}:
      MapEffect{history, outcome}
    case Branch{data}:
      Stacks{past, present, _} = history
      frame = {K.StoredFrame{K.FrameName{key, row}, K.RevisionName{key, row}, data} : K.Frame}
      MapEffect{Stacks{present <> past, frame, Nil{}}, K.Changed{}}

def undo(history: History) -> Local:
  match history:
    case Stacks{Nil{}, current, future}:
      MapEffect{Stacks{Nil{}, current, future}, K.Exhausted{}}
    case Stacks{previous <> rest, current, future}:
      MapEffect{Stacks{rest, previous, current <> future}, K.Moved{}}

def redo(history: History) -> Local:
  match history:
    case Stacks{past, current, Nil{}}:
      MapEffect{Stacks{past, current, Nil{}}, K.Exhausted{}}
    case Stacks{past, current, next <> rest}:
      MapEffect{Stacks{current <> past, next, rest}, K.Moved{}}

def typed_local(+h: History, operation: K.Operation, key: K.MapKey, row: Nat) -> Local:
  match operation:
    case K.Height{mm}:
      record(propose_height(current_fields(h), mm), h, key, row)
    case K.SetStart{tile}:
      record(propose_start(current_fields(h), tile), h, key, row)
    case K.SetFacing{tile, facing}:
      record(propose_facing(current_fields(h), tile, facing), h, key, row)
    case K.Undo{}:
      undo(h)
    case K.Redo{}:
      redo(h)

def finish_a(effect: Local, b: History, operation: K.Operation) -> Advance:
  MapEffect{next_a, result} = effect
  Advanced{Live{K.A{}, next_a, b}, K.Said{K.UsedOn{K.A{}, operation}, result}}

def finish_b(effect: Local, a: History, operation: K.Operation) -> Advance:
  MapEffect{next_b, result} = effect
  Advanced{Live{K.B{}, a, next_b}, K.Said{K.UsedOn{K.B{}, operation}, result}}

# The caller cannot give this step the independently annotated target.
def dispatch(world: World, call: K.Call, row: Nat) -> Advance:
  match world call:
    case Live{_, a, b} K.Switch{+destination}:
      Advanced{Live{destination, a, b}, K.Said{K.UsedOpen{destination}, K.Opened{}}}
    case Live{K.A{}, a, b} K.OnCurrent{+operation}:
      finish_a(typed_local(a, operation, K.A{}, row), b, operation)
    case Live{K.B{}, a, b} K.OnCurrent{+operation}:
      finish_b(typed_local(b, operation, K.B{}, row), a, operation)

def read_map(history: History) -> K.MapView:
  Stacks{+past, current, +future} = history
  K.MapReadback{List.reverse(&2, K.Frame, past), current, future,
    Bool.not(List.is_empty(&2, K.Frame, past)), Bool.not(List.is_empty(&2, K.Frame, future))}

def snapshot(world: World) -> K.Snapshot:
  Live{opened, a, b} = world
  K.Readback{opened, read_map(a), read_map(b)}

def recorded_row(input: K.Request, before: World, settled: Advance) -> K.Row:
  Advanced{next, receipt} = settled
  K.StepRow{input, snapshot(before), receipt, snapshot(next)}

def next_world(settled: Advance) -> World:
  Advanced{next, _} = settled
  next

def observed_rows(inputs: List<&2, K.Request>, +before: World, +ordinal: Nat) ->
    List<&2, K.Row>:
  match inputs:
    case Nil{}:
      Nil{}
    case +request <> tail:
      +settled = {dispatch(before, strip_intent(request), ordinal) : Advance}
      recorded_row(request, before, settled) <> observed_rows(tail, next_world(settled), 1n+ordinal)

def actual_episode(profile: K.Profile, initial: K.MapKey, inputs: List<&2, K.Request>) ->
    K.Episode:
  +world = {Live{initial, Stacks{Nil{}, K.initial_a(profile), Nil{}},
    Stacks{Nil{}, K.initial_b(), Nil{}}} : World}
  K.OrderedEpisode{snapshot(world), observed_rows(inputs, world, 1n)}
