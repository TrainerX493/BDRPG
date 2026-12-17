import Base
import ./statements/coplanar_types.bend as T
import ./statements/coplanar_exact.bend as A
import ./statements/coplanar_interval.bend as I
import ./statements/coplanar_semantics.bend as S
import ./statements/coplanar_support_law.bend as F
import ./proof_support_nat.bend as N
import ./proof_support_identity.bend as H
import ./proof_support_seam_axes.bend as X
import ./proof_support_convex.bend as C
import ./proof_support_route_lifting.bend as L
import ./proof_support_local_equivalence.bend as J
import ./proof_canonical_classifier_exact.bend as E

def IsAccepted(d: T.Decision) -> Type:
  match d:
    case T.Accepted{}:
      Unit
    case _:
      Empty

def not_supported_is_not_accepted(eq: {T.Unsupported{} == T.Accepted{} : T.Decision}) -> Empty:
  %Equal.sym(T.Decision, T.Unsupported{}, T.Accepted{}, eq) : IsAccepted(_)
  Unit{}

def flag_from_accepted(flag: Bool, e: {I.vertices_result(flag) == T.Accepted{} : T.Decision}) ->
    {flag == True{} : Bool}:
  match flag:
    case True{}:
      {==}
    case False{}:
      Empty.absurd({False{} == True{} : Bool}, not_supported_is_not_accepted(e))

def accepted_from_flag(flag: Bool, yes: {flag == True{} : Bool}) ->
    {I.vertices_result(flag) == T.Accepted{} : T.Decision}:
  Equal.cong(Bool, T.Decision, v => I.vertices_result(v), flag, True{}, yes)

def FoldOutcome(-v: T.Decision) -> Type:
  Or({v == T.Accepted{} : T.Decision}, {v == T.Unsupported{} : T.Decision})

def outcome(pass: Bool) -> FoldOutcome(I.vertices_result(pass)):
  match pass:
    case True{}:
      Inl{{==}}
    case False{}:
      Inr{{==}}

def Explained(-d: T.Decision, gate: T.Gate) -> Type:
  match gate:
    case T.BadInput{}:
      {d == T.Malformed{} : T.Decision}
    case T.NotPair{}:
      {d == T.OutsidePair{} : T.Decision}
    case T.WrongRoute{}:
      {d == T.InvalidRoute{} : T.Decision}
    case T.PairReady{p, r}:
      Pair(({d == T.Accepted{} : T.Decision} -> F.WholeRationalFootprint(p, r)),
        Pair((F.WholeRationalFootprint(p, r) -> {d == T.Accepted{} : T.Decision}), FoldOutcome(d)))

def decision_of(+gate: T.Gate) -> Type:
  Explained(I.gate_result(gate), gate)

def route_forward(+p: T.RectPair, +r: T.Route, fits: {S.body_fits(p) == True{} : Bool}, near: {S.adjacent_pair(p) == True{} : Bool},
    accepted: {I.vertices_result(I.every_vertex(I.bounds(p), L.vertices(r))) == T.Accepted{} : T.Decision}) ->
    F.WholeRationalFootprint(p, r):
  +b = I.bounds(p)
  L.fold_forward(p, r, b, C.convex_bounds(b), J.square_from_bounds(p, fits, near),
    flag_from_accepted(I.every_vertex(b, L.vertices(r)), accepted))

def route_reverse(+p: T.RectPair, frame: T.Frame, from: T.TileId, to: T.TileId, +a: T.Point, +b: T.Point, +ps: List<&2, T.Point>,
    fits: {S.body_fits(p) == True{} : Bool}, near: {S.adjacent_pair(p) == True{} : Bool},
    footprint: F.WholeRationalFootprint(p, T.Route{frame, from, to, a <> b <> ps})) ->
    {I.vertices_result(I.every_vertex(I.bounds(p), a <> b <> ps)) == T.Accepted{} : T.Decision}:
  +bounds = I.bounds(p)
  accepted_from_flag(I.every_vertex(bounds, a <> b <> ps),
    L.fold_reverse_two(bounds, p, frame, from, to, a, b, ps, J.bounds_from_square(p, fits, near), footprint))

def ready_parts(+p: T.RectPair, +frame: T.Frame, +from: T.TileId, +to: T.TileId, +a: T.Point, +b: T.Point, +ps: List<&2, T.Point>,
    fits: X.Twice(S.body_fits(p)), near: X.Twice(S.adjacent_pair(p))) ->
    decision_of(T.PairReady{p, T.Route{frame, from, to, a <> b <> ps}}):
  (f, r) = fits
  (n, q) = near
  +route: T.Route = T.Route{frame, from, to, a <> b <> ps}
  (accepted => route_forward(p, route, f, n, accepted),
   (whole => route_reverse(p, frame, from, to, a, b, ps, r, q, whole),
    outcome(I.every_vertex(I.bounds(p), a <> b <> ps))))

