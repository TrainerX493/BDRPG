import Base
import ../coplanar-162/statements/coplanar_types.bend as T
import ./input.bend as F
import ./admission-a.bend as P
import ./specialization-data-d0.bend as S
import ./gate-shape-projection.bend as G

# The existing independent expected list, specialized to its Forward arm.
# Nothing from the model result is used to calculate it.
def ramp_r6_expected_forward_shape_at_id(id: T.TileId) -> G.RampGateShape:
  G.ramp_gate_shape_expected(True{}, id)

# In D0 and A the typed Floor getter has the same definition.
# Keep the definitional change of getter separate from shape transport.
def ramp_r6_expected_shape_d0_landing_as_a_field() ->
  {P.adm_a_row_id(F.landing()) == F.tile(61n) : T.TileId}:
  S.ramp_r6_d0_landing_raw_id()

# The first ID is the actual authored landing field by D0, not a request ID.
# A15 supplies the independently specified full-width expected ID.
def ramp_r6_expected_landing_shape_id_transport() ->
  {G.ramp_gate_shape_expected(True{}, F.tile(61n))
    == G.ramp_gate_shape_expected(True{}, P.adm_a_expected_landing_61()) : G.RampGateShape}:
  Equal.cong(T.TileId, G.RampGateShape, ramp_r6_expected_forward_shape_at_id,
    F.tile(61n), P.adm_a_expected_landing_61(),
    Equal.trans(T.TileId, F.tile(61n), P.adm_a_row_id(F.landing()),
      P.adm_a_expected_landing_61(),
      Equal.sym(T.TileId, P.adm_a_row_id(F.landing()), F.tile(61n),
        ramp_r6_expected_shape_d0_landing_as_a_field()),
      P.ramp_r6_admission_a15_actual_landing_row_id()))
