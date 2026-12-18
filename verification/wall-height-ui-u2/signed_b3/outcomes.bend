import Base
import ./approved/apply_port.bend as P
import ./approved/apply_subject.bend as M
import ./approved/apply_contract.bend as S
import ./decision.bend as D
import ./history.bend as H

# Data abbreviation only; it does not determine admission or outcome.
def submitted(shown: P.Offer, asked: P.Offer, before: P.Snapshot, editable: Bool,
    permitted: List<&2, Nat>, lifetime: List<&2, P.Context>, cap: Nat) -> P.Episode:
  P.OneOffer{shown, before, editable, permitted, P.Delivered{asked}, lifetime, cap}

def height_decision(+shown: P.Offer, +before: P.Snapshot, -editable: Bool,
    -permitted: List<&2, Nat>, -lifetime: List<&2, P.Context>, -cap: Nat) ->
    D.Decision(Nat.is_eq(M.offer_height(shown), M.prior_height(before)),
      S.EqualHeight(submitted(shown, shown, before, editable, permitted, lifetime, cap))):
  P.HeldOffer{_, _, _, value} = shown
  P.Book{old, _, _, _, _, _, _} = before
  D.nat_decision(value, old)

# These cases build the contract's independent sum branch and ordered trace
# propositions, rather than treating the dispatcher as an expected answer.
def finish_eligible(+shown: P.Offer, +before: P.Snapshot, -editable: Bool, -permitted: List<&2, Nat>,
    -lifetime: List<&2, P.Context>, +cap: Nat, same: Bool,
    live: S.Continuous(shown, lifetime),
    legal: S.Prerequisites(submitted(shown, shown, before, editable, permitted, lifetime, cap)),
    height: D.Decision(same, S.EqualHeight(submitted(shown, shown, before, editable, permitted, lifetime, cap)))) ->
    S.A2Conforms(submitted(shown, shown, before, editable, permitted, lifetime, cap),
      M.eligible_result(same, shown, before, cap)):
  match shown same:
    case P.HeldOffer{_, _, _, _} True{}:
      (p => {==}, (({==}, {==}),
        Inl{(({==}, live), Inl{(legal, Inl{(height, {==})})})}))
    case P.HeldOffer{_, _, _, +value} False{}:
      (p => {==}, (({==}, {==}),
        Inl{(({==}, live),
          Inl{(legal, Inr{(height, ({==}, ({==}, H.commit_sound(before, value, cap))))})})}))

def CurrentGoal(shown: P.Offer, +asked: P.Offer, +before: P.Snapshot, editable: Bool,
    permitted: List<&2, Nat>, lifetime: List<&2, P.Context>, +cap: Nat, legal: Bool) -> Type:
  S.A2Conforms(submitted(shown, asked, before, editable, permitted, lifetime, cap),
    M.resolve_current(legal, asked, before, cap))

def known_target(+shown: P.Offer, +before: P.Snapshot, -editable: Bool, -permitted: List<&2, Nat>,
    -lifetime: List<&2, P.Context>, +cap: Nat, legal: Bool,
    prerequisites: D.Decision(legal, S.Prerequisites(submitted(shown, shown, before, editable, permitted, lifetime, cap))),
    available: S.Prerequisites(submitted(shown, shown, before, editable, permitted, lifetime, cap)) ->
      {legal == True{} : Bool},
    live: S.Continuous(shown, lifetime)) -> CurrentGoal(shown, shown, before, editable, permitted, lifetime, cap, legal):
  match legal:
    case False{}:
      (available, ({==}, Inl{(({==}, live), Inr{(prerequisites, {==})})}))
    case True{}:
      finish_eligible(shown, before, editable, permitted, lifetime, cap,
        Nat.is_eq(M.offer_height(shown), M.prior_height(before)), live, prerequisites,
        height_decision(shown, before, editable, permitted, lifetime, cap))

