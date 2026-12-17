import Base
import ./statements/coplanar_types.bend as T
import ./statements/coplanar_exact.bend as A
import ./statements/coplanar_semantics.bend as S
import ./statements/coplanar_rational_reference.bend as R
import ./statements/coplanar_support_law.bend as F
import ./statements/coplanar_witnesses.bend as W
import ./proof_support_point.bend as P
import ./proof_support_witness_shape.bend as B
import ./proof_support_late_plane_observation.bend as Y

def literal_midpoint_equality() ->
    {A.point_equal(S.affine(W.late_leg(), W.half_parameter()), W.late_leg_midpoint()) == True{} : Bool}:
  {==}

def reflected_literal_midpoint() ->
    R.SamePoint(S.affine(W.late_leg(), W.half_parameter()), W.late_leg_midpoint()):
  P.point_sound(S.affine(W.late_leg(), W.half_parameter()), W.late_leg_midpoint(), literal_midpoint_equality())

def exact_late_plane_evidence() -> F.LatePlaneEvidence():
  (B.late_source_leg(), (B.half_source_parameter(), (reflected_literal_midpoint(), Y.fixed_midpoint_is_off_plane())))
