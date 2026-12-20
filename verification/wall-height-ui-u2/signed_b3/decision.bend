import Base
import ./approved/apply_port.bend as P
import ./approved/apply_subject.bend as M
import ./approved/apply_contract.bend as S

# A reflection result is either independent evidence or an actual refutation.
def Decision(flag: Bool, C: Type) -> Type:
  match flag:
    case True{}:
      C
    case False{}:
      C -> Empty

def FalseOnly(flag: Bool) -> Type:
  match flag:
    case False{}:
      Unit
    case True{}:
      Empty

def clash(e: {False{} == True{} : Bool}) -> Empty:
  %e : FalseOnly(_)
  Unit{}

def zero_motive(n: Nat) -> Type:
  match n:
    case 0n:
      Unit
    case 1n+k:
      Empty

def zero_clash(-k: Nat, e: {0n == 1n+k : Nat}) -> Empty:
  %e : zero_motive(_)
  Unit{}

def pred(n: Nat) -> Nat:
  match n:
    case 0n:
      0n
    case 1n+k:
      k

def reject_first(-A: Type, -B: Type, bad: A -> Empty, both: Pair(A, B)) -> Empty:
  (a, _) = both
  bad(a)

def reject_second(-A: Type, -B: Type, bad: B -> Empty, both: Pair(A, B)) -> Empty:
  (_, b) = both
  bad(b)

def reject_either(-A: Type, -B: Type, na: A -> Empty, nb: B -> Empty, either: Or(A, B)) -> Empty:
  match either:
    case Inl{a}:
      na(a)
    case Inr{b}:
      nb(b)

def and_decision(a: Bool, b: Bool, -A: Type, -B: Type,
    da: Decision(a, A), db: Decision(b, B)) -> Decision(Bool.and(a, b), Pair(A, B)):
  match a b:
    case True{} True{}:
      (da, db)
    case False{} _:
      p => reject_first(A, B, da, p)
    case True{} False{}:
      p => reject_second(A, B, db, p)

def or_decision(a: Bool, b: Bool, -A: Type, -B: Type,
    da: Decision(a, A), db: Decision(b, B)) -> Decision(Bool.or(a, b), Or(A, B)):
  match a b:
    case True{} _:
      Inl{da}
    case False{} True{}:
      Inr{db}
    case False{} False{}:
      p => reject_either(A, B, da, db, p)

def convert(flag: Bool, -A: Type, -B: Type, ab: A -> B, ba: B -> A,
    proof: Decision(flag, A)) -> Decision(flag, B):
  match flag:
    case True{}:
      ab(proof)
    case False{}:
      b => proof(ba(b))

def available_if(flag: Bool, -C: Type, proof: Decision(flag, C)) -> C -> {flag == True{} : Bool}:
  match flag:
    case True{}:
      p => {==}
    case False{}:
      p => Empty.absurd({False{} == True{} : Bool}, proof(p))

def bool_decision(flag: Bool) -> Decision(flag, {flag == True{} : Bool}):
  match flag:
    case True{}:
      {==}
    case False{}:
      clash

def nat_decision(+a: Nat, +b: Nat) -> Decision(Nat.is_eq(a, b), {a == b : Nat}):
  match a b:
    case 0n 0n:
      {==}
    case 0n 1n+p:
      e => zero_clash(p, e)
    case 1n+p 0n:
      e => zero_clash(p, Equal.sym(Nat, a, b, e))
    case 1n+p 1n+q:
      convert(Nat.is_eq(p, q), {p == q : Nat}, {a == b : Nat},
        e => Equal.cong(Nat, Nat, n => 1n+n, p, q, e),
        e => Equal.cong(Nat, Nat, pred, a, b, e),
        nat_decision(p, q))

def AddressFields(a: P.Address, b: P.Address) -> Type:
  P.MapAddress{ap, am} = a
  P.MapAddress{bp, bm} = b
  Pair({ap == bp : Nat}, {am == bm : Nat})

def address_from_fields(+a: P.Address, +b: P.Address, observed: AddressFields(a, b)) -> {a == b : P.Address}:
  match a b:
    case P.MapAddress{ap, am} P.MapAddress{bp, bm}:
      (project, map_key) = observed
      %project : {a == P.MapAddress{_, bm} : P.Address}
      %map_key : {a == P.MapAddress{ap, _} : P.Address}
      {==}

def address_fields_refl(+a: P.Address) -> AddressFields(a, a):
  match a:
    case P.MapAddress{_, _}:
      ({==}, {==})

def address_to_fields(+a: P.Address, -b: P.Address, e: {a == b : P.Address}) -> AddressFields(a, b):
  %e : AddressFields(a, _)
  address_fields_refl(a)

def address_decision(+a: P.Address, +b: P.Address) -> Decision(M.same_address(a, b), {a == b : P.Address}):
  match a b:
    case P.MapAddress{+ap, +am} P.MapAddress{+bp, +bm}:
      convert(M.same_address(a, b), AddressFields(a, b), {a == b : P.Address},
        e => address_from_fields(a, b, e), e => address_to_fields(a, b, e),
        and_decision(Nat.is_eq(ap, bp), Nat.is_eq(am, bm), {ap == bp : Nat}, {am == bm : Nat},
          nat_decision(ap, bp), nat_decision(am, bm)))

def OfferFields(a: P.Offer, b: P.Offer) -> Type:
  P.HeldOffer{ao, ap, ae, av} = a
  P.HeldOffer{bo, bp, be, bv} = b
  Pair({ao == bo : P.Address}, Pair({ap == bp : Nat}, Pair({ae == be : Nat}, {av == bv : Nat})))

