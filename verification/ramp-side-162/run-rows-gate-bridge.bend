import Base
import ../coplanar-162/statements/coplanar_types.bend as T
import ../coplanar-162/statements/coplanar_exact.bend as A
import ./api.bend as D
import ./input.bend as F
import ./model.bend as M

# B: expose the same gate without deciding admission or specializing the request.
def ramp_r6_b_open_run_rows_gate(cell: Nat, unit: Nat, body: Nat, step: Nat,
    src: T.TileId, dst: T.TileId) ->
  {M.run(D.Scene{cell, unit, body, step,
      [F.toe(), F.turn(), F.crest(), F.landing()]}, D.Neighbor{src, dst})
    == M.gate(A.tile_equal(src, F.tile(27n)) && A.tile_equal(dst, F.tile(61n)) &&
        Nat.is_eq(1n+0n, 1n) && Nat.is_eq(1n+1n, 2n) &&
        Nat.is_eq(0n, 0n) && Nat.is_eq(0n, 0n) &&
        Nat.is_eq(1n, 1n) && Nat.is_eq(1n+0n, 1n) &&
        Nat.is_lt(0n, 6n) && Nat.is_lt(6n, 10n) && Nat.is_eq(6n, 6n) &&
        Nat.is_lt(0n, unit) && Nat.is_lt(0n, body) && Nat.is_lt(body, cell),
        cell, unit, body, 1n, 0n, 1n, 6n, 10n, 6n, F.tile(61n)) : D.RampResult}:
  {==}
