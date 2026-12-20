import Base
import ./ui_port.bend as P
import ./ui_subject.bend as M
import ./ui_contract.bend as C
import ./b3_projection.bend as X
import ./gate.bend as G
import ./state.bend as F
import ./seam.bend as T
import ./signed_b3/approved/apply_port.bend as B
import ./signed_b3/approved/apply_subject.bend as BS
import ./signed_b3/approved/apply_contract.bend as S
import ./signed_b3/decision.bend as D

def entered_decision(bound: P.Binding, context: P.Context, height: P.Height,
    allowed: List<&2, Nat>, choice: P.Choice, before: P.Frame, cap: Nat, abstract_unsaved: Bool) -> P.Decision:
  P.AtDecision{bound, context, P.Interpreted{height}, allowed, choice, before, cap, abstract_unsaved}

def round_trip(request: P.Request) ->
    {X.from_offer(X.to_offer(request)) == request : P.Request}:
  match request:
    case P.Apply{P.Bound{_, _, _}, P.Millimetres{_}}:
      {==}

def OnlyIdle(choice: P.Choice) -> Type:
  match choice:
    case P.NoSelection{}:
      Unit
    case P.ChooseApply{}:
      Empty

def no_choice(e: {P.NoSelection{} == P.ChooseApply{} : P.Choice}) -> Empty:
  %e : OnlyIdle(_)
  Unit{}

def quiet(+d: P.Decision, -widget: P.Widget, affordance: C.Affordance(widget, d),
    not_committed: C.MustDispatch(d) -> Empty) -> C.U2Conforms(d, M.idle(widget, X.initial(d))):
  (affordance, (Inl{(not_committed, ({==}, ({==}, {==})))}, F.badge_sound(X.initial(d))))

# Re-establish independent facts from their decidable input conditions
# whenever a second consumer needs them. No affine proof value is duplicated.
def fork_yes(flag: Bool, -Fact: Type, yes: Fact,
    left: D.Decision(flag, Fact), right: D.Decision(flag, Fact)) -> Pair(Fact, Fact):
  match flag:
    case True{}:
      (left, right)
    case False{}:
      Empty.absurd(Pair(Fact, Fact), left(yes))

def fork_no(flag: Bool, -Fact: Type, no: Fact -> Empty,
    left: D.Decision(flag, Fact), right: D.Decision(flag, Fact)) -> Pair((Fact -> Empty), (Fact -> Empty)):
  match flag:
    case True{}:
      Empty.absurd(Pair((Fact -> Empty), (Fact -> Empty)), no(left))
    case False{}:
      (left, right)

def equal_pair(-A: Type, -left: A, -right: A, proof: {left == right : A}) ->
    Pair({left == right : A}, {left == right : A}):
  %proof : Pair({left == _ : A}, {left == _ : A})
  ({==}, {==})

def Qualified(d: P.Decision, -h: P.Height) -> Type:
  Pair(C.Allowed(d), C.UnequalValid(P.Interpreted{h}, d))

def zip_qualification(-d: P.Decision, -h: P.Height, permissions: Pair(C.Allowed(d), C.Allowed(d)),
    changes: Pair(C.UnequalValid(P.Interpreted{h}, d), C.UnequalValid(P.Interpreted{h}, d))) ->
    Pair(Qualified(d, h), Qualified(d, h)):
  (a, b) = permissions
  (c, e) = changes
  ((a, c), (b, e))

def fork_qualification(+d: P.Decision, +h: P.Height, claims: Qualified(d, h)) ->
    Pair(Qualified(d, h), Qualified(d, h)):
  (permission, change) = claims
  zip_qualification(d, h,
    fork_yes(M.allowed(G.binding_of(d), G.context_of(d)), C.Allowed(d), permission,
      G.allowed_reflection(d), G.allowed_reflection(d)),
    fork_yes(G.change_flag(d, h), C.UnequalValid(P.Interpreted{h}, d), change,
      G.change_reflection(d, h), G.change_reflection(d, h)))

def fork_qualification_more(+d: P.Decision, +h: P.Height, halves: Pair(Qualified(d, h), Qualified(d, h))) ->
    Pair(Qualified(d, h), Pair(Qualified(d, h), Qualified(d, h))):
  (head, tail) = halves
  (head, fork_qualification(d, h, tail))

def fork_disallowed(+d: P.Decision, no: C.Allowed(d) -> Empty) ->
    Pair((C.Allowed(d) -> Empty), (C.Allowed(d) -> Empty)):
  fork_no(M.allowed(G.binding_of(d), G.context_of(d)), C.Allowed(d), no,
    G.allowed_reflection(d), G.allowed_reflection(d))

