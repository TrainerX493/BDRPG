import Base
import ./subject.bend as S
import ./statements.bend as L
import ./order_proof.bend as O

# Copy an established truth by substituting its value, not by making a
# second assumption or treating a proof variable as reusable data.
def duplicate_true(-b: Bool, p: {b == True{} : Bool}) ->
    Pair({b == True{} : Bool}, {b == True{} : Bool}):
  %Equal.sym(Bool, b, True{}, p) : Pair({_ == True{} : Bool}, {_ == True{} : Bool})
  ({==}, {==})

def is_hit_motive(r: S.Observation) -> Type:
  match r:
    case S.Miss{}:
      Empty
    case S.Hit{_}:
      Unit

def hit_not_miss(-k: S.Key, p: {S.Hit{k} == S.Miss{} : S.Observation}) -> Empty:
  %p : is_hit_motive(_)
  Unit{}

def single_present(a: S.Observation) -> L.Present([a], a):
  match a:
    case S.Miss{}:
      Unit{}
    case S.Hit{_}:
      Inl{{==}}

# Expand membership at a collapsed leading accumulator into membership
# of either original leading observation, using actual offer origin.
def expand_occurrence(-k: S.Key, -a: S.Observation, -b: S.Observation,
    -tail: List<&2, S.Observation>, source: O.Origin(S.offer(a, b), a, b),
    member: L.HasHit(k, S.offer(a, b) <> tail)) -> L.HasHit(k, a <> b <> tail):
  match source member:
    case Inl{from_a} Inl{same}:
      Inl{Equal.trans(S.Observation, S.Hit{k}, S.offer(a, b), a, same, from_a)}
    case Inr{from_b} Inl{same}:
      Inr{Inl{Equal.trans(S.Observation, S.Hit{k}, S.offer(a, b), b, same, from_b)}}
    case _ Inr{in_tail}:
      Inr{Inr{in_tail}}

def expand_present(-a: S.Observation, -b: S.Observation, -tail: List<&2, S.Observation>,
    chosen: S.Observation, origin: O.Origin(S.offer(a, b), a, b),
    present: L.Present(S.offer(a, b) <> tail, chosen)) -> L.Present(a <> b <> tail, chosen):
  match chosen:
    case S.Miss{}:
      Unit{}
    case S.Hit{k}:
      expand_occurrence(k, a, b, tail, origin, present)

# Consume both copies of the actual selected-to-offer bound exactly once.
# The computed Pair is passed as a typed parameter before destructuring.
def expand_lower_bounds(a: S.Observation, b: S.Observation, -tail: List<&2, S.Observation>,
    +chosen: S.Observation, +offered: S.Observation,
    under_a: {L.at_most(offered, a) == True{} : Bool},
    under_b: {L.at_most(offered, b) == True{} : Bool},
    under_tail: L.LowerAll(chosen, tail),
    copied: Pair({L.at_most(chosen, offered) == True{} : Bool},
      {L.at_most(chosen, offered) == True{} : Bool})) ->
    L.LowerAll(chosen, a <> b <> tail):
  (left, right) = copied
  (O.trans(chosen, offered, a, left, under_a),
    (O.trans(chosen, offered, b, right, under_b), under_tail))

# The folded accumulator summarizes exactly the two removed offers.
# Propagate the selected minimum's lower bound through each actual
# one-step lower-bound proof. The rest of the certificate is unchanged.
def expand_certificate(+a: S.Observation, +b: S.Observation, -tail: List<&2, S.Observation>,
    +chosen: S.Observation, facts: O.OfferFacts(S.offer(a, b), a, b),
    cert: L.Minimum(S.offer(a, b) <> tail, chosen)) ->
    L.Minimum(a <> b <> tail, chosen):
  (source, (under_a, under_b)) = facts
  (present, (under_offer, under_tail)) = cert
  +offered = S.offer(a, b)
  (expand_present(a, b, tail, chosen, source, present),
    expand_lower_bounds(a, b, tail, chosen, offered, under_a, under_b, under_tail,
      duplicate_true(L.at_most(chosen, offered), under_offer)))

# Structural induction on the remaining visit list. The recursive
# call receives the ACTUAL accumulator returned by S.offer.
def scan_certificate(visits: List<&2, S.Observation>, +acc: S.Observation) ->
    L.Minimum(acc <> visits, S.scan_from(visits, acc)):
  match visits:
    case Nil{}:
      (single_present(acc), (O.refl(acc), Unit{}))
    case Con{+head, +rest}:
      expand_certificate(acc, head, rest, S.scan_from(rest, S.offer(acc, head)),
        O.offer_facts(acc, head), scan_certificate(rest, S.offer(acc, head)))

