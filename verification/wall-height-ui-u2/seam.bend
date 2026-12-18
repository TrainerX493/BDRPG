import Base
import ./ui_port.bend as P
import ./ui_contract.bend as C
import ./b3_projection.bend as X
import ./gate.bend as G
import ./signed_b3/approved/apply_port.bend as B
import ./signed_b3/approved/apply_subject.bend as BS
import ./signed_b3/approved/apply_contract.bend as S
import ./signed_b3/decision.bend as D
import ./signed_b3/outcomes.bend as O

def request(d: P.Decision, h: P.Height) -> P.Request:
  P.Apply{G.binding_of(d), h}

def episode(+d: P.Decision, +h: P.Height) -> B.Episode:
  X.command_episode(d, h, request(d, h))

def live_offer(+visible: P.OfferContext, +bound: P.Binding, +h: P.Height,
    e: {visible == P.LiveBinding{bound} : P.OfferContext}) ->
    S.Continuous(X.to_offer(P.Apply{bound, h}), X.logical_lifetime(visible, h)):
  %Equal.sym(P.OfferContext, visible, P.LiveBinding{bound}, e) :
    S.Continuous(X.to_offer(P.Apply{bound, h}), X.logical_lifetime(_, h))
  ({==}, {==})

def current(+d: P.Decision, +h: P.Height, allowed: C.Allowed(d)) ->
    S.Current(episode(d, h)):
  match d:
    case P.AtDecision{P.Bound{B.MapAddress{+project, +key}, +prompt, +epoch},
        P.Stable{_, _, +visible, _}, _, _, _, _, _, _}:
      (_, (_, (live, _))) = allowed
      ({==}, live_offer(visible, P.Bound{B.MapAddress{project, key}, prompt, epoch}, h, live))

def prerequisites(+d: P.Decision, -h: P.Height, allowed: C.Allowed(d), member: C.InSet(d, h)) ->
    S.Prerequisites(episode(d, h)):
  match d:
    case P.AtDecision{P.Bound{B.MapAddress{_, _}, _, _}, P.Stable{_, _, _, _}, _, _, _, _, _, _}:
      (_, (_, (_, editable))) = allowed
      (editable, member)

def unequal(+d: P.Decision, +h: P.Height, reject: C.SameHeight(d, h) -> Empty,
    eq: S.EqualHeight(episode(d, h))) -> Empty:
  match d h:
    case P.AtDecision{P.Bound{_, _, _}, P.Stable{_, _, _, _}, _, _, _,
        P.InProject{P.TargetMap{P.FullDungeon{P.Millimetres{+old}, _, _}, _, _, _, _, _, _, _}, _, _},
        _, _} P.Millimetres{+new}:
      reject(Equal.cong(Nat, P.Height, n => P.Millimetres{n}, old, new, Equal.sym(Nat, new, old, eq)))

# Resolve only the genuine current, permitted, unequal signed episode.
# Neither its output nor the UI dispatcher is an input premise.
def KnownEpisode(+shown: B.Offer, +before: B.Snapshot, editable: Bool,
    permitted: List<&2, Nat>, lifetime: List<&2, B.Context>, cap: Nat) -> B.Episode:
  B.OneOffer{shown, before, editable, permitted, B.Delivered{shown}, lifetime, cap}

def expected(+shown: B.Offer, before: B.Snapshot, cap: Nat) -> B.Observation:
  BS.eligible_result(False{}, shown, before, cap)

def exact_resolve(owned: Bool, legal: Bool, +shown: B.Offer, +before: B.Snapshot, +cap: Nat,
    owned_yes: {owned == True{} : Bool}, legal_yes: {legal == True{} : Bool},
    equal_no: {Nat.is_eq(BS.offer_height(shown), BS.prior_height(before)) == False{} : Bool}) ->
    {BS.resolve(owned, legal, shown, before, cap) == expected(shown, before, cap) : B.Observation}:
  %Equal.sym(Bool, owned, True{}, owned_yes) :
    {BS.resolve(_, legal, shown, before, cap) == expected(shown, before, cap) : B.Observation}
  %Equal.sym(Bool, legal, True{}, legal_yes) :
    {BS.resolve_current(_, shown, before, cap) == expected(shown, before, cap) : B.Observation}
  +same = Nat.is_eq(BS.offer_height(shown), BS.prior_height(before))
  %Equal.sym(Bool, same, False{}, equal_no) :
    {BS.eligible_result(_, shown, before, cap) == expected(shown, before, cap) : B.Observation}
  {==}

def checked_raw(+shown: B.Offer, +before: B.Snapshot, +editable: Bool,
    +permitted: List<&2, Nat>, +lifetime: List<&2, B.Context>, +cap: Nat,
    current_fact: S.Current(KnownEpisode(shown, before, editable, permitted, lifetime, cap)),
    ready: S.Prerequisites(KnownEpisode(shown, before, editable, permitted, lifetime, cap)),
    reject_equal: S.EqualHeight(KnownEpisode(shown, before, editable, permitted, lifetime, cap)) -> Empty) ->
    {BS.evaluate(KnownEpisode(shown, before, editable, permitted, lifetime, cap))
      == expected(shown, before, cap) : B.Observation}:
  match shown before:
    case B.HeldOffer{_, _, _, +value} B.Book{+old, _, _, _, _, _, _}:
      -ep = KnownEpisode(shown, before, editable, permitted, lifetime, cap)
      +owned = Bool.and(BS.same_offer(shown, shown), BS.all_live(shown, lifetime))
      +legal = Bool.and(editable, BS.in_values(value, permitted))
      exact_resolve(owned, legal, shown, before, cap,
        D.available_if(owned, S.Current(ep), D.delivered_decision(shown, shown, before, editable, permitted, lifetime, cap), current_fact),
        D.available_if(legal, S.Prerequisites(ep), D.legal_decision(shown, before, editable, permitted, B.Delivered{shown}, lifetime, cap), ready),
        G.unavailable_if(Nat.is_eq(value, old), S.EqualHeight(ep), D.nat_decision(value, old), reject_equal))

def before_snapshot(d: P.Decision) -> B.Snapshot:
  P.AtDecision{_, _, _, _, _, before, _, flag} = d
  X.snapshot(before, flag)

def cap_of(d: P.Decision) -> Nat:
  P.AtDecision{_, _, _, _, _, _, cap, _} = d
  cap

def translated_exact(+d: P.Decision, +h: P.Height,
    current_fact: S.Current(episode(d, h)),
    ready: S.Prerequisites(episode(d, h)),
    reject_equal: S.EqualHeight(episode(d, h)) -> Empty) ->
    {BS.evaluate(episode(d, h)) ==
      expected(X.to_offer(request(d, h)), before_snapshot(d), cap_of(d)) : B.Observation}:
  match d:
    case P.AtDecision{+bound, P.Stable{_, _, +visible, +editable}, _, +permitted, _, +before, +cap, +unsaved}:
      +shown = X.to_offer(P.Apply{bound, h})
      checked_raw(shown, X.snapshot(before, unsaved), editable, permitted, X.logical_lifetime(visible, h), cap,
        current_fact, ready, reject_equal)

def observed_sound(+ep: B.Episode, -readback: B.Observation,
    eq: {BS.evaluate(ep) == readback : B.Observation}) -> S.A2Conforms(ep, readback):
  %eq : S.A2Conforms(ep, _)
  O.prove_episode(ep)
