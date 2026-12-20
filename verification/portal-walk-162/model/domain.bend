import Base
import ./prior_r3/port.bend as P

type TransitionId is Data:
  TransitionId{bits: Word(64n)}

# Level is an abstract equality label. It is not a metric height,
# body pose, or an adapter to a Rust elevation representation.
type Level is Data:
  Level{label: Nat}

type Floor is Data:
  Floor{id: P.TileId, site: P.Site, level: Level}

type PortalRecord is Data:
  AuthoredPortal{id: TransitionId, source: P.TileId, destination: P.TileId}

# The one authored B/C shared-edge tag carried by this projection.
# NoBoundary is absence of an authored boundary, not an authored Opening.
type SharedEdge is Data:
  NoBoundary{}
  Opening{}
  Wall{}
  Door{}

# Projection of one immutable authored map with three ordinary flat floors
# and one directed Portal. Keep the B/C edge tag; other boundaries are not
# represented. Omitting them does not require that the map lacks them.
type Snapshot is Data:
  AuthoredMap{start: Floor, entry: Floor, exit: Floor, jump: PortalRecord,
    shared_edge: SharedEdge}

# Given conditions for this gameplay slice; the model does not derive them.
type Given is Data:
  Conditions{stand_start: Bool, stand_entry: Bool, stand_exit: Bool,
    portal_endpoints: Bool, walk_clear: Bool, ordinary_play: Bool}

type Key is Data:
  Transition{id: TransitionId}
  Neighbor{source: P.TileId, destination: P.TileId}

type Travel is Data:
  ViaPortal{}
  Walk{}

type Selected is Data:
  Link{key: Key, source: P.TileId, destination: P.TileId, travel: Travel}

type State is Data:
  At{current: P.TileId}

# A missing link has no selected payload. State here is the actual
# retained state, not inferred from a request or the selected key.
type Step is Data:
  Landed{selected: Selected, next: State}
  MissingLink{request: Key, next: State}
  WrongOrigin{selected: Selected, next: State}

type Trace is Data:
  TwoSteps{first: Step, second: Step}

def tile(f: Floor) -> P.TileId:
  Floor{id, _, _} = f
  id

def site(f: Floor) -> P.Site:
  Floor{_, at, _} = f
  at

def source(row: Selected) -> P.TileId:
  Link{_, from, _, _} = row
  from

def destination(row: Selected) -> P.TileId:
  Link{_, _, to, _} = row
  to

def state_after(step: Step) -> State:
  match step:
    case Landed{_, next}:
      next
    case MissingLink{_, next}:
      next
    case WrongOrigin{_, next}:
      next
