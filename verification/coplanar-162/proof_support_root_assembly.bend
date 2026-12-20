import Base
import ./statements/coplanar_types.bend as T
import ./statements/coplanar_semantics.bend as S
import ./statements/coplanar_interval.bend as I
import ./statements/coplanar_support_law.bend as F
import ./proof_support_checked_core.bend as C
import ./proof_support_universal.bend as U

# Final construction is conditional on the exact approved witness type. This
# file supplies no witness by assumption and is not a full S candidate.
def from_checked_constituents(core: C.CheckedUniversalConstituents(), literals: F.SupportWitnesses()) -> F.Support162S():
  (per_query, (address, (arithmetic, projection))) = core
  (per_query, (address, (arithmetic, (projection, literals))))

def exact_support_when_witnesses_are_proved(literals: F.SupportWitnesses()) -> F.Support162S():
  from_checked_constituents(C.checked_universal_constituents(), literals)

def applicable(+p: T.RectPair, +r: T.Route, e: {S.classify(T.Offer{p, r}) == T.PairReady{p, r} : T.Gate}) ->
    F.SupportDuty(T.Offer{p, r}, T.PairReady{p, r}):
  %e : F.SupportDuty(T.Offer{p, r}, _)
  U.support(T.Offer{p, r})

def accepted_for_ready(-p: T.RectPair, -r: T.Route, duty: F.SupportDuty(T.Offer{p, r}, T.PairReady{p, r}),
    yes: {I.check(T.Offer{p, r}) == T.Accepted{} : T.Decision}) -> F.WholeRationalFootprint(p, r):
  (forward, _) = duty
  forward(yes)

def accepted_footprint(p: T.RectPair, r: T.Route, ready: {S.classify(T.Offer{p, r}) == T.PairReady{p, r} : T.Gate},
    accepted: {I.check(T.Offer{p, r}) == T.Accepted{} : T.Decision}) -> F.WholeRationalFootprint(p, r):
  accepted_for_ready(p, r, applicable(p, r, ready), accepted)

def missing_for_ready(p: T.RectPair, r: T.Route, duty: F.SupportDuty(T.Offer{p, r}, T.PairReady{p, r}),
    no: {I.check(T.Offer{p, r}) == T.Unsupported{} : T.Decision}, on: F.WholeRationalFootprint(p, r)) -> Empty:
  (_, (reverse, _)) = duty
  U.not_supported_is_not_accepted(
    Equal.trans(T.Decision, T.Unsupported{}, I.check(T.Offer{p, r}), T.Accepted{},
      Equal.sym(T.Decision, I.check(T.Offer{p, r}), T.Unsupported{}, no), reverse(on)))

def unsupported_has_no_footprint(+p: T.RectPair, +r: T.Route,
    ready: {S.classify(T.Offer{p, r}) == T.PairReady{p, r} : T.Gate},
    decision: {I.check(T.Offer{p, r}) == T.Unsupported{} : T.Decision}) ->
    (F.WholeRationalFootprint(p, r) -> Empty):
  on => missing_for_ready(p, r, applicable(p, r, ready), decision, on)