def fork_disallowed_more(+d: P.Decision, halves: Pair((C.Allowed(d) -> Empty), (C.Allowed(d) -> Empty))) ->
    Pair((C.Allowed(d) -> Empty), Pair((C.Allowed(d) -> Empty), (C.Allowed(d) -> Empty))):
  (head, tail) = halves
  (head, fork_disallowed(d, tail))

def SignedFacts(+d: P.Decision, +h: P.Height) -> Type:
  -ep = T.episode(d, h)
  Pair(S.Current(ep), Pair(S.Prerequisites(ep), (S.EqualHeight(ep) -> Empty)))

def signed_from_two(+d: P.Decision, +h: P.Height, halves: Pair(Qualified(d, h), Qualified(d, h))) ->
    SignedFacts(d, h):
  ((ownership, _), (permitted, (member, different))) = halves
  (T.current(d, h, ownership), (T.prerequisites(d, h, permitted, member),
    e => T.unequal(d, h, different, e)))

def signed_facts(+d: P.Decision, +h: P.Height, qualified: Qualified(d, h)) -> SignedFacts(d, h):
  signed_from_two(d, h, fork_qualification(d, h, qualified))

def changed_observation(+d: P.Decision, +h: P.Height) -> B.Observation:
  T.expected(X.to_offer(T.request(d, h)), T.before_snapshot(d), T.cap_of(d))

def linked_receipt(+d: P.Decision, +h: P.Height, -after: P.Frame,
    facts: SignedFacts(d, h), conforms: S.A2Conforms(T.episode(d, h), changed_observation(d, h)),
    projected: C.ExactSignedChange(changed_observation(d, h), T.request(d, h), after)) ->
    C.SignedLink(d, h, T.request(d, h), after, changed_observation(d, h)):
  (current, (applicable, different)) = facts
  (current, (applicable, (different, (conforms, projected))))

def SelectedInput(bound: P.Binding, context: P.Context, height: P.Height,
    allowed: List<&2, Nat>, before: P.Frame, cap: Nat, abstract_unsaved: Bool) -> P.Decision:
  entered_decision(bound, context, height, allowed, P.ChooseApply{}, before, cap, abstract_unsaved)

def CarriedGoal(+d: P.Decision, +h: P.Height) -> Type:
  C.U2Conforms(d, M.handoff_result(T.request(d, h), changed_observation(d, h), X.initial(d)))

def SelectedGoal(+d: P.Decision, +h: P.Height) -> Type:
  C.U2Conforms(d, M.selected(T.request(d, h), d, h))

# Prove the ordered UI observation when the exact signed reply changes the
# height. The actual offer and Book survive projecting the publication.
def observed_parts(+bound: P.Binding, +context: P.Context, +h: P.Height,
    +permitted: List<&2, Nat>, +before: P.Frame, +cap: Nat, +abs: Bool,
    copies: Pair(Qualified(SelectedInput(bound, context, h, permitted, before, cap, abs), h),
      Pair(Qualified(SelectedInput(bound, context, h, permitted, before, cap, abs), h),
        Qualified(SelectedInput(bound, context, h, permitted, before, cap, abs), h))),
    signed_conforms: S.A2Conforms(T.episode(SelectedInput(bound, context, h, permitted, before, cap, abs), h),
      changed_observation(SelectedInput(bound, context, h, permitted, before, cap, abs), h))) ->
    CarriedGoal(SelectedInput(bound, context, h, permitted, before, cap, abs), h):
  match bound h:
    case P.Bound{_, _, _} P.Millimetres{_}:
      (affordance, (settlement, for_command)) = copies
      +d = SelectedInput(bound, context, h, permitted, before, cap, abs)
      +new_frame = F.changed_frame(before, h, abs, cap)
      signed = linked_receipt(d, h, new_frame, signed_facts(d, h, for_command), signed_conforms,
        ({==}, ({==}, F.projected_publication(before, h, abs, cap))))
      (affordance, (Inr{((settlement, {==}),
        ({==}, ({==}, ({==}, ({==}, (F.full_publication(before, h, abs, cap), signed))))))}, F.badge_sound(new_frame)))

