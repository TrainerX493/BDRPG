import Base
import ./statements/coplanar_types.bend as T
import ./statements/coplanar_exact.bend as A
import ./statements/coplanar_semantics.bend as S
import ./statements/coplanar_rational_reference.bend as R
import ./statements/coplanar_witnesses.bend as W
import ./proof_support_inset_box.bend as J
import ./proof_support_primitives.bend as P

def fixed_midpoint_is_off_plane() ->
    {S.on_plane(W.pair(), W.late_leg_midpoint()) == False{} : Bool}:
  {==}

def affine_midpoint_height_matches() ->
    {A.eq(J.height_of(S.affine(W.late_leg(), W.half_parameter())), J.height_of(W.late_leg_midpoint())) == True{} : Bool}:
  {==}

def same_affine_midpoint_height() ->
    R.Same(J.height_of(S.affine(W.late_leg(), W.half_parameter())), J.height_of(W.late_leg_midpoint())):
  P.eq_sound(J.height_of(S.affine(W.late_leg(), W.half_parameter())), J.height_of(W.late_leg_midpoint()), affine_midpoint_height_matches())

def actual_midpoint_is_off_plane() ->
    {S.on_plane(W.pair(), S.affine(W.late_leg(), W.half_parameter())) == False{} : Bool}:
  {==}
