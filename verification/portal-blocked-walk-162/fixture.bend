import Base
import ../portal-walk-162/model/prior_r3/port.bend as P
import ../portal-walk-162/model/domain.bend as D
import ../portal-walk-162/model/witnesses.bend as W

# One authored scene, with two thicknesses of the same far-east wall.
# Logical coordinates are translated by +2 cells on both horizontal axes.
# Physical coordinates/lengths are in 50 mm units; whole levels pitch 5.
type Cell is Data:
  Cell{id: Nat, x: Nat, z: Nat, level: Nat}

type EastWall is Data:
  EastWall{id: Nat, owner: Nat, half_thickness: Nat}

type Dimensions is Data:
  Dimensions{half_cell: Nat, pitch: Nat, radius: Nat, body_height: Nat,
    wall_height: Nat}

type Scene is Data:
  Scene{start: Cell, entry: Cell, exit: Cell, portal: D.PortalRecord,
    wall: EastWall, dims: Dimensions}

def tile(id: Nat) -> P.TileId:
  P.TileId{W.bits64_small(id)}

def transition(id: Nat) -> D.TransitionId:
  D.TransitionId{W.bits64_small(id)}

def cell_id(f: Cell) -> P.TileId:
  Cell{id, _, _, _} = f
  tile(id)

def authored(half_thickness: Nat) -> Scene:
  Scene{Cell{23n, 0n, 3n, 0n}, Cell{7n, 5n, 0n, 4n},
    Cell{61n, 6n, 0n, 4n}, D.AuthoredPortal{transition(19n), tile(23n), tile(7n)},
    EastWall{43n, 61n, half_thickness}, Dimensions{20n, 5n, 16n, 36n, 60n}}

def thick() -> Scene:
  authored(8n)

def thin() -> Scene:
  authored(4n)

# Requests are independently supplied by the caller, not selected rows.
def ask_portal() -> D.Key:
  D.Transition{transition(19n)}

def ask_walk() -> D.Key:
  D.Neighbor{tile(7n), tile(61n)}
