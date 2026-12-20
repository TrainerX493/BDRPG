import Base
import ./prior_r3/port.bend as P
import ./domain.bend as D

# Compact literal encodings for the fixed authored, non-vacuity witness.
# These builders do not participate in arbitrary input or ID comparisons.
def bits32_small(n: Nat) -> Word(32n):
  match n:
    case 0n:
      Word.zero(32n)
    case 1n+k:
      Word.inc(32n, bits32_small(k))

def bit32(i: Nat) -> Word(32n):
  match i:
    case 0n:
      Word.shl.put(32n, True{}, Word.zero(32n))
    case 1n+k:
      Word.shl(32n, bit32(k))

def nonnegative_axis(n: Nat) -> U32:
  U32{Word.or(32n, bit32(31n), bits32_small(n))}

def negative_axis(one_less_than_magnitude: Nat) -> U32:
  U32{Word.not(32n, Word.or(32n, bit32(31n),
    bits32_small(one_less_than_magnitude)))}

def bits64_small(n: Nat) -> Word(64n):
  match n:
    case 0n:
      Word.zero(64n)
    case 1n+k:
      Word.inc(64n, bits64_small(k))

def bit64(i: Nat) -> Word(64n):
  match i:
    case 0n:
      Word.shl.put(64n, True{}, Word.zero(64n))
    case 1n+k:
      Word.shl(64n, bit64(k))

def start_id() -> P.TileId:
  P.TileId{bits64_small(23n)}

def entry_id() -> P.TileId:
  P.TileId{bits64_small(7n)}

def exit_id() -> P.TileId:
  P.TileId{bits64_small(61n)}

def present() -> D.TransitionId:
  D.TransitionId{bits64_small(19n)}

# 19 + 2^32. The high-bit-alias ID is absent, not a second Portal.
def absent_alias() -> D.TransitionId:
  D.TransitionId{Word.or(64n, bit64(32n), bits64_small(19n))}

def authored_with_edge(edge: D.SharedEdge) -> D.Snapshot:
  D.AuthoredMap{
    D.Floor{start_id(), P.Site{negative_axis(1n), nonnegative_axis(1n)}, D.Level{0n}},
    D.Floor{entry_id(), P.Site{nonnegative_axis(3n), negative_axis(1n)}, D.Level{4n}},
    D.Floor{exit_id(), P.Site{nonnegative_axis(4n), negative_axis(1n)}, D.Level{4n}},
    D.AuthoredPortal{present(), start_id(), entry_id()}, edge}

def authored() -> D.Snapshot:
  authored_with_edge(D.NoBoundary{})

def clear_premises() -> D.Given:
  D.Conditions{True{}, True{}, True{}, True{}, True{}, True{}}

def start_state() -> D.State:
  D.At{start_id()}

def portal_request() -> D.Key:
  D.Transition{present()}

def walk_request() -> D.Key:
  D.Neighbor{entry_id(), exit_id()}

def expected_trace() -> D.Trace:
  D.TwoSteps{
    D.Landed{D.Link{portal_request(), start_id(), entry_id(), D.ViaPortal{}},
      D.At{entry_id()}},
    D.Landed{D.Link{walk_request(), entry_id(), exit_id(), D.Walk{}},
      D.At{exit_id()}}}

def missing_request() -> D.Key:
  D.Transition{absent_alias()}

def expected_missing() -> D.Step:
  D.MissingLink{missing_request(), D.At{start_id()}}
