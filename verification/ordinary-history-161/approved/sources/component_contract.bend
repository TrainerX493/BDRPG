import Base

# Canonical no-Inspect component port. No state or outcome from either
# implementation contributes to the admission predicate.
type SeedMap is Data:
  InitMap{key: Nat, door_mm: U32, initial_mm: U32}

type Seed is Data:
  InitSession{opened: Nat, maps: List<&2, SeedMap>}

type Edit is Data:
  TypedHeight{millimeters: U32}
  TypedUndo{}
  TypedRedo{}

type Input is Data:
  SettledOpen{key: Nat}
  AlreadyActive{key: Nat, edit: Edit}

type FrameId is Data:
  LogicalFrame{serial: Nat}

type Revision is Data:
  DisplayedRevision{number: Nat}

type Frame is Data:
  HeightFrame{id: FrameId, revision: Revision, wall_mm: U32}

type MapView is Data:
  MapSnapshot{key: Nat, door_mm: U32, past_next: List<&2, Frame>, current: Frame,
    future_next: List<&2, Frame>, can_undo: Bool, can_redo: Bool}

type Snapshot is Data:
  ActiveSnapshot{open: Nat, maps: List<&2, MapView>}

type Invocation is Data:
  UsedOpen{key: Nat}
  UsedEdit{key: Nat, edit: Edit}
  NoInvocation{}

type Ineligible is Data:
  MissingMap{}
  OffActive{}
  BrokenTape{}

type Status is Data:
  Opened{}
  Changed{}
  UnchangedHeight{}
  InvalidHeight{}
  Undone{}
  Redone{}
  NoUndo{}
  NoRedo{}
  NotEligible{why: Ineligible}

type Decision is Data:
  Receipt{invocation: Invocation, status: Status}

type Row is Data:
  OrderedRow{requested: Input, before: Snapshot, decision: Decision, after: Snapshot}

type Episode is Data:
  OrderedEpisode{initial: Snapshot, rows: List<&2, Row>}

def known(roster: List<&2, SeedMap>, +k: Nat) -> Bool:
  match roster:
    case Nil{}:
      False{}
    case InitMap{key, _, _} <> rest:
      Bool.or(Nat.is_eq(key, k), known(rest, k))

def valid_roster(roster: List<&2, SeedMap>) -> Bool:
  match roster:
    case Nil{}:
      True{}
    case InitMap{k, +d, +h} <> +rest:
      Bool.and(U32.is_lt(0, d),
        Bool.and(U32.is_lt(d, h),
          Bool.and(U32.is_le(h, 100000),
            Bool.and(Bool.not(known(rest, k)), valid_roster(rest)))))

def admits_actions(inputs: List<&2, Input>, +roster: List<&2, SeedMap>, +active: Nat) -> Bool:
  match inputs:
    case Nil{}:
      True{}
    case SettledOpen{+k} <> rest:
      Bool.and(known(roster, k), admits_actions(rest, roster, k))
    case AlreadyActive{k, _} <> rest:
      Bool.and(Nat.is_eq(k, active), admits_actions(rest, roster, active))

def valid_seed(seed: Seed) -> Bool:
  InitSession{a, +maps} = seed
  Bool.and(valid_roster(maps), known(maps, a))

def admitted(+seed: Seed, inputs: List<&2, Input>) -> Bool:
  InitSession{a, maps} = seed
  Bool.and(valid_seed(seed), admits_actions(inputs, maps, a))

def map_data(~A: Data, ~B: Data, ~f: A -> B, items: List<&2, A>) -> List<&2, B>:
  match items:
    case Nil{}:
      Nil{}
    case a <> rest:
      f(a) <> map_data(A, B, f, rest)

def traverse(~A: Data, ~B: Data, ~f: A -> Maybe<&2, B>, items: List<&2, A>) ->
    Maybe<&2, List<&2, B>>:
  match items:
    case Nil{}:
      Some{Nil{}}
    case a <> rest:
      do Maybe<&2, List<&2, B>>:
        b : B <- f(a)
        tail : List<&2, B> <- traverse(A, B, f, rest)
        return b <> tail
