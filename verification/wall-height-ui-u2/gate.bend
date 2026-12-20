import Base
import ./ui_port.bend as P
import ./ui_subject.bend as M
import ./ui_contract.bend as C
import ./b3_projection.bend as X
import ./signed_b3/approved/apply_port.bend as B
import ./signed_b3/approved/apply_contract.bend as S
import ./signed_b3/decision.bend as D

# Use reflection at the Boolean/independent-fact seam, not an outcome table.
def neg_decision(flag: Bool, -Fact: Type, reflected: D.Decision(flag, Fact)) ->
    D.Decision(Bool.not(flag), (Fact -> Empty)):
  match flag:
    case False{}:
      reflected
    case True{}:
      no => no(reflected)

def unavailable_if(flag: Bool, -Fact: Type, reflected: D.Decision(flag, Fact),
    no: Fact -> Empty) -> {flag == False{} : Bool}:
  match flag:
    case False{}:
      {==}
    case True{}:
      Empty.absurd({True{} == False{} : Bool}, no(reflected))

def AddressEq(+a: B.Address, +b: B.Address) ->
    D.Decision(M.same_address(a, b), {a == b : B.Address}):
  match a b:
    case B.MapAddress{_, _} B.MapAddress{_, _}:
      D.address_decision(a, b)

def BindingFields(a: P.Binding, b: P.Binding) -> Type:
  P.Bound{aa, ap, ae} = a
  P.Bound{ba, bp, be} = b
  Pair({aa == ba : B.Address}, Pair({ap == bp : Nat}, {ae == be : Nat}))

def binding_from_fields(+a: P.Binding, +b: P.Binding, fields: BindingFields(a, b)) ->
    {a == b : P.Binding}:
  match a b:
    case P.Bound{aa, ap, ae} P.Bound{ba, bp, be}:
      (addr, (prompt, epoch)) = fields
      %addr : {a == P.Bound{_, bp, be} : P.Binding}
      %prompt : {a == P.Bound{aa, _, be} : P.Binding}
      %epoch : {a == P.Bound{aa, ap, _} : P.Binding}
      {==}

def binding_refl(+a: P.Binding) -> BindingFields(a, a):
  match a:
    case P.Bound{_, _, _}:
      ({==}, ({==}, {==}))

def binding_fields(+a: P.Binding, -b: P.Binding, e: {a == b : P.Binding}) -> BindingFields(a, b):
  %e : BindingFields(a, _)
  binding_refl(a)

def binding_eq(+a: P.Binding, +b: P.Binding) ->
    D.Decision(M.same_binding(a, b), {a == b : P.Binding}):
  match a b:
    case P.Bound{+aa, +ap, +ae} P.Bound{+ba, +bp, +be}:
      D.convert(M.same_binding(a, b), BindingFields(a, b), {a == b : P.Binding},
        e => binding_from_fields(a, b, e), e => binding_fields(a, b, e),
        D.and_decision(M.same_address(aa, ba), Bool.and(Nat.is_eq(ap, bp), Nat.is_eq(ae, be)),
          {aa == ba : B.Address}, Pair({ap == bp : Nat}, {ae == be : Nat}),
          AddressEq(aa, ba),
          D.and_decision(Nat.is_eq(ap, bp), Nat.is_eq(ae, be), {ap == bp : Nat}, {ae == be : Nat},
            D.nat_decision(ap, bp), D.nat_decision(ae, be))))

def OnlyAbsent(status: P.OfferContext) -> Type:
  match status:
    case P.NoLiveOffer{}:
      Unit
    case P.LiveBinding{_}:
      Empty

def no_live(-bound: P.Binding, e: {P.NoLiveOffer{} == P.LiveBinding{bound} : P.OfferContext}) -> Empty:
  %e : OnlyAbsent(_)
  Unit{}

def binding_or(other: P.Binding, status: P.OfferContext) -> P.Binding:
  match status:
    case P.NoLiveOffer{}:
      other
    case P.LiveBinding{bound}:
      bound

def visible_eq(+visible: P.OfferContext, +bound: P.Binding) ->
    D.Decision(M.same_live(visible, bound), {visible == P.LiveBinding{bound} : P.OfferContext}):
  match visible:
    case P.NoLiveOffer{}:
      e => no_live(bound, e)
    case P.LiveBinding{+got}:
      D.convert(M.same_live(visible, bound), {got == bound : P.Binding},
        {visible == P.LiveBinding{bound} : P.OfferContext},
        e => Equal.cong(P.Binding, P.OfferContext, b => P.LiveBinding{b}, got, bound, e),
        e => Equal.cong(P.OfferContext, P.Binding, v => binding_or(bound, v),
          visible, P.LiveBinding{bound}, e),
        binding_eq(got, bound))

