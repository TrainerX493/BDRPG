import Base
import ../coplanar-162/statements/coplanar_exact.bend as A
import ./api.bend as D
import ./input.bend as F
import ./model.bend as M
import ./specialization-data-d0.bend as S
import ./run-rows-gate-bridge.bend as B
import ./gate-shape-projection.bend as G

# Structural transport is proved with genuinely open erased endpoints.
# No Boolean or RampResult is inspected, and nothing is emitted here.
def ramp_r6_t3_projected_transport(
    -actual_scene: D.Scene, -b_scene: D.Scene,
    -actual_request: D.Request, -b_request: D.Request,
    -gate_out: D.RampResult,
    scene_eq: {actual_scene == b_scene : D.Scene},
    request_eq: {actual_request == b_request : D.Request},
    bridge: {M.run(b_scene, b_request) == gate_out : D.RampResult}) ->
  {G.ramp_gate_shape_view(M.run(actual_scene, actual_request))
    == G.ramp_gate_shape_view(gate_out) : G.RampGateShape}:
  %Equal.sym(D.Scene, actual_scene, b_scene, scene_eq) : {G.ramp_gate_shape_view(M.run(_, actual_request)) == G.ramp_gate_shape_view(gate_out) : G.RampGateShape}
  %Equal.sym(D.Request, actual_request, b_request, request_eq) : {G.ramp_gate_shape_view(M.run(b_scene, _)) == G.ramp_gate_shape_view(gate_out) : G.RampGateShape}
  Equal.cong(D.RampResult, G.RampGateShape, G.ramp_gate_shape_view,
    M.run(b_scene, b_request), gate_out, bridge)

# State the exact specialized B endpoint, retaining the unreduced guard.
# No checked-True guard proof or G true-branch equation is used in T3.
def ramp_r6_t3_projected_run_bridge() ->
  {G.ramp_gate_shape_view(M.run(F.scene(), F.request()))
    == G.ramp_gate_shape_view(M.gate(A.tile_equal(F.tile(27n), F.tile(27n)) && A.tile_equal(F.tile(61n), F.tile(61n)) &&
      Nat.is_eq(1n+0n, 1n) && Nat.is_eq(1n+1n, 2n) &&
      Nat.is_eq(0n, 0n) && Nat.is_eq(0n, 0n) &&
      Nat.is_eq(1n, 1n) && Nat.is_eq(1n+0n, 1n) &&
      Nat.is_lt(0n, 6n) && Nat.is_lt(6n, 10n) && Nat.is_eq(6n, 6n) &&
      Nat.is_lt(0n, 250n) && Nat.is_lt(0n, 500n) && Nat.is_lt(500n, 2000n),
      2000n, 250n, 500n, 1n, 0n, 1n, 6n, 10n, 6n, F.tile(61n))) : G.RampGateShape}:
  ramp_r6_t3_projected_transport(
    F.scene(), D.Scene{2000n, 250n, 500n, 250n,
      [F.toe(), F.turn(), F.crest(), F.landing()]},
    F.request(), D.Neighbor{F.tile(27n), F.tile(61n)},
    M.gate(A.tile_equal(F.tile(27n), F.tile(27n)) && A.tile_equal(F.tile(61n), F.tile(61n)) &&
      Nat.is_eq(1n+0n, 1n) && Nat.is_eq(1n+1n, 2n) &&
      Nat.is_eq(0n, 0n) && Nat.is_eq(0n, 0n) &&
      Nat.is_eq(1n, 1n) && Nat.is_eq(1n+0n, 1n) &&
      Nat.is_lt(0n, 6n) && Nat.is_lt(6n, 10n) && Nat.is_eq(6n, 6n) &&
      Nat.is_lt(0n, 250n) && Nat.is_lt(0n, 500n) && Nat.is_lt(500n, 2000n),
      2000n, 250n, 500n, 1n, 0n, 1n, 6n, 10n, 6n, F.tile(61n)),
    S.ramp_r6_d0_scene_args(), S.ramp_r6_d0_request_args(),
    B.ramp_r6_b_open_run_rows_gate(2000n, 250n, 500n, 250n, F.tile(27n), F.tile(61n)))