def strip_present(-visits: List<&2, S.Observation>, chosen: S.Observation,
    present: L.Present(S.Miss{} <> visits, chosen)) -> L.Present(visits, chosen):
  match chosen:
    case S.Miss{}:
      Unit{}
    case S.Hit{+k}:
      match present:
        case Inl{impossible}:
          Empty.absurd(L.HasHit(k, visits), hit_not_miss(k, impossible))
        case Inr{member}:
          member

def strip_initial(-visits: List<&2, S.Observation>, chosen: S.Observation,
    cert: L.Minimum(S.Miss{} <> visits, chosen)) -> L.Minimum(visits, chosen):
  (present, (_, remaining)) = cert
  (strip_present(visits, chosen, present), remaining)

def certified(+visits: List<&2, S.Observation>) -> L.Minimum(visits, S.select(visits)):
  strip_initial(visits, S.select(visits), scan_certificate(visits, S.Miss{}))

# An independent lower-bound certificate can be observed at any input
# occurrence, even if the occurrence is not the first such visit.
def bound_member(v: S.Observation, w: S.Observation, visits: List<&2, S.Observation>,
    bounds: L.LowerAll(w, visits), member: L.Occurs(v, visits)) ->
    {L.at_most(w, v) == True{} : Bool}:
  match visits:
    case Nil{}:
      Empty.absurd({L.at_most(w, v) == True{} : Bool}, member)
    case Con{a, rest}:
      match member:
        case Inl{same}:
          Equal.trans(Bool, L.at_most(w, v), L.at_most(w, a), True{},
            Equal.cong(S.Observation, Bool, x => L.at_most(w, x), v, a, same),
            Pair.fst({L.at_most(w, a) == True{} : Bool}, L.LowerAll(w, rest), bounds))
        case Inr{later}:
          bound_member(v, w, rest,
            Pair.snd({L.at_most(w, a) == True{} : Bool}, L.LowerAll(w, rest), bounds), later)

# Transfer only actual membership witnesses across the supplied mutual
# exact-hit set inclusions. Rules for selection are not in the premise.
def compare_certificates(a: List<&2, S.Observation>, b: List<&2, S.Observation>,
    w: S.Observation, z: S.Observation, same: L.SameHits(a, b),
    ca: L.Minimum(a, w), cb: L.Minimum(b, z)) -> {w == z : S.Observation}:
  match w z:
    case S.Miss{} S.Miss{}:
      {==}
    case S.Miss{} S.Hit{+key}:
      (_, ba) = same
      (_, under_a) = ca
      (found_z, _) = cb
      Empty.absurd({S.Miss{} == S.Hit{key} : S.Observation},
        O.false_not_true(bound_member(S.Hit{key}, S.Miss{}, a, under_a,
          ba(key, found_z))))
    case S.Hit{+key} S.Miss{}:
      (ab, _) = same
      (found_w, _) = ca
      (_, under_b) = cb
      Empty.absurd({S.Hit{key} == S.Miss{} : S.Observation},
        O.false_not_true(bound_member(S.Hit{key}, S.Miss{}, b, under_b,
          ab(key, found_w))))
    case S.Hit{+k} S.Hit{+h}:
      (ab, ba) = same
      (found_w, under_a) = ca
      (found_z, under_b) = cb
      O.antisym(S.Hit{k}, S.Hit{h},
        bound_member(S.Hit{h}, S.Hit{k}, a, under_a, ba(h, found_z)),
        bound_member(S.Hit{k}, S.Hit{h}, b, under_b, ab(k, found_w)))

def compare(+a: List<&2, S.Observation>, +b: List<&2, S.Observation>,
    same: L.SameHits(a, b)) -> {S.select(a) == S.select(b) : S.Observation}:
  compare_certificates(a, b, S.select(a), S.select(b), same, certified(a), certified(b))

def L.selector_minimum(visits):
  certified(visits)

def L.same_hits_same_selection(a, b, same):
  compare(a, b, same)

# Independent expected literal values pinned in the declaration.
def L.exact_tie_in_both_visit_orders():
  ({==}, {==})

def L.strictly_earlier_beats_lower_slot():
  ({==}, {==})

def L.misses_and_zero_entry():
  ({==}, ({==}, {==}))

def L.unequal_coverage_can_change_winner():
  ({==}, {==})
