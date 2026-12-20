import Base
import ./statements/coplanar_types.bend as T
import ./statements/coplanar_semantics.bend as S
import ./statements/coplanar_support_law.bend as F
import ./statements/coplanar_witnesses.bend as W
import ./proof_support_route_lifting.bend as L
import ./proof_support_witness_shape.bend as B
import ./proof_support_late_plane_observation.bend as Y

def foot_is_on_plane(-p: T.RectPair, -point: T.Point, covered: F.SquareOnUnion(p, point)) ->
    {S.on_plane(p, point) == True{} : Bool}:
  (on, _) = covered
  on

def late_hover_has_no_footprint(covered: F.WholeRationalFootprint(W.pair(), W.late_hover())) -> Empty:
  +t = W.half_parameter()
  +leg = W.late_leg()
  +foot = S.affine(leg, t)
  L.contradict(S.on_plane(W.pair(), foot), Y.actual_midpoint_is_off_plane(),
    foot_is_on_plane(W.pair(), foot, covered(1n, leg, t, B.late_source_leg(), B.half_source_parameter())))