# Rewriting with the independently proved address equality is what authorizes
# transferring from the actually selected offer to the displayed binding.
def matched_target(+shown: P.Offer, +asked: P.Offer, +before: P.Snapshot, -editable: Bool,
    -permitted: List<&2, Nat>, -lifetime: List<&2, P.Context>, +cap: Nat, legal: Bool,
    authorized: S.Current(submitted(shown, asked, before, editable, permitted, lifetime, cap)),
    prerequisites: D.Decision(legal, S.Prerequisites(submitted(shown, asked, before, editable, permitted, lifetime, cap))),
    available: S.Prerequisites(submitted(shown, asked, before, editable, permitted, lifetime, cap)) ->
      {legal == True{} : Bool}) -> CurrentGoal(shown, asked, before, editable, permitted, lifetime, cap, legal):
  match shown:
    case P.HeldOffer{_, _, _, _}:
      (bound_offer, live) = authorized
      %Equal.sym(P.Offer, asked, shown, bound_offer) : CurrentGoal(shown, _, before, editable, permitted, lifetime, cap, legal)
      known_target(shown, before, editable, permitted, lifetime, cap, legal, prerequisites, available, live)

def quiet(+episode: P.Episode, legal: Bool, stale: S.Current(episode) -> Empty,
    available: S.Prerequisites(episode) -> {legal == True{} : Bool}) ->
    S.A2Conforms(episode, P.Readback{legal, Nil{}, Nil{}}):
  match episode:
    case P.OneOffer{_, _, _, _, _, _, _}:
      (available, ({==}, Inr{(stale, ({==}, Inl{{==}}))}))

def delivered(+shown: P.Offer, +asked: P.Offer, +before: P.Snapshot, +editable: Bool,
    +permitted: List<&2, Nat>, +lifetime: List<&2, P.Context>, +cap: Nat, owned: Bool, legal: Bool,
    ownership: D.Decision(owned, S.Current(submitted(shown, asked, before, editable, permitted, lifetime, cap))),
    prerequisites: D.Decision(legal, S.Prerequisites(submitted(shown, asked, before, editable, permitted, lifetime, cap))),
    available: S.Prerequisites(submitted(shown, asked, before, editable, permitted, lifetime, cap)) ->
      {legal == True{} : Bool}) ->
    S.A2Conforms(submitted(shown, asked, before, editable, permitted, lifetime, cap),
      M.resolve(owned, legal, asked, before, cap)):
  match owned:
    case False{}:
      quiet(submitted(shown, asked, before, editable, permitted, lifetime, cap), legal, ownership, available)
    case True{}:
      matched_target(shown, asked, before, editable, permitted, lifetime, cap, legal, ownership, prerequisites, available)

def confirmed(+shown: P.Offer, +before: P.Snapshot, +editable: Bool, +permitted: List<&2, Nat>,
    confirmation: P.Confirmation, +lifetime: List<&2, P.Context>, +cap: Nat, legal: Bool,
    prerequisites: D.Decision(legal, S.Prerequisites(P.OneOffer{shown, before, editable, permitted, confirmation, lifetime, cap})),
    available: S.Prerequisites(P.OneOffer{shown, before, editable, permitted, confirmation, lifetime, cap}) ->
      {legal == True{} : Bool}) ->
    S.A2Conforms(P.OneOffer{shown, before, editable, permitted, confirmation, lifetime, cap},
      M.evaluate_confirmation(confirmation, legal, shown, before, lifetime, cap)):
  match confirmation:
    case P.NoAttempt{}:
      quiet(P.OneOffer{shown, before, editable, permitted, P.NoAttempt{}, lifetime, cap}, legal,
        p => D.reject_first(Empty, S.Continuous(shown, lifetime), e => e, p), available)
    case P.Delivered{+asked}:
      delivered(shown, asked, before, editable, permitted, lifetime, cap,
        Bool.and(M.same_offer(shown, asked), M.all_live(shown, lifetime)), legal,
        D.delivered_decision(shown, asked, before, editable, permitted, lifetime, cap), prerequisites, available)

def prove_episode(episode: P.Episode) -> S.A2Conforms(episode, M.evaluate(episode)):
  match episode:
    case P.OneOffer{+shown, +before, +editable, +permitted, +confirmation, +lifetime, +cap}:
      +legal = Bool.and(editable, M.in_values(M.offer_height(shown), permitted))
      confirmed(shown, before, editable, permitted, confirmation, lifetime, cap, legal,
        D.legal_decision(shown, before, editable, permitted, confirmation, lifetime, cap),
        D.available_if(legal, S.Prerequisites(episode),
          D.legal_decision(shown, before, editable, permitted, confirmation, lifetime, cap)))
