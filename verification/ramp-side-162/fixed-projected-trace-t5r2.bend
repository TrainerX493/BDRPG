import Base
import ../coplanar-162/statements/coplanar_exact.bend as A
import ./input.bend as F
import ./model.bend as M
import ./admission-a.bend as P
import ./gate-shape-projection.bend as G
import ./projected-run-bridge-t3.bend as L
import ./expected-side-actual-id-t4r2.bend as R
import ./expected-shape-id-transport.bend as I

# Join real projected run -> projected gate -> same-ID literal -> independent literal.
# Both transitivity steps use the proved legs without rebuilding a result or choosing a branch.
def ramp_r6_t5r2_fixed_projected_trace() ->
  {G.ramp_gate_shape_view(M.run(F.scene(), F.request()))
    == G.RampGateShapeForward{Con{G.RampGateShapeSpan{True{}, False{}},
      Con{G.RampGateShapeTransfer{},
      Con{G.RampGateShapeSpan{False{}, True{}},
      Con{G.RampGateShapeArrival{P.adm_a_expected_landing_61()}, Nil{}}}}}} : G.RampGateShape}:
  Equal.trans(G.RampGateShape,
    G.ramp_gate_shape_view(M.run(F.scene(), F.request())),
    G.RampGateShapeForward{Con{G.RampGateShapeSpan{True{}, False{}},
      Con{G.RampGateShapeTransfer{},
      Con{G.RampGateShapeSpan{False{}, True{}},
      Con{G.RampGateShapeArrival{F.tile(61n)}, Nil{}}}}}},
    G.RampGateShapeForward{Con{G.RampGateShapeSpan{True{}, False{}},
      Con{G.RampGateShapeTransfer{},
      Con{G.RampGateShapeSpan{False{}, True{}},
      Con{G.RampGateShapeArrival{P.adm_a_expected_landing_61()}, Nil{}}}}}},
    Equal.trans(G.RampGateShape,
      G.ramp_gate_shape_view(M.run(F.scene(), F.request())),
      G.ramp_gate_shape_view(M.gate(
        A.tile_equal(F.tile(27n), F.tile(27n)) &&
        A.tile_equal(F.tile(61n), F.tile(61n)) &&
        Nat.is_eq(1n+0n, 1n) &&
        Nat.is_eq(1n+1n, 2n) &&
        Nat.is_eq(0n, 0n) &&
        Nat.is_eq(0n, 0n) &&
        Nat.is_eq(1n, 1n) &&
        Nat.is_eq(1n+0n, 1n) &&
        Nat.is_lt(0n, 6n) &&
        Nat.is_lt(6n, 10n) &&
        Nat.is_eq(6n, 6n) &&
        Nat.is_lt(0n, 250n) &&
        Nat.is_lt(0n, 500n) &&
        Nat.is_lt(500n, 2000n),
        2000n, 250n, 500n, 1n, 0n, 1n, 6n, 10n, 6n, F.tile(61n))),
      G.RampGateShapeForward{Con{G.RampGateShapeSpan{True{}, False{}},
        Con{G.RampGateShapeTransfer{},
        Con{G.RampGateShapeSpan{False{}, True{}},
        Con{G.RampGateShapeArrival{F.tile(61n)}, Nil{}}}}}},
      L.ramp_r6_t3_projected_run_bridge(), R.ramp_r6_t4r2_fixed_actual_id()),
    I.ramp_r6_expected_landing_shape_id_transport())
