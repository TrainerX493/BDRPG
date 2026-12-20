import Base
import ./statements/coplanar_types.bend as T
import ./statements/coplanar_semantics.bend as S
import ./statements/coplanar_interval.bend as I
import ./statements/coplanar_support_law.bend as F
import ./statements/coplanar_witnesses.bend as W
import ./proof_support_named_gate.bend as M
import ./proof_support_witness_shape.bend as B
import ./proof_support_root_assembly.bend as K

def edge_route_matches_authored_endpoints() ->
    {S.route_ok(W.pair(), W.touches_edge()) == True{} : Bool}:
  {==}

def edge_gate() ->
    {S.classify(T.Offer{W.pair(), W.touches_edge()}) == T.PairReady{W.pair(), W.touches_edge()} : T.Gate}:
  M.classification_from_local_checks(W.pair(), W.touches_edge(), B.example_fits(), B.example_is_adjacent(),
    edge_route_matches_authored_endpoints())

def edge_check_result() ->
    {I.check(T.Offer{W.pair(), W.touches_edge()}) == T.Accepted{} : T.Decision}:
  {==}

def exact_closed_edge_case() -> F.AtEdgeWitness():
  ((edge_gate(), edge_check_result()),
   K.accepted_footprint(W.pair(), W.touches_edge(), edge_gate(), edge_check_result()))
