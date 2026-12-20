import Base
import ./common.bend as O
import ./proof-step-invariants.bend as I
import ./proof-paired-ledger.bend as A
import ./proof-paired-histories.bend as H

# Elementary facts connecting the Boolean premises to dependent proofs, not
# extra premises on the independently admitted tape or its model outcomes.
def natEqSound(+a: Nat, +b: Nat, hit: {Nat.is_eq(a, b) == True{} : Bool}) -> {a == b : Nat}:
  match a b:
    case 0n 0n:
      {==}
    case 0n 1n+q:
      I.bool_clash({a == b : Nat}, hit)
    case 1n+p 0n:
      I.bool_clash({a == b : Nat}, hit)
    case 1n+p 1n+q:
      Equal.cong(Nat, Nat, n => 1n+n, p, q, natEqSound(p, q, hit))

def natEqComm(+a: Nat, +b: Nat) -> {Nat.is_eq(a, b) == Nat.is_eq(b, a) : Bool}:
  match a b:
    case 0n 0n:
      {==}
    case 0n 1n+q:
      {==}
    case 1n+p 0n:
      {==}
    case 1n+p 1n+q:
      natEqComm(p, q)

def and_first(+a: Bool, -b: Bool, ab: {Bool.and(a, b) == True{} : Bool}) ->
    {a == True{} : Bool}:
  match a:
    case True{}:
      {==}
    case False{}:
      I.bool_clash({a == True{} : Bool}, ab)

def and_last(+a: Bool, -b: Bool, ab: {Bool.and(a, b) == True{} : Bool}) ->
    {b == True{} : Bool}:
  match a:
    case True{}:
      ab
    case False{}:
      I.bool_clash({b == True{} : Bool}, ab)

def or_first_false(+a: Bool, -b: Bool, ab: {Bool.or(a, b) == False{} : Bool}) ->
    {a == False{} : Bool}:
  match a:
    case False{}:
      {==}
    case True{}:
      I.bool_clash({a == False{} : Bool}, Equal.sym(Bool, True{}, False{}, ab))

def or_last_false(+a: Bool, -b: Bool, ab: {Bool.or(a, b) == False{} : Bool}) ->
    {b == False{} : Bool}:
  match a:
    case False{}:
      ab
    case True{}:
      I.bool_clash({b == False{} : Bool}, Equal.sym(Bool, True{}, False{}, ab))

def not_true_is_false(+v: Bool, yes: {Bool.not(v) == True{} : Bool}) ->
    {v == False{} : Bool}:
  match v:
    case False{}:
      {==}
    case True{}:
      I.bool_clash({v == False{} : Bool}, yes)

def next_ge_predecessor(+clock: Nat) -> {Nat.is_ge(1n+clock, clock) == True{} : Bool}:
  match clock:
    case 0n:
      {==}
    case 1n+pre:
      next_ge_predecessor(pre)

# #183's raw next-clock is a successor. Its old emitted labels, not just
# the labels in retained frames, are all <= its predecessor.
def RightClockBound(entries: List<&2, A.IssuedPair>, +clock: Nat) -> Type:
  match entries:
    case Nil{}:
      Unit
    case A.SameIssuance{_, right} <> tail:
      Pair({Nat.is_ge(clock, right) == True{} : Bool}, RightClockBound(tail, clock))

def clock_bound_advances(+entries: List<&2, A.IssuedPair>, +clock: Nat,
    invariant: RightClockBound(entries, clock)) -> RightClockBound(entries, 1n+clock):
  match entries:
    case Nil{}:
      Unit{}
    case A.SameIssuance{_, +right} <> +tail:
      (here, rest) = invariant
      (I.ge_chain(1n+clock, clock, right, next_ge_predecessor(clock), here),
        clock_bound_advances(tail, clock, rest))

def record_new_clock(+entries: List<&2, A.IssuedPair>, +clock: Nat, -new_b3: Nat,
    before: RightClockBound(entries, clock)) ->
    RightClockBound(A.SameIssuance{new_b3, 1n+clock} <> entries, 1n+clock):
  (Nat.ge_refl(1n+clock), clock_bound_advances(entries, clock, before))

def reference_clock_is_fresh(+entries: List<&2, A.IssuedPair>, +clock: Nat,
    invariant: RightClockBound(entries, clock)) ->
    {O.member(A.raw_ledgers(entries, False{}), 1n+clock) == False{} : Bool}:
  match entries:
    case Nil{}:
      {==}
    case A.SameIssuance{_, +right} <> +tail:
      (here, rest) = invariant
      -first = Nat.is_eq(right, 1n+clock)
      -later = O.member(A.raw_ledgers(tail, False{}), 1n+clock)
      Equal.trans(Bool, Bool.or(first, later), later, False{},
        Equal.cong(Bool, Bool, b => Bool.or(b, later), first, False{},
          I.below_excludes_succ(right, clock, here)), reference_clock_is_fresh(tail, clock, rest))

def member_not_fresh(+raw: Nat, +name: Nat, +fresh: Nat,
    named: {Nat.is_eq(raw, name) == True{} : Bool},
    excluded: {Nat.is_eq(raw, fresh) == False{} : Bool}) ->
    {Nat.is_eq(fresh, name) == False{} : Bool}:
  %natEqSound(raw, name, named) : {Nat.is_eq(fresh, _) == False{} : Bool}
  Equal.trans(Bool, Nat.is_eq(fresh, raw), Nat.is_eq(raw, fresh), False{},
    natEqComm(fresh, raw), excluded)

