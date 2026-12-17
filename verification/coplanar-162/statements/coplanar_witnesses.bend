import Base
import ./coplanar_types.bend as T
import ./coplanar_exact.bend as A
import ./coplanar_semantics.bend as S

# Base Word's head is the low bit. Never materialize these IDs as Nat values.
def bit64(i: Nat) -> Word(64n):
  match i:
    case 0n:
      Word.shl.put(64n, True{}, Word.zero(64n))
    case 1n+k:
      Word.shl(64n, bit64(k))

def common_high() -> Word(64n):
  Word.or(64n, bit64(53n), Word.or(64n, bit64(1n), bit64(0n)))

def example_frame() -> T.Frame:
  +one = Word.shl.put(8n, True{}, Word.zero(8n))
  map = Word.or(64n, bit64(2n), Word.or(64n, bit64(1n), bit64(0n)))
  T.Frame{[one], T.MapId{map}, [one]}

def pair() -> T.RectPair:
  a = {T.FloorRow{T.TileId{common_high()}, T.Signed{0n, 7n}, T.Signed{11n, 0n}, T.Signed{0n, 30n}} : T.FloorRow}
  b = {T.FloorRow{T.TileId{Word.or(64n, common_high(), bit64(48n))}, T.Signed{0n, 6n}, T.Signed{11n, 0n}, T.Signed{0n, 30n}} : T.FloorRow}
  T.RectPair{example_frame(), a, b, 2400n, 250n, 1200n}

def lift_z(p: T.Point) -> T.Point:
  T.Point{x, y, z} = p
  T.Point{x, y, A.plus(z, A.nat(600n))}

def detour() -> T.Route:
  +example = pair()
  +a = S.first_centre(example)
  +b = S.last_centre(example)
  S.address(example, [a, lift_z(a), lift_z(b), b])

def backtrack() -> T.Route:
  +example = pair()
  +a = S.first_centre(example)
  +b = S.last_centre(example)
  S.address(example, [a, b, a, b])

# Every address control keeps the same two authored floors and route vertices.
def straight() -> T.Route:
  +example = pair()
  S.address(example, [S.first_centre(example), S.last_centre(example)])

def alternate_octet() -> Word(8n):
  Word.shl(8n, Word.shl.put(8n, True{}, Word.zero(8n)))

def changed_world(k: T.Frame) -> T.Frame:
  T.Frame{_, m, snapshot} = k
  T.Frame{[alternate_octet()], m, snapshot}

def changed_snapshot(k: T.Frame) -> T.Frame:
  T.Frame{world, m, _} = k
  T.Frame{world, m, [alternate_octet()]}

def changed_map(k: T.Frame) -> T.Frame:
  T.Frame{world, T.MapId{m}, snapshot} = k
  T.Frame{world, T.MapId{Word.xor(64n, m, bit64(53n))}, snapshot}

def replace_world(r: T.Route) -> T.Route:
  T.Route{k, a, b, ps} = r
  T.Route{changed_world(k), a, b, ps}

def replace_snapshot(r: T.Route) -> T.Route:
  T.Route{k, a, b, ps} = r
  T.Route{changed_snapshot(k), a, b, ps}

def replace_map(r: T.Route) -> T.Route:
  T.Route{k, a, b, ps} = r
  T.Route{changed_map(k), a, b, ps}

def unrelated_tile() -> T.TileId:
  T.TileId{Word.or(64n, common_high(), bit64(49n))}

def replace_origin(r: T.Route) -> T.Route:
  T.Route{k, _, b, ps} = r
  T.Route{k, unrelated_tile(), b, ps}

def replace_destination(r: T.Route) -> T.Route:
  T.Route{k, a, _, ps} = r
  T.Route{k, a, unrelated_tile(), ps}

def swap_address_order(r: T.Route) -> T.Route:
  T.Route{k, a, b, ps} = r
  T.Route{k, b, a, ps}

# Literal mathematical witness coordinates. No coordinates are obtained from
# S, I, or A; S.address below attaches only the fixed IDs and frame.
def absolute_start() -> T.Point:
  T.Point{T.Frac{0n, 31213n, 0n}, T.Frac{0n, 7530n, 0n}, T.Frac{55223n, 0n, 0n}}

def absolute_end() -> T.Point:
  T.Point{T.Frac{0n, 26411n, 0n}, T.Frac{0n, 7530n, 0n}, T.Frac{55223n, 0n, 0n}}

def edge_centre() -> T.Point:
  T.Point{T.Frac{0n, 28000n, 0n}, T.Frac{0n, 7530n, 0n}, T.Frac{56423n, 0n, 0n}}

def touches_edge() -> T.Route:
  S.address(pair(), [absolute_start(), edge_centre(), absolute_end()])

def overhang_centre() -> T.Point:
  T.Point{T.Frac{0n, 28000n, 0n}, T.Frac{0n, 7530n, 0n}, T.Frac{112847n, 0n, 1n}}

def overhang_tip_x() -> T.Rat:
  T.Frac{0n, 28000n, 0n}

def overhang_tip_z() -> T.Rat:
  T.Frac{115249n, 0n, 1n}

def overhang_leg() -> T.Leg:
  T.Leg{absolute_start(), overhang_centre()}

def overhang() -> T.Route:
  S.address(pair(), [absolute_start(), overhang_centre(), absolute_end()])

def on_seam() -> T.Point:
  T.Point{T.Frac{0n, 28812n, 0n}, T.Frac{0n, 7530n, 0n}, T.Frac{55223n, 0n, 0n}}

def lifted() -> T.Point:
  T.Point{T.Frac{0n, 27612n, 0n}, T.Frac{0n, 7280n, 0n}, T.Frac{55223n, 0n, 0n}}

def late_leg() -> T.Leg:
  T.Leg{on_seam(), lifted()}

def late_hover() -> T.Route:
  S.address(pair(), [absolute_start(), on_seam(), lifted(), absolute_end()])

def late_leg_midpoint() -> T.Point:
  T.Point{T.Frac{0n, 28212n, 0n}, T.Frac{0n, 7405n, 0n}, T.Frac{55223n, 0n, 0n}}

def one_parameter() -> T.Rat:
  T.Frac{1n, 0n, 0n}

def half_parameter() -> T.Rat:
  T.Frac{1n, 0n, 1n}
