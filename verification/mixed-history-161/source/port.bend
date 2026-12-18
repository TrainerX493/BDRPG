import Base

# M4 boundary types and immutable seed literals only.
type Profile is Data:
  Disjoint{}
  Shared18{}

type MapKey is Data:
  A{}
  B{}

type Facing is Data:
  North{}
  East{}
  South{}
  West{}

type Operation is Data:
  Height{millimeters: U32}
  SetStart{tile: U32}
  SetFacing{tile: U32, facing: Facing}
  Undo{}
  Redo{}

type Request is Data:
  Open{destination: MapKey}
  Intended{target: MapKey, operation: Operation}

# Intent is absent from the subject's dispatch input.
type Call is Data:
  Switch{destination: MapKey}
  OnCurrent{operation: Operation}

type Used is Data:
  UsedOpen{destination: MapKey}
  UsedOn{target: MapKey, operation: Operation}

type Outcome is Data:
  Opened{}
  Changed{}
  Unchanged{}
  OutOfRange{}
  NotStart{tile: U32}
  Moved{}
  Exhausted{}
  NoLocalTile{tile: U32}

type Receipt is Data:
  Said{used: Used, outcome: Outcome}

# Each tag denotes the fixed, untouched seed fields of one map.
type Payload is Data:
  DisjointA{}
  SharedA{}
  SeedB{}

type Authored is Data:
  Fields{payload: Payload, wall_mm: U32, start: U32, facing: Facing}

type FrameId is Data:
  FrameName{map: MapKey, input_ordinal: Nat}

type Revision is Data:
  RevisionName{map: MapKey, input_ordinal: Nat}

type Frame is Data:
  StoredFrame{id: FrameId, revision: Revision, data: Authored}

type MapView is Data:
  MapReadback{past_oldest: List<&2, Frame>, current: Frame,
    future_nearest: List<&2, Frame>, can_undo: Bool, can_redo: Bool}

type Snapshot is Data:
  Readback{opened: MapKey, map_a: MapView, map_b: MapView}

type Row is Data:
  StepRow{input: Request, before: Snapshot, receipt: Receipt, after: Snapshot}

type Episode is Data:
  OrderedEpisode{initial: Snapshot, rows: List<&2, Row>}

def payload_a(profile: Profile) -> Payload:
  match profile:
    case Disjoint{}:
      DisjointA{}
    case Shared18{}:
      SharedA{}

def initial_a(profile: Profile) -> Frame:
  StoredFrame{FrameName{A{}, 0n}, RevisionName{A{}, 0n},
    Fields{payload_a(profile), 3000, 7, East{}}}

def initial_b() -> Frame:
  StoredFrame{FrameName{B{}, 0n}, RevisionName{B{}, 0n},
    Fields{SeedB{}, 3000, 16, West{}}}
