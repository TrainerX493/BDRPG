import Base

type MapId is Data:
  MapId{bits: Word(64n)}

type TileId is Data:
  TileId{bits: Word(64n)}

type Frame is Data:
  Frame{world: List<&2, Word(8n)>, map: MapId, snapshot: List<&2, Word(8n)>}

# The exact integer p - n. Multiple representations have the same value.
type Signed is Data:
  Signed{p: Nat, n: Nat}

# (p - n) / (1 + den_pred). Comparison is numeric, not record equality.
type Rat is Data:
  Frac{p: Nat, n: Nat, den_pred: Nat}

# x, z are doubled mm; y is tenths of a mm.
type Point is Data:
  Point{x: Rat, y: Rat, z: Rat}

type FloorRow is Data:
  FloorRow{id: TileId, x: Signed, z: Signed, e: Signed}

# The plane is e * (1 + elevation_pred).
# Two full squares use the same cell size and square-body width.
type RectPair is Data:
  RectPair{frame: Frame, from: FloorRow, to: FloorRow, cell_pred: Nat, elevation_pred: Nat, width_pred: Nat}

type Leg is Data:
  Leg{start: Point, end: Point}

type Route is Data:
  Route{frame: Frame, from: TileId, to: TileId, vertices: List<&2, Point>}

# WireFailure is the result of the external decoder, not a checked codec here.
type Query is Data:
  WireFailure{}
  Offer{pair: RectPair, route: Route}

type Gate is Data:
  BadInput{}
  NotPair{}
  WrongRoute{}
  PairReady{pair: RectPair, route: Route}

type Decision is Data:
  Malformed{}
  OutsidePair{}
  InvalidRoute{}
  Unsupported{}
  Accepted{}