def rotate(-A: Type, -B0: Type, -C0: Type, -D0: Type,
    evidence: Pair(D0, Pair(A, Pair(B0, C0)))) -> Pair(A, Pair(B0, Pair(C0, D0))):
  (d, (a, (b, c))) = evidence
  (a, (b, (c, d)))

def unrotate(-A: Type, -B0: Type, -C0: Type, -D0: Type,
    evidence: Pair(A, Pair(B0, Pair(C0, D0)))) -> Pair(D0, Pair(A, Pair(B0, C0))):
  (a, (b, (c, d))) = evidence
  (d, (a, (b, c)))

def binding_of(d: P.Decision) -> P.Binding:
  P.AtDecision{bound, _, _, _, _, _, _, _} = d
  bound

def context_of(d: P.Decision) -> P.Context:
  P.AtDecision{_, context, _, _, _, _, _, _} = d
  context

def draft_of(d: P.Decision) -> P.Draft:
  P.AtDecision{_, _, draft, _, _, _, _, _} = d
  draft

def choice_of(d: P.Decision) -> P.Choice:
  P.AtDecision{_, _, _, _, choice, _, _, _} = d
  choice

def allowed_reflection(+d: P.Decision) ->
    D.Decision(M.allowed(binding_of(d), context_of(d)), C.Allowed(d)):
  match d:
    case P.AtDecision{P.Bound{B.MapAddress{+owner, +map_id}, +prompt_id, +epoch}, P.Stable{+project, +active, +visible, +editable}, _, _, _, _, _, _}:
      +addr = {B.MapAddress{owner, map_id} : B.Address}
      +bound = {P.Bound{addr, prompt_id, epoch} : P.Binding}
      -a = {project == owner : Nat}
      -b = {active == addr : B.Address}
      -c = {visible == P.LiveBinding{bound} : P.OfferContext}
      -e = {editable == True{} : Bool}
      +actor = Nat.is_eq(project, owner)
      +target = M.same_address(active, addr)
      +prompt = M.same_live(visible, bound)
      +bound_ok = Bool.and(target, prompt)
      +context_ok = Bool.and(actor, bound_ok)
      D.convert(M.allowed(bound, P.Stable{project, active, visible, editable}),
        Pair(e, Pair(a, Pair(b, c))), C.Allowed(d),
        x => rotate(a, b, c, e, x), x => unrotate(a, b, c, e, x),
        D.and_decision(editable, context_ok, e, Pair(a, Pair(b, c)),
          D.bool_decision(editable),
          D.and_decision(actor, bound_ok, a, Pair(b, c), D.nat_decision(project, owner),
            D.and_decision(target, prompt, b, c, AddressEq(active, addr), visible_eq(visible, bound)))))

def membership(+height: Nat, +permitted: List<&2, Nat>) ->
    D.Decision(M.permits(height, permitted), S.Member(height, permitted)):
  match permitted:
    case Nil{}:
      e => e
    case +head <> +tail:
      D.or_decision(Nat.is_eq(height, head), M.permits(height, tail),
        {height == head : Nat}, S.Member(height, tail),
        D.nat_decision(height, head), membership(height, tail))

def height_eq(+a: P.Height, +b: P.Height) ->
    D.Decision(Nat.is_eq(X.mm(a), X.mm(b)), {a == b : P.Height}):
  match a b:
    case P.Millimetres{+x} P.Millimetres{+y}:
      D.convert(Nat.is_eq(x, y), {x == y : Nat}, {a == b : P.Height},
        e => Equal.cong(Nat, P.Height, n => P.Millimetres{n}, x, y, e),
        e => Equal.cong(P.Height, Nat, X.mm, a, b, e),
        D.nat_decision(x, y))

def old_height(d: P.Decision) -> P.Height:
  X.wall(X.dungeon(X.initial(d)))

def values_of(d: P.Decision) -> List<&2, Nat>:
  P.AtDecision{_, _, _, allowed, _, _, _, _} = d
  allowed

def change_flag(+d: P.Decision, +h: P.Height) -> Bool:
  Bool.and(M.permits(X.mm(h), values_of(d)), Nat.is_ne(X.mm(h), X.mm(old_height(d))))

def change_reflection(+d: P.Decision, +h: P.Height) ->
    D.Decision(change_flag(d, h), C.UnequalValid(P.Interpreted{h}, d)):
  match d:
    case P.AtDecision{_, _, _, +permitted, _, _, _, _}:
      +old = old_height(d)
      -same = C.SameHeight(d, h)
      +equal = Nat.is_eq(X.mm(h), X.mm(old))
      reversed = D.convert(equal, {h == old : P.Height}, same,
        e => Equal.sym(P.Height, h, old, e),
        e => Equal.sym(P.Height, old, h, e),
        height_eq(h, old))
      D.and_decision(M.permits(X.mm(h), permitted), Bool.not(equal),
        C.InSet(d, h), (same -> Empty),
        membership(X.mm(h), permitted), neg_decision(equal, same, reversed))
