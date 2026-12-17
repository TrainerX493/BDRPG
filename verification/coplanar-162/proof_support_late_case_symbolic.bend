import Base
import ./statements/coplanar_types.bend as T
import ./statements/coplanar_semantics.bend as S
import ./statements/coplanar_interval.bend as I
import ./statements/coplanar_support_law.bend as F
import ./statements/coplanar_witnesses.bend as W
import ./proof_support_witness_shape.bend as B
import ./proof_support_late_no_footprint.bend as N
import ./proof_support_late_literal_evidence.bend as G
import ./proof_support_named_gate.bend as M

def late_route_matches_authored_endpoints() -> {S.route_ok(W.pair(), W.late_hover()) == True{} : Bool}:
  {==}

def late_gate() ->
    {S.classify(T.Offer{W.pair(), W.late_hover()}) == T.PairReady{W.pair(), W.late_hover()} : T.Gate}:
  M.classification_from_local_checks(W.pair(), W.late_hover(), B.example_fits(), B.example_is_adjacent(),
    late_route_matches_authored_endpoints())

def late_check_result() -> {I.check(T.Offer{W.pair(), W.late_hover()}) == T.Unsupported{} : T.Decision}:
  M.reject_ready_using_semantics(W.pair(), W.late_hover(), late_gate(), p => N.late_hover_has_no_footprint(p))

def exact_late_hover_admission() -> F.AdmittedWitness(W.late_hover(), T.Unsupported{}):
  (late_gate(), late_check_result())

def exact_late_hover_case() -> Pair(F.UnsupportedWitness(W.late_hover()), F.LatePlaneEvidence()):
  ((exact_late_hover_admission(), footprint => N.late_hover_has_no_footprint(footprint)), G.exact_late_plane_evidence())
