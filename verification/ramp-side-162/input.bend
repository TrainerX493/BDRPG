import Base
import ../coplanar-162/statements/coplanar_types.bend as T
import ./api.bend as D

def small_bits(n: Nat) -> Word(64n):
  match n:
    case 0n:
      Word.zero(64n)
    case 1n+k:
      Word.inc(64n, small_bits(k))

def tile(n: Nat) -> T.TileId:
  T.TileId{small_bits(n)}

def cell_mm() -> Nat:
  2000n

def elevation_mm() -> Nat:
  250n

def body_mm() -> Nat:
  500n

def toe() -> D.Floor:
  D.Floor{tile(11n), 0n, 0n, 0n, True{}}

def turn() -> D.Floor:
  D.Floor{tile(27n), 1n, 0n, 6n, True{}}

def crest() -> D.Floor:
  D.Floor{tile(43n), 2n, 0n, 10n, False{}}

def landing() -> D.Floor:
  D.Floor{tile(61n), 1n, 1n, 6n, False{}}

# One isolated scene: no boundary, extra surface, or generated exterior wall.
def scene() -> D.Scene:
  D.Scene{cell_mm(), elevation_mm(), body_mm(), 250n,
    [toe(), turn(), crest(), landing()]}

def request() -> D.Request:
  D.Neighbor{tile(27n), tile(61n)}
