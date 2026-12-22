import Base
import ../portal-walk-162/model/prior_r3/port.bend as T
import ../portal-walk-162/model/domain.bend as D
import ../portal-walk-162/model/witnesses.bend as W
import ./subject.bend as S

# Tile IDs from the simultaneous-link Rust representative, encoded as words.
def a() -> T.TileId:
  T.TileId{W.bits64_small(23n)}

def b() -> T.TileId:
  T.TileId{W.bits64_small(7n)}

def c() -> T.TileId:
  T.TileId{W.bits64_small(61n)}

# Same low 32 bits (19). High words are 0, 1, and 2 respectively.
# Keep exact 64-bit constructors, not large unbounded Nat encodings.
def low_id() -> D.TransitionId:
  D.TransitionId{W.bits64_small(19n)}

def high_id() -> D.TransitionId:
  D.TransitionId{Word.or(64n, W.bit64(32n), W.bits64_small(19n))}

def missing_id() -> D.TransitionId:
  D.TransitionId{Word.or(64n, W.bit64(33n), W.bits64_small(19n))}

def lower_row() -> D.PortalRecord:
  D.AuthoredPortal{low_id(), a(), b()}

def higher_row() -> D.PortalRecord:
  D.AuthoredPortal{high_id(), a(), c()}

# Both actual rows are simultaneously present in either catalog.
def low_first() -> S.Catalog:
  S.TwoPortals{lower_row(), higher_row()}

def high_first() -> S.Catalog:
  S.TwoPortals{higher_row(), lower_row()}
