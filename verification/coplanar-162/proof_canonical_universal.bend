import Base
import ./statements/coplanar_types.bend as T
import ./statements/coplanar_semantics.bend as S
import ./statements/coplanar_interval.bend as I
import ./statements/coplanar_order.bend as O
import ./statements/coplanar_canonical_law.bend as C
import ./statements/canonical_gate_proof.bend as G
import ./proof_support_identity.bend as D
import ./proof_canonical_centres.bend as X
import ./proof_canonical_classifier_exact.bend as E
import ./proof_canonical_route_context.bend as B
import ./proof_canonical_implies_support.bend as Iff
import ./proof_canonical_scan_to_ordered.bend as Forward
import ./proof_canonical_ordered_to_scan.bend as Back

def ReadyEvidence(g: T.Gate) -> Type:
  match g:
    case T.PairReady{p, r}:
      Pair({S.valid_pair(p) == True{} : Bool}, B.RouteTerminals(p, r))
    case _:
      Unit

def admitted_route(+p: T.RectPair, +r: T.Route, yes: {S.route_ok(p, r) == True{} : Bool}) -> B.RouteTerminals(p, r):
  B.terminal_guard(p, r, Equal.trans(Bool, I.route_matches(p, r), S.route_ok(p, r), True{},
    Equal.sym(Bool, S.route_ok(p, r), I.route_matches(p, r), E.route_agreement(p, r)), yes))

def readiness_route(ok: Bool, +p: T.RectPair, +r: T.Route, valid: {S.valid_pair(p) == True{} : Bool},
    actual: {S.route_ok(p, r) == ok : Bool}) -> ReadyEvidence(S.route_gate(ok, p, r)):
  match ok:
    case False{}:
      Unit{}
    case True{}:
      (valid, admitted_route(p, r, actual))

def readiness_gate(fits: Bool, adjacent: Bool, +p: T.RectPair, +r: T.Route,
    exact_width: {S.body_fits(p) == fits : Bool}, exact_neighbors: {S.adjacent_pair(p) == adjacent : Bool}) ->
    ReadyEvidence(S.eligible_gate(p, r, fits, adjacent)):
  match fits adjacent:
    case True{} True{}:
      readiness_route(S.route_ok(p, r), p, r,
        D.and_intro(S.body_fits(p), S.adjacent_pair(p), exact_width, exact_neighbors), {==})
    case True{} False{}:
      Unit{}
    case False{} _:
      Unit{}

def readiness(q: T.Query) -> ReadyEvidence(S.classify(q)):
  match q:
    case T.WireFailure{}:
      Unit{}
    case T.Offer{+p, +r}:
      readiness_gate(S.body_fits(p), S.adjacent_pair(p), p, r, {==}, {==})

def ready_directions(+p: T.RectPair, +r: T.Route, flags: Pair({S.valid_pair(p) == True{} : Bool}, {S.valid_pair(p) == True{} : Bool}),
    terms: B.RouteTerminals(p, r)) -> G.GateCanonical(T.PairReady{p, r}, T.PairReady{p, r}):
  (one, two) = flags
  (yes => Forward.scan_to_ordered(p, r, one, terms, yes), witness => Back.ordered_to_scan(p, r, two, witness))

def ready_canonical(+p: T.RectPair, +r: T.Route, facts: ReadyEvidence(T.PairReady{p, r})) ->
    G.GateCanonical(T.PairReady{p, r}, T.PairReady{p, r}):
  (valid, terms) = facts
  ready_directions(p, r, X.copies_true(S.valid_pair(p), valid), terms)

def aligned_canonical(g: T.Gate, facts: ReadyEvidence(g)) -> G.GateCanonical(g, g):
  match g:
    case T.BadInput{}:
      {==}
    case T.NotPair{}:
      {==}
    case T.WrongRoute{}:
      {==}
    case T.PairReady{p, r}:
      ready_canonical(p, r, facts)

def transport_to_implementation(-q: T.Query, -g: T.Gate, equality: {g == I.gate(q) : T.Gate},
    proof: G.GateCanonical(g, g)) -> G.GateCanonical(g, I.gate(q)):
  %equality : G.GateCanonical(g, _)
  proof

def canonical_match(-q: T.Query, g: T.Gate, proof: G.GateCanonical(g, I.gate(q))) -> C.CanonicalDuty(q, g):
  match g:
    case T.BadInput{}:
      proof
    case T.NotPair{}:
      proof
    case T.WrongRoute{}:
      proof
    case T.PairReady{_, _}:
      proof

def universal_query(+q: T.Query) -> C.QueryDuty(q):
  (canonical_match(q, S.classify(q),
     transport_to_implementation(q, S.classify(q), E.gate_agreement(q), aligned_canonical(S.classify(q), readiness(q)))),
   yes => Iff.accepted_if_canonical(q, yes))
