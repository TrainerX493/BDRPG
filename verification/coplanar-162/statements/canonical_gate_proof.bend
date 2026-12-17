import Base
import ./coplanar_types.bend as T
import ./coplanar_semantics.bend as S
import ./coplanar_interval.bend as I
import ./coplanar_order.bend as O
import ./coplanar_canonical_law.bend as C

def Truth(b: Bool) -> Type:
  match b:
    case False{}:
      Empty
    case True{}:
      Unit

def false_is_not_true(e: {False{} == True{} : Bool}) -> Empty:
  %Equal.sym(Bool, False{}, True{}, e) : Truth(_)
  Unit{}

# Use the two actual gates independently. Their equality is needed by the
# whole-query bridge below rather than assumed in the opened statement.
def GateCanonical(semantic: T.Gate, -scanned: T.Gate) -> Type:
  match semantic:
    case T.BadInput{}:
      {O.check_gate(scanned) == False{} : Bool}
    case T.NotPair{}:
      {O.check_gate(scanned) == False{} : Bool}
    case T.WrongRoute{}:
      {O.check_gate(scanned) == False{} : Bool}
    case T.PairReady{p, r}:
      Pair(
        ({O.check_gate(scanned) == True{} : Bool} -> C.OrderedAffine(p, r)),
        (C.OrderedAffine(p, r) -> {O.check_gate(scanned) == True{} : Bool}))

def GateDuty(-semantic: T.Gate, -scanned: T.Gate) -> Type:
  Pair(GateCanonical(semantic, scanned),
    ({O.check_gate(scanned) == True{} : Bool} ->
      {I.gate_result(scanned) == T.Accepted{} : T.Decision}))

def not_scanned(-d: T.Decision, impossible: {False{} == True{} : Bool}) ->
    {d == T.Accepted{} : T.Decision}:
  Empty.absurd({d == T.Accepted{} : T.Decision}, false_is_not_true(impossible))

def bad_input_duty() -> GateDuty(T.BadInput{}, T.BadInput{}):
  ({==}, e => not_scanned(T.Malformed{}, e))

def outside_pair_duty() -> GateDuty(T.NotPair{}, T.NotPair{}):
  ({==}, e => not_scanned(T.OutsidePair{}, e))

def wrong_route_duty() -> GateDuty(T.WrongRoute{}, T.WrongRoute{}):
  ({==}, e => not_scanned(T.InvalidRoute{}, e))

def aligned_gate_duty(g: T.Gate,
    ready: @p:T.RectPair -> @r:T.Route -> GateDuty(T.PairReady{p, r}, T.PairReady{p, r})) ->
    GateDuty(g, g):
  match g:
    case T.BadInput{}:
      bad_input_duty()
    case T.NotPair{}:
      outside_pair_duty()
    case T.WrongRoute{}:
      wrong_route_duty()
    case T.PairReady{p, r}:
      ready(p, r)

def QueryAt(-q: T.Query, -g: T.Gate) -> Type:
  Pair(C.CanonicalDuty(q, g),
       ({O.check(q) == True{} : Bool} -> {I.check(q) == T.Accepted{} : T.Decision}))

def attach_implementation(-q: T.Query, -g: T.Gate,
    implementation: {g == I.gate(q) : T.Gate}, proof: GateDuty(g, g)) ->
    GateDuty(g, I.gate(q)):
  %implementation : GateDuty(g, _)
  proof

def attach_query(-q: T.Query, g: T.Gate, proof: GateDuty(g, I.gate(q))) ->
    QueryAt(q, g):
  match g:
    case T.BadInput{}:
      proof
    case T.NotPair{}:
      proof
    case T.WrongRoute{}:
      proof
    case T.PairReady{_, _}:
      proof

def query_from_aligned_gate(-q: T.Query, +g: T.Gate,
    semantics: {g == S.classify(q) : T.Gate},
    implementation: {g == I.gate(q) : T.Gate},
    proof: GateDuty(g, g)) -> C.QueryDuty(q):
  %semantics : QueryAt(q, _)
  attach_query(q, g, attach_implementation(q, g, implementation, proof))

def malformed_wire_query() -> C.QueryDuty(T.WireFailure{}):
  bad_input_duty()
