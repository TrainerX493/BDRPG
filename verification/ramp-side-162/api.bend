import Base
import ../coplanar-162/statements/coplanar_types.bend as T
import ../coplanar-162/statements/coplanar_exact.bend as A

type Floor is Data:
  Floor{id: T.TileId, gx: Nat, gz: Nat, level_tenths: Nat, smooth: Bool}

type Scene is Data:
  Scene{cell_mm: Nat, elevation_mm: Nat, body_mm: Nat, step_mm: Nat,
    floors: List<&2, Floor>}

type Request is Data:
  Neighbor{source: T.TileId, destination: T.TileId}

type RampEvent is Data:
  Span{start: T.Point, finish: T.Point, left_closed: Bool, right_closed: Bool}
  Transfer{first: T.Point, second: T.Point}
  Arrival{tile: T.TileId, point: T.Point}

type RampResult is Data:
  Refused{}
  Forward{events: List<&2, RampEvent>}

type Reading is Data:
  NoReading{}
  Normal{height: T.Rat}
  AtTransfer{first: T.Point, second: T.Point}

type Count is Data:
  RampZero{}
  One{reading: Reading}
  Multiple{}

def endpoint(order: Cmp, closed: Bool) -> Bool:
  match order:
    case LT{}:
      True{}
    case EQ{}:
      closed
    case GT{}:
      False{}

def present(ok: Bool, value: Reading) -> Count:
  match ok:
    case True{}:
      One{value}
    case False{}:
      RampZero{}

def contribution(event: RampEvent, +z: T.Rat) -> Count:
  match event:
    case Span{T.Point{x, +y, +a}, T.Point{u, v, +b}, left, right}:
      present(A.eq(x, u) && A.eq(y, v) &&
        endpoint(A.cmp(a, b), False{}) &&
        endpoint(A.cmp(a, z), left) && endpoint(A.cmp(z, b), right),
        Normal{y})
    case Transfer{+first, +second}:
      T.Point{_, _, hi_z} = first
      T.Point{_, _, lo_z} = second
      present(A.eq(hi_z, z) && A.eq(lo_z, z), AtTransfer{first, second})
    case Arrival{_, _}:
      RampZero{}

def merge(a: Count, b: Count) -> Count:
  match a b:
    case RampZero{} x:
      x
    case x RampZero{}:
      x
    case _ _:
      Multiple{}

def scan(events: List<&2, RampEvent>, +z: T.Rat) -> Count:
  match events:
    case Nil{}:
      RampZero{}
    case Con{first, rest}:
      merge(contribution(first, z), scan(rest, z))

def unique(c: Count) -> Reading:
  match c:
    case One{value}:
      value
    case _:
      NoReading{}

def observe(result: RampResult, z: T.Rat) -> Reading:
  match result:
    case Refused{}:
      NoReading{}
    case Forward{events}:
      unique(scan(events, z))
