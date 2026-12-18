import Base
import ./port.bend as P
import ./subject.bend as S

# Literal records for the approved elbow and i32 end-boundary cases.
# High IDs are two different 64-bit words; there is no Nat ID decoder.
def bit64(i: Nat) -> Word(64n):
  match i:
    case 0n:
      Word.shl.put(64n, True{}, Word.zero(64n))
    case 1n+k:
      Word.shl(64n, bit64(k))

def west_id() -> P.TileId:
  P.TileId{Word.or(64n, bit64(53n), bit64(2n))}

def join_id() -> P.TileId:
  P.TileId{Word.or(64n, bit64(53n), Word.or(64n, bit64(1n), bit64(0n)))}

# Used only for literal small IDs 7, 10, 20, 30 and 99 in these witnesses.
def small_bits(n: Nat) -> Word(64n):
  match n:
    case 0n:
      Word.zero(64n)
    case 1n+k:
      Word.inc(64n, small_bits(k))

def small_id(n: Nat) -> P.TileId:
  P.TileId{small_bits(n)}

def north_id() -> P.TileId:
  small_id(7n)

def bit32(i: Nat) -> Word(32n):
  match i:
    case 0n:
      Word.shl.put(32n, True{}, Word.zero(32n))
    case 1n+k:
      Word.shl(32n, bit32(k))

def axis_zero() -> U32:
  U32{bit32(31n)}

def axis_minus_one() -> U32:
  U32{Word.not(32n, bit32(31n))}

def axis_maximum() -> U32:
  U32{Word.not(32n, Word.zero(32n))}

def axis_before_maximum() -> U32:
  U32{Word.shl(32n, Word.not(32n, Word.zero(32n)))}

def axis_minimum() -> U32:
  U32{Word.zero(32n)}

def elbow() -> List<&2, P.Floor>:
  [P.Floor{west_id(), P.Site{axis_minus_one(), axis_zero()}},
   P.Floor{join_id(), P.Site{axis_zero(), axis_zero()}},
   P.Floor{north_id(), P.Site{axis_zero(), axis_minus_one()}}]

def ends() -> List<&2, P.Floor>:
  [P.Floor{small_id(10n), P.Site{axis_before_maximum(), axis_zero()}},
   P.Floor{small_id(20n), P.Site{axis_maximum(), axis_zero()}},
   P.Floor{small_id(30n), P.Site{axis_minimum(), axis_zero()}}]

def twice(+table: List<&2, P.Entry>, c: P.TileId, one: P.Key, two: P.Key) ->
    List<&2, P.Step>:
  +first = S.follow(table, c, one)
  [first, S.follow(table, P.current_after(first), two)]

def elbow_out() -> List<&2, P.Step>:
  twice(S.compile(elbow()), west_id(), P.Neighbor{west_id(), join_id()},
    P.Neighbor{join_id(), north_id()})

def elbow_return() -> List<&2, P.Step>:
  twice(S.compile(elbow()), north_id(), P.Neighbor{north_id(), join_id()},
    P.Neighbor{join_id(), west_id()})

def shortcut() -> P.Key:
  P.Neighbor{west_id(), north_id()}

def wrap_request() -> P.Key:
  P.Neighbor{small_id(20n), small_id(30n)}

def unknown_request() -> P.Key:
  P.Neighbor{small_id(99n), small_id(20n)}