def offer_from_fields(+a: P.Offer, +b: P.Offer, observed: OfferFields(a, b)) -> {a == b : P.Offer}:
  match a b:
    case P.HeldOffer{ao, ap, ae, av} P.HeldOffer{bo, bp, be, bv}:
      (origin, (prompt, (epoch, height))) = observed
      %origin : {a == P.HeldOffer{_, bp, be, bv} : P.Offer}
      %prompt : {a == P.HeldOffer{ao, _, be, bv} : P.Offer}
      %epoch : {a == P.HeldOffer{ao, ap, _, bv} : P.Offer}
      %height : {a == P.HeldOffer{ao, ap, ae, _} : P.Offer}
      {==}

def offer_fields_refl(+a: P.Offer) -> OfferFields(a, a):
  match a:
    case P.HeldOffer{_, _, _, _}:
      ({==}, ({==}, ({==}, {==})))

def offer_to_fields(+a: P.Offer, -b: P.Offer, e: {a == b : P.Offer}) -> OfferFields(a, b):
  %e : OfferFields(a, _)
  offer_fields_refl(a)

def offer_decision(+a: P.Offer, +b: P.Offer) -> Decision(M.same_offer(a, b), {a == b : P.Offer}):
  match a b:
    case P.HeldOffer{+ao, +ap, +ae, +av} P.HeldOffer{+bo, +bp, +be, +bv}:
      convert(M.same_offer(a, b), OfferFields(a, b), {a == b : P.Offer},
        e => offer_from_fields(a, b, e), e => offer_to_fields(a, b, e),
        and_decision(M.same_address(ao, bo), Bool.and(Nat.is_eq(ap, bp), Bool.and(Nat.is_eq(ae, be), Nat.is_eq(av, bv))),
          {ao == bo : P.Address}, Pair({ap == bp : Nat}, Pair({ae == be : Nat}, {av == bv : Nat})),
          address_decision(ao, bo),
          and_decision(Nat.is_eq(ap, bp), Bool.and(Nat.is_eq(ae, be), Nat.is_eq(av, bv)),
            {ap == bp : Nat}, Pair({ae == be : Nat}, {av == bv : Nat}), nat_decision(ap, bp),
            and_decision(Nat.is_eq(ae, be), Nat.is_eq(av, bv), {ae == be : Nat}, {av == bv : Nat},
              nat_decision(ae, be), nat_decision(av, bv)))))

def offer_reverse(+shown: P.Offer, +addressed: P.Offer) ->
    Decision(M.same_offer(shown, addressed), {addressed == shown : P.Offer}):
  convert(M.same_offer(shown, addressed), {shown == addressed : P.Offer}, {addressed == shown : P.Offer},
    e => Equal.sym(P.Offer, shown, addressed, e), e => Equal.sym(P.Offer, addressed, shown, e),
    offer_decision(shown, addressed))

def member_decision(+value: Nat, +allowed: List<&2, Nat>) ->
    Decision(M.in_values(value, allowed), S.Member(value, allowed)):
  match allowed:
    case Nil{}:
      e => e
    case +head <> +rest:
      or_decision(Nat.is_eq(value, head), M.in_values(value, rest),
        {value == head : Nat}, S.Member(value, rest), nat_decision(value, head), member_decision(value, rest))

def lifetime_decision(+shown: P.Offer, +lifetime: List<&2, P.Context>) ->
    Decision(M.all_live(shown, lifetime), S.Continuous(shown, lifetime)):
  match lifetime:
    case Nil{}:
      {==}
    case P.LiveOffer{+visible} <> +rest:
      and_decision(M.same_offer(shown, visible), M.all_live(shown, rest),
        {visible == shown : P.Offer}, S.Continuous(shown, rest),
        offer_reverse(shown, visible), lifetime_decision(shown, rest))
    case P.Expired{} <> +rest:
      p => reject_first(Empty, S.Continuous(shown, rest), e => e, p)
    case P.Cancelled{} <> +rest:
      p => reject_first(Empty, S.Continuous(shown, rest), e => e, p)

def legal_decision(+shown: P.Offer, -before: P.Snapshot, +editable: Bool, +permitted: List<&2, Nat>,
    -confirmation: P.Confirmation, -lifetime: List<&2, P.Context>, -cap: Nat) ->
    Decision(Bool.and(editable, M.in_values(M.offer_height(shown), permitted)),
      S.Prerequisites(P.OneOffer{shown, before, editable, permitted, confirmation, lifetime, cap})):
  match shown:
    case P.HeldOffer{_, _, _, +value}:
      and_decision(editable, M.in_values(value, permitted), {editable == True{} : Bool},
        S.Member(value, permitted), bool_decision(editable), member_decision(value, permitted))

def delivered_decision(+shown: P.Offer, +asked: P.Offer, -before: P.Snapshot, -editable: Bool,
    -permitted: List<&2, Nat>, +lifetime: List<&2, P.Context>, -cap: Nat) ->
    Decision(Bool.and(M.same_offer(shown, asked), M.all_live(shown, lifetime)),
      S.Current(P.OneOffer{shown, before, editable, permitted, P.Delivered{asked}, lifetime, cap})):
  and_decision(M.same_offer(shown, asked), M.all_live(shown, lifetime),
    {asked == shown : P.Offer}, S.Continuous(shown, lifetime),
    offer_reverse(shown, asked), lifetime_decision(shown, lifetime))
