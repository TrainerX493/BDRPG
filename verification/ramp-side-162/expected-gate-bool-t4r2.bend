import Base
import ../coplanar-162/statements/coplanar_types.bend as T
import ./model.bend as M
import ./gate-shape-projection.bend as G

# Use explicit Bool congruence on the actual gate projection. Keep the gate's ID.
def ramp_r6_t4r2_bool_to_shape(
    -ok: Bool, cell: Nat, unit: Nat, body: Nat,
    x: Nat, z: Nat, landing_z: Nat, te: Nat, ce: Nat, le: Nat,
    id: T.TileId, ok_true: {ok == True{} : Bool}) ->
  {G.ramp_gate_shape_view(M.gate(ok, cell, unit, body, x, z, landing_z, te, ce, le, id))
    == G.RampGateShapeForward{Con{G.RampGateShapeSpan{True{}, False{}}, Con{G.RampGateShapeTransfer{}, Con{G.RampGateShapeSpan{False{}, True{}}, Con{G.RampGateShapeArrival{id}, Nil{}}}}}} : G.RampGateShape}:
  Equal.trans(G.RampGateShape,
    G.ramp_gate_shape_view(M.gate(ok, cell, unit, body, x, z, landing_z, te, ce, le, id)),
    G.ramp_gate_shape_view(M.gate(True{}, cell, unit, body, x, z, landing_z, te, ce, le, id)),
    G.RampGateShapeForward{Con{G.RampGateShapeSpan{True{}, False{}}, Con{G.RampGateShapeTransfer{}, Con{G.RampGateShapeSpan{False{}, True{}}, Con{G.RampGateShapeArrival{id}, Nil{}}}}}},
    Equal.cong(Bool, G.RampGateShape,
      q => G.ramp_gate_shape_view(M.gate(q, cell, unit, body, x, z, landing_z, te, ce, le, id)),
      ok, True{}, ok_true),
    G.ramp_r6_symbolic_gate_shape(True{}, cell, unit, body, x, z, landing_z, te, ce, le, id))
