import Base
import ./statements/coplanar_types.bend as T
import ./statements/coplanar_semantics.bend as S
import ./statements/coplanar_interval.bend as I
import ./statements/coplanar_support_law.bend as F
import ./statements/coplanar_witnesses.bend as W
import ./proof_support_named_gate.bend as M
import ./proof_support_witness_shape.bend as B
import ./proof_support_root_assembly.bend as K

def overhang_route_matches_authored_endpoints() ->
    {S.route_ok(W.pair(), W.overhang()) == True{} : Bool}:
  {==}

def overhang_gate() ->
    {S.classify(T.Offer{W.pair(), W.overhang()}) == T.PairReady{W.pair(), W.overhang()} : T.Gate}:
  M.classification_from_local_checks(W.pair(), W.overhang(), B.example_fits(), B.example_is_adjacent(),
    overhang_route_matches_authored_endpoints())

def overhang_check_result() ->
    {I.check(T.Offer{W.pair(), W.overhang()}) == T.Unsupported{} : T.Decision}:
  {==}

def exact_overhang_rejection() -> F.UnsupportedWitness(W.overhang()):
  ((overhang_gate(), overhang_check_result()),
   K.unsupported_has_no_footprint(W.pair(), W.overhang(), overhang_gate(), overhang_check_result()))