def observed_change(+bound: P.Binding, +context: P.Context, +h: P.Height,
    +permitted: List<&2, Nat>, +before: P.Frame, +cap: Nat, +abs: Bool,
    qualified: Qualified(SelectedInput(bound, context, h, permitted, before, cap, abs), h),
    signed_conforms: S.A2Conforms(T.episode(SelectedInput(bound, context, h, permitted, before, cap, abs), h),
      changed_observation(SelectedInput(bound, context, h, permitted, before, cap, abs), h))) ->
    CarriedGoal(SelectedInput(bound, context, h, permitted, before, cap, abs), h):
  +d = SelectedInput(bound, context, h, permitted, before, cap, abs)
  observed_parts(bound, context, h, permitted, before, cap, abs,
    fork_qualification_more(d, h, fork_qualification(d, h, qualified)), signed_conforms)

def RawEquation(+d: P.Decision, +h: P.Height) -> Type:
  {BS.evaluate(T.episode(d, h)) == changed_observation(d, h) : B.Observation}

def from_equations(+bound: P.Binding, +context: P.Context, +h: P.Height,
    +permitted: List<&2, Nat>, +before: P.Frame, +cap: Nat, +abs: Bool,
    qualified: Qualified(SelectedInput(bound, context, h, permitted, before, cap, abs), h),
    equations: Pair(RawEquation(SelectedInput(bound, context, h, permitted, before, cap, abs), h),
      RawEquation(SelectedInput(bound, context, h, permitted, before, cap, abs), h))) ->
    SelectedGoal(SelectedInput(bound, context, h, permitted, before, cap, abs), h):
  (reduction, receipt) = equations
  +d = SelectedInput(bound, context, h, permitted, before, cap, abs)
  +ep = T.episode(d, h)
  +actual = T.request(d, h)
  +raw = changed_observation(d, h)
  %Equal.sym(B.Observation, BS.evaluate(ep), raw, reduction) :
    C.U2Conforms(d, M.handoff_result(actual, _, before))
  observed_change(bound, context, h, permitted, before, cap, abs, qualified,
    T.observed_sound(ep, raw, receipt))

def from_command_facts(+bound: P.Binding, +context: P.Context, +h: P.Height,
    +permitted: List<&2, Nat>, +before: P.Frame, +cap: Nat, +abs: Bool,
    qualified: Qualified(SelectedInput(bound, context, h, permitted, before, cap, abs), h),
    facts: SignedFacts(SelectedInput(bound, context, h, permitted, before, cap, abs), h)) ->
    SelectedGoal(SelectedInput(bound, context, h, permitted, before, cap, abs), h):
  (current, (applicable, different)) = facts
  +d = SelectedInput(bound, context, h, permitted, before, cap, abs)
  from_equations(bound, context, h, permitted, before, cap, abs, qualified,
    equal_pair(B.Observation, BS.evaluate(T.episode(d, h)), changed_observation(d, h),
      T.translated_exact(d, h, current, applicable, different)))

def selected_parts(+bound: P.Binding, +context: P.Context, +h: P.Height,
    +permitted: List<&2, Nat>, +before: P.Frame, +cap: Nat, +abs: Bool,
    halves: Pair(Qualified(SelectedInput(bound, context, h, permitted, before, cap, abs), h),
      Qualified(SelectedInput(bound, context, h, permitted, before, cap, abs), h))) ->
    SelectedGoal(SelectedInput(bound, context, h, permitted, before, cap, abs), h):
  (for_command, for_observation) = halves
  +d = SelectedInput(bound, context, h, permitted, before, cap, abs)
  from_command_facts(bound, context, h, permitted, before, cap, abs, for_observation,
    signed_facts(d, h, for_command))

def selected_change(+bound: P.Binding, +context: P.Context, +h: P.Height,
    +permitted: List<&2, Nat>, +before: P.Frame, +cap: Nat, +abs: Bool,
    qualified: Qualified(SelectedInput(bound, context, h, permitted, before, cap, abs), h)) ->
    SelectedGoal(SelectedInput(bound, context, h, permitted, before, cap, abs), h):
  +d = SelectedInput(bound, context, h, permitted, before, cap, abs)
  selected_parts(bound, context, h, permitted, before, cap, abs, fork_qualification(d, h, qualified))

