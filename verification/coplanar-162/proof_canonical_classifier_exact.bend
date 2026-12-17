import Base
import ./statements/coplanar_types.bend as T
import ./statements/coplanar_semantics.bend as S
import ./statements/coplanar_interval.bend as I
import ./proof_canonical_classify.bend as C
import ./proof_canonical_adjacency.bend as A
import ./proof_canonical_centres.bend as M
import ./proof_support_center_agreement.bend as G

def route_agreement(+p: T.RectPair, r: T.Route) -> {S.route_ok(p, r) == I.route_matches(p, r) : Bool}:
  M.routes_from_centres(p, r, G.centre_agreement(p))

def gate_agreement(q: T.Query) -> {S.classify(q) == I.gate(q) : T.Gate}:
  C.classification(q, p => A.adjacency(p), p => r => route_agreement(p, r))