def Enough(ps: List<&2, T.Point>) -> Type:
  match ps:
    case Con{_, Con{_, _}}:
      Unit
    case _:
      Empty

def endpoints_long(p: T.RectPair, ps: List<&2, T.Point>, yes: {S.endpoints(p, ps) == True{} : Bool}) -> Enough(ps):
  match ps:
    case Con{_, Con{_, _}}:
      Unit{}
    case Nil{}:
      N.false_not_true(yes)
    case Con{_, Nil{}}:
      N.false_not_true(yes)

def endpoints_flag(+p: T.RectPair, +r: T.Route, yes: {S.route_ok(p, r) == True{} : Bool}) ->
    {S.endpoints(p, L.vertices(r)) == True{} : Bool}:
  T.RectPair{key, T.FloorRow{src, _, _, _}, T.FloorRow{dst, _, _, _}, _, _, _} = p
  T.Route{present, a, b, ps} = r
  +identity = Bool.and(Bool.and(A.frame_equal(key, present), A.tile_equal(src, a)), A.tile_equal(dst, b))
  +tail = S.endpoints(p, ps)
  Pair.snd({identity == True{} : Bool}, {tail == True{} : Bool}, H.and_sound(identity, tail, yes))

def ready_after_length(+p: T.RectPair, +frame: T.Frame, +from: T.TileId, +to: T.TileId, ps: List<&2, T.Point>,
    enough: Enough(ps), fits: {S.body_fits(p) == True{} : Bool}, near: {S.adjacent_pair(p) == True{} : Bool}) ->
    decision_of(T.PairReady{p, T.Route{frame, from, to, ps}}):
  match ps:
    case Con{a, Con{b, tail}}:
      ready_parts(p, frame, from, to, a, b, tail, X.two_flags(S.body_fits(p), fits), X.two_flags(S.adjacent_pair(p), near))
    case Nil{}:
      Empty.absurd(decision_of(T.PairReady{p, T.Route{frame, from, to, ps}}), enough)
    case Con{a, Nil{}}:
      Empty.absurd(decision_of(T.PairReady{p, T.Route{frame, from, to, a <> []}}), enough)

def ready(+p: T.RectPair, +r: T.Route, fits: {S.body_fits(p) == True{} : Bool}, near: {S.adjacent_pair(p) == True{} : Bool},
    matched: {S.route_ok(p, r) == True{} : Bool}) -> decision_of(T.PairReady{p, r}):
  T.Route{frame, source, target, +ps} = r
  ready_after_length(p, frame, source, target, ps, endpoints_long(p, ps, endpoints_flag(p, r, matched)), fits, near)

def route_duty(p: T.RectPair, r: T.Route, test: Bool, e: {S.route_ok(p, r) == test : Bool},
    fits: {S.body_fits(p) == True{} : Bool}, near: {S.adjacent_pair(p) == True{} : Bool}) ->
    decision_of(S.route_gate(test, p, r)):
  match test:
    case False{}:
      {==}
    case True{}:
      ready(p, r, fits, near, e)

def eligible_duty(+p: T.RectPair, +r: T.Route, fit: Bool, joins: Bool,
    width: {S.body_fits(p) == fit : Bool}, near: {S.adjacent_pair(p) == joins : Bool}) ->
    decision_of(S.eligible_gate(p, r, fit, joins)):
  match fit joins:
    case False{} _:
      {==}
    case True{} False{}:
      {==}
    case True{} True{}:
      route_duty(p, r, S.route_ok(p, r), {==}, width, near)

def semantics_locally(q: T.Query) -> decision_of(S.classify(q)):
  match q:
    case T.WireFailure{}:
      {==}
    case T.Offer{+p, r}:
      eligible_duty(p, r, S.body_fits(p), S.adjacent_pair(p), {==}, {==})

def align_gates(q: T.Query, +state: T.Gate, e: {state == I.gate(q) : T.Gate}, verified: decision_of(state)) ->
    Explained(I.check(q), state):
  %e : Explained(I.gate_result(_), state)
  verified

def exact_target(-q: T.Query, state: T.Gate, evidence: Explained(I.check(q), state)) -> F.SupportDuty(q, state):
  match state:
    case T.BadInput{}:
      evidence
    case T.NotPair{}:
      evidence
    case T.WrongRoute{}:
      evidence
    case T.PairReady{_, _}:
      evidence

def support(+q: T.Query) -> F.SupportDuty(q, S.classify(q)):
  exact_target(q, S.classify(q), align_gates(q, S.classify(q), E.gate_agreement(q), semantics_locally(q)))