def disabled_entered(+bound: P.Binding, +context: P.Context, +h: P.Height, +permitted: List<&2, Nat>,
    +choice: P.Choice, +before: P.Frame, +cap: Nat, +abs: Bool,
    guards: Pair(
      (C.UnequalValid(P.Interpreted{h}, entered_decision(bound, context, h, permitted, choice, before, cap, abs)) -> Empty),
      (C.UnequalValid(P.Interpreted{h}, entered_decision(bound, context, h, permitted, choice, before, cap, abs)) -> Empty))) ->
    C.U2Conforms(entered_decision(bound, context, h, permitted, choice, before, cap, abs), M.idle(P.Disabled{}, before)):
  (for_widget, for_history) = guards
  +d = entered_decision(bound, context, h, permitted, choice, before, cap, abs)
  -valid_type = C.UnequalValid(P.Interpreted{h}, d)
  quiet(d, P.Disabled{}, ready => D.reject_second(C.Allowed(d), valid_type, for_widget, ready),
    p => D.reject_first(C.Ready(d), C.Chosen(d), ready => D.reject_second(C.Allowed(d), valid_type, for_history, ready), p))

def valid_change(+bound: P.Binding, +context: P.Context, +h: P.Height,
    +permitted: List<&2, Nat>, +choice: P.Choice, +before: P.Frame, +cap: Nat, +abs: Bool,
    flag: Bool, allowed: C.Allowed(entered_decision(bound, context, h, permitted, choice, before, cap, abs)),
    valid: D.Decision(flag, C.UnequalValid(P.Interpreted{h},
      entered_decision(bound, context, h, permitted, choice, before, cap, abs)))) ->
    C.U2Conforms(entered_decision(bound, context, h, permitted, choice, before, cap, abs),
      M.on_valid_change(flag, choice, entered_decision(bound, context, h, permitted, choice, before, cap, abs), h)):
  match choice flag:
    case _ False{}:
      +d = entered_decision(bound, context, h, permitted, choice, before, cap, abs)
      -valid_type = C.UnequalValid(P.Interpreted{h}, d)
      disabled_entered(bound, context, h, permitted, choice, before, cap, abs,
        fork_no(G.change_flag(d, h), valid_type, valid, G.change_reflection(d, h), G.change_reflection(d, h)))
    case P.NoSelection{} True{}:
      +d = entered_decision(bound, context, h, permitted, choice, before, cap, abs)
      quiet(d, P.Enabled{}, (allowed, valid),
        p => D.reject_second(C.Ready(d), C.Chosen(d), no_choice, p))
    case P.ChooseApply{} True{}:
      selected_change(bound, context, h, permitted, before, cap, abs, (allowed, valid))

def on_allowed_sound(+d: P.Decision, allowed: C.Allowed(d)) ->
    C.U2Conforms(d, M.on_allowed(G.draft_of(d), G.choice_of(d), d)):
  match d:
    case P.AtDecision{_, _, P.NoHeight{}, _, _, _, _, _}:
      quiet(d, P.Disabled{}, ready => D.reject_second(C.Allowed(d), Empty, e => e, ready),
        p => D.reject_first(C.Ready(d), C.Chosen(d),
          ready => D.reject_second(C.Allowed(d), Empty, e => e, ready), p))
    case P.AtDecision{+bound, +context, P.Interpreted{+h}, +permitted, +choice, +before, +cap, +abs}:
      valid_change(bound, context, h, permitted, choice, before, cap, abs,
        G.change_flag(d, h), allowed, G.change_reflection(d, h))

def absent_sound(+d: P.Decision, guards: Pair((C.Allowed(d) -> Empty),
    Pair((C.Allowed(d) -> Empty), (C.Allowed(d) -> Empty)))) ->
    C.U2Conforms(d, M.idle(P.Absent{}, X.initial(d))):
  match d:
    case P.AtDecision{_, _, _, _, _, _, _, _}:
      (not_afforded, (not_allowed, not_dispatched)) = guards
      -valid = C.UnequalValid(G.draft_of(d), d)
      quiet(d, P.Absent{},
        (evidence => D.reject_first(C.Allowed(d), valid, not_afforded, evidence), not_allowed),
        p => D.reject_first(C.Ready(d), C.Chosen(d),
          evidence => D.reject_first(C.Allowed(d), valid, not_dispatched, evidence), p))

def decide_sound(+d: P.Decision, flag: Bool, owns: D.Decision(flag, C.Allowed(d))) ->
    C.U2Conforms(d, M.decide(flag, G.draft_of(d), G.choice_of(d), d)):
  match flag:
    case False{}:
      absent_sound(d, fork_disallowed_more(d, fork_disallowed(d, owns)))
    case True{}:
      on_allowed_sound(d, owns)

def prove(+d: P.Decision, -admitted: C.Admitted(d)) -> C.U2Conforms(d, M.evaluate(d)):
  match d:
    case P.AtDecision{+bound, +context, _, _, _, _, _, _}:
      decide_sound(d, M.allowed(bound, context), G.allowed_reflection(d))
