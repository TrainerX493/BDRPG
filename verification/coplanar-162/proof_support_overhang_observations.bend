import Base
import ./statements/coplanar_types.bend as T
import ./statements/coplanar_exact.bend as A
import ./statements/coplanar_semantics.bend as S
import ./statements/coplanar_rational_reference.bend as R
import ./statements/coplanar_support_law.bend as F
import ./statements/coplanar_witnesses.bend as W
import ./proof_support_point.bend as P
import ./proof_support_witness_shape.bend as B

def at_one_compare() ->
    {A.point_equal(S.affine(W.overhang_leg(), W.one_parameter()), W.overhang_centre()) == True{} : Bool}:
  {==}

def exact_overhang_centre() ->
    R.SamePoint(S.affine(W.overhang_leg(), W.one_parameter()), W.overhang_centre()):
  P.point_sound(S.affine(W.overhang_leg(), W.one_parameter()), W.overhang_centre(), at_one_compare())

def offside_center_is_on_plane() -> {S.on_plane(W.pair(), W.overhang_centre()) == True{} : Bool}:
  {==}

def offside_center_is_on_last_floor() -> F.CentreOverFloor(W.overhang_centre()):
  {==}

def tip_belongs_to_authored_square() ->
    {S.square_has(W.pair(), W.overhang_centre(), W.overhang_tip_x(), W.overhang_tip_z()) == True{} : Bool}:
  {==}

def tip_is_not_on_first_floor() ->
    {S.first_has(W.pair(), W.overhang_tip_x(), W.overhang_tip_z()) == False{} : Bool}:
  {==}

def tip_is_not_on_last_floor() ->
    {S.last_has(W.pair(), W.overhang_tip_x(), W.overhang_tip_z()) == False{} : Bool}:
  {==}

def exact_tip_evidence() -> F.ExposedTipDuty(W.overhang_centre(), W.overhang_tip_x(), W.overhang_tip_z()):
  (tip_belongs_to_authored_square(), (tip_is_not_on_first_floor(), tip_is_not_on_last_floor()))

def exact_overhang_evidence() -> F.OverhangEvidence():
  (B.overhang_source_leg(), (B.one_source_parameter(), (exact_overhang_centre(),
    (offside_center_is_on_plane(), (offside_center_is_on_last_floor(), exact_tip_evidence())))))