def left_preserved_on_fresh(+entries: List<&2, A.IssuedPair>, +left: Nat, -right: Nat, +fresh: Nat,
    name: A.NamesSameIssuance(left, right, entries),
    absent: {O.member(A.raw_ledgers(entries, True{}), fresh) == False{} : Bool}) ->
    {Nat.is_eq(fresh, left) == False{} : Bool}:
  match entries:
    case Nil{}:
      Empty.absurd({Nat.is_eq(fresh, left) == False{} : Bool}, name)
    case A.SameIssuance{+head, _} <> +tail:
      match name:
        case Inl{(found, _)}:
          member_not_fresh(head, left, fresh, found,
            or_first_false(Nat.is_eq(head, fresh), O.member(A.raw_ledgers(tail, True{}), fresh), absent))
        case Inr{(_, rest)}:
          left_preserved_on_fresh(tail, left, right, fresh, rest,
            or_last_false(Nat.is_eq(head, fresh), O.member(A.raw_ledgers(tail, True{}), fresh), absent))

def right_preserved_on_fresh(+entries: List<&2, A.IssuedPair>, -left: Nat, +right: Nat, +fresh: Nat,
    name: A.NamesSameIssuance(left, right, entries),
    absent: {O.member(A.raw_ledgers(entries, False{}), fresh) == False{} : Bool}) ->
    {Nat.is_eq(fresh, right) == False{} : Bool}:
  match entries:
    case Nil{}:
      Empty.absurd({Nat.is_eq(fresh, right) == False{} : Bool}, name)
    case A.SameIssuance{_, +head} <> +tail:
      match name:
        case Inl{(_, found)}:
          member_not_fresh(head, right, fresh, found,
            or_first_false(Nat.is_eq(head, fresh), O.member(A.raw_ledgers(tail, False{}), fresh), absent))
        case Inr{(_, rest)}:
          right_preserved_on_fresh(tail, left, right, fresh, rest,
            or_last_false(Nat.is_eq(head, fresh), O.member(A.raw_ledgers(tail, False{}), fresh), absent))

def NextFrameName(frame: H.FramePair, entries: List<&2, A.IssuedPair>, fresh_l: Nat, fresh_r: Nat) -> Type:
  H.FrameNames(frame, A.SameIssuance{fresh_l, fresh_r} <> entries)

def extend_frame_name(+frame: H.FramePair, +entries: List<&2, A.IssuedPair>,
    +fresh_l: Nat, +fresh_r: Nat, named: H.FrameNames(frame, entries),
    absent_l: {O.member(A.raw_ledgers(entries, True{}), fresh_l) == False{} : Bool},
    absent_r: {O.member(A.raw_ledgers(entries, False{}), fresh_r) == False{} : Bool}) ->
    NextFrameName(frame, entries, fresh_l, fresh_r):
  match frame:
    case H.AlignedFrame{_, +l, +r, _}:
      H.use_repeat(A.NamesSameIssuance(l, r, entries), NextFrameName(frame, entries, fresh_l, fresh_r),
        here => rest => H.use_repeat(A.NamesSameIssuance(l, r, entries),
          NextFrameName(frame, entries, fresh_l, fresh_r),
          there => retained => A.preserve_names(l, r, entries, fresh_l, fresh_r,
            left_preserved_on_fresh(entries, l, r, fresh_l, here, absent_l),
            right_preserved_on_fresh(entries, l, r, fresh_r, there, absent_r), retained),
          H.duplicate_names(entries, l, r, rest)),
        H.duplicate_names(entries, l, r, named))

def extend_frame_list(+frames: List<&2, H.FramePair>, +entries: List<&2, A.IssuedPair>,
    +fresh_l: Nat, +fresh_r: Nat, names: H.ListNames(frames, entries),
    absent_l: {O.member(A.raw_ledgers(entries, True{}), fresh_l) == False{} : Bool},
    absent_r: {O.member(A.raw_ledgers(entries, False{}), fresh_r) == False{} : Bool}) ->
    H.ListNames(frames, A.SameIssuance{fresh_l, fresh_r} <> entries):
  match frames:
    case Nil{}:
      Unit{}
    case +head <> +tail:
      (named, rest) = names
      -l = O.member(A.raw_ledgers(entries, True{}), fresh_l)
      -r = O.member(A.raw_ledgers(entries, False{}), fresh_r)
      -nexts = H.ListNames(frames, A.SameIssuance{fresh_l, fresh_r} <> entries)
      H.use_repeat({l == False{} : Bool}, nexts,
        l_head => l_tail => H.use_repeat({r == False{} : Bool}, nexts,
          r_head => r_tail => (extend_frame_name(head, entries, fresh_l, fresh_r, named, l_head, r_head),
            extend_frame_list(tail, entries, fresh_l, fresh_r, rest, l_tail, r_tail)),
          H.duplicate_bit_equality(r, False{}, absent_r)),
        H.duplicate_bit_equality(l, False{}, absent_l))

def take_names(+cap: Nat, +frames: List<&2, H.FramePair>, +issued: List<&2, A.IssuedPair>,
    known: H.ListNames(frames, issued)) ->
    H.ListNames(List.take(&2, H.FramePair, frames, cap), issued):
  match cap frames:
    case 0n Nil{}:
      Unit{}
    case 0n _ <> _:
      Unit{}
    case 1n+n Nil{}:
      Unit{}
    case 1n+n _ <> +tail:
      (first, rest) = known
      (first, take_names(n, tail, issued, rest))
