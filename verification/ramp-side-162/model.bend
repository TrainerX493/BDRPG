import Base
import ../coplanar-162/statements/coplanar_types.bend as T
import ../coplanar-162/statements/coplanar_exact.bend as A
import ./api.bend as D

def centre(cell: Nat, g: Nat) -> T.Rat:
  A.nat(Nat.mul(1n+Nat.double(g), cell))

def emit(+cell: Nat, +unit: Nat, +body: Nat, x: Nat, +z: Nat,
    landing_z: Nat, turn_e: Nat, crest_e: Nat, landing_e: Nat,
    id: T.TileId) -> D.RampResult:
  +cx = centre(cell, x)
  +cut = A.nat(Nat.add(Nat.mul(Nat.double(1n+z), cell), body))
  +base = Nat.mul(turn_e, unit)
  +high = A.plus(A.nat(base),
    T.Frac{Nat.mul(Nat.sub(Nat.mul(crest_e, unit), base), body), 0n,
      Nat.sub(Nat.double(cell), 1n)})
  +low = A.nat(Nat.mul(landing_e, unit))
  +before = {T.Point{cx, high, cut} : T.Point}
  +after = {T.Point{cx, low, cut} : T.Point}
  +goal = {T.Point{cx, low, centre(cell, landing_z)} : T.Point}
  D.Forward{[D.Span{T.Point{cx, high, centre(cell, z)}, before, True{}, False{}},
    D.Transfer{before, after},
    D.Span{after, goal, False{}, True{}}, D.Arrival{id, goal}]}

def gate(ok: Bool, cell: Nat, unit: Nat, body: Nat, x: Nat, z: Nat,
    landing_z: Nat, te: Nat, ce: Nat, le: Nat, id: T.TileId) -> D.RampResult:
  match ok:
    case True{}:
      emit(cell, unit, body, x, z, landing_z, te, ce, le, id)
    case False{}:
      D.Refused{}

# Narrow admission: two monotone eastward half-planes at turn,
# one unprofiled equal-authored-height neighbor to the south.
def rows(+cell: Nat, +unit: Nat, +w: Nat, toe: D.Floor, turn: D.Floor,
    crest: D.Floor, land: D.Floor, request: D.Request) -> D.RampResult:
  match toe turn crest land request:
    case D.Floor{_, tx, tz, te, True{}} D.Floor{bid, +bx, +bz, +be, True{}} D.Floor{_, cx, cz, +ce, False{}} D.Floor{+lid, lx, +lz, +le, False{}} D.Neighbor{src, dst}:
      gate(A.tile_equal(src, bid) && A.tile_equal(dst, lid) &&
        Nat.is_eq(1n+tx, bx) && Nat.is_eq(1n+bx, cx) &&
        Nat.is_eq(tz, bz) && Nat.is_eq(cz, bz) &&
        Nat.is_eq(lx, bx) && Nat.is_eq(1n+bz, lz) &&
        Nat.is_lt(te, be) && Nat.is_lt(be, ce) && Nat.is_eq(be, le) &&
        Nat.is_lt(0n, unit) && Nat.is_lt(0n, w) && Nat.is_lt(w, cell),
        cell, unit, w, bx, bz, lz, be, ce, le, lid)
    case _ _ _ _ _:
      D.Refused{}

def run(scene: D.Scene, request: D.Request) -> D.RampResult:
  match scene:
    case D.Scene{c, e, w, _, Con{a, Con{b, Con{d, Con{l, Nil{}}}}}}:
      rows(c, e, w, a, b, d, l, request)
    case _:
      D.Refused{}
