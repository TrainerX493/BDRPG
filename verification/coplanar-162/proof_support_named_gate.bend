import Base
import ./statements/coplanar_types.bend as T
import ./statements/coplanar_semantics.bend as S
import ./statements/coplanar_interval.bend as I
import ./statements/coplanar_support_law.bend as F
import ./proof_support_root_assembly.bend as K

def classification_from_local_checks(+p: T.RectPair, +r: T.Route,
    fits: {S.body_fits(p) == True{} : Bool}, adjacent: {S.adjacent_pair(p) == True{} : Bool},
    match_route: {S.route_ok(p, r) == True{} : Bool}) ->
    {S.classify(T.Offer{p, r}) == T.PairReady{p, r} : T.Gate}:
  %Equal.sym(Bool, S.body_fits(p), True{}, fits) : {S.eligible_gate(p, r, _, S.adjacent_pair(p)) == T.PairReady{p, r} : T.Gate}
  %Equal.sym(Bool, S.adjacent_pair(p), True{}, adjacent) : {S.eligible_gate(p, r, True{}, _) == T.PairReady{p, r} : T.Gate}
  %Equal.sym(Bool, S.route_ok(p, r), True{}, match_route) : {S.route_gate(_, p, r) == T.PairReady{p, r} : T.Gate}
  {==}

def reject_after_actual_counterexample(-d: T.Decision, -p: T.RectPair, -r: T.Route,
    yes: ({d == T.Accepted{} : T.Decision} -> F.WholeRationalFootprint(p, r)),
    outcome: Or({d == T.Accepted{} : T.Decision}, {d == T.Unsupported{} : T.Decision}),
    reject: F.WholeRationalFootprint(p, r) -> Empty) -> {d == T.Unsupported{} : T.Decision}:
  match outcome:
    case Inl{a}:
      Empty.absurd({d == T.Unsupported{} : T.Decision}, reject(yes(a)))
    case Inr{u}:
      u

def unsupported_from_footprint_counterexample(+p: T.RectPair, +r: T.Route,
    duty: F.SupportDuty(T.Offer{p, r}, T.PairReady{p, r}), reject: F.WholeRationalFootprint(p, r) -> Empty) ->
    {I.check(T.Offer{p, r}) == T.Unsupported{} : T.Decision}:
  (yes, (_, result)) = duty
  reject_after_actual_counterexample(I.check(T.Offer{p, r}), p, r, yes, result, reject)

def reject_ready_using_semantics(+p: T.RectPair, +r: T.Route, ready: {S.classify(T.Offer{p, r}) == T.PairReady{p, r} : T.Gate},
    reject: F.WholeRationalFootprint(p, r) -> Empty) -> {I.check(T.Offer{p, r}) == T.Unsupported{} : T.Decision}:
  unsupported_from_footprint_counterexample(p, r, K.applicable(p, r, ready), reject)
