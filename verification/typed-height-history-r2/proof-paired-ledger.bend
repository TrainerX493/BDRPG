import Base
import ./common.bend as O
import ./proof-ledger.bend as L

# Proof witness, never a source for a B3 Book or for the reference observer.
type IssuedPair is Data:
  SameIssuance{b3_raw: Nat, reference_raw: Nat}

def choose_raw(b3_side: Bool, left: Nat, right: Nat) -> Nat:
  match b3_side:
    case True{}:
      left
    case False{}:
      right

def raw_ledgers(entries: List<&2, IssuedPair>, +b3_side: Bool) -> List<&2, Nat>:
  match entries:
    case Nil{}:
      Nil{}
    case SameIssuance{l, r} <> tail:
      choose_raw(b3_side, l, r) <> raw_ledgers(tail, b3_side)

def ledger_length(+entries: List<&2, IssuedPair>, +b3_side: Bool) ->
    {List.length(&2, Nat, raw_ledgers(entries, b3_side)) ==
      List.length(&2, IssuedPair, entries) : Nat}:
  match entries:
    case Nil{}:
      {==}
    case SameIssuance{_, _} <> +tail:
      Equal.cong(Nat, Nat, n => 1n+n, List.length(&2, Nat, raw_ledgers(tail, b3_side)),
        List.length(&2, IssuedPair, tail), ledger_length(tail, b3_side))

# The two raw names denote a common issuance exactly when the two lookups
# skip the same newer pairs and match both components at the same pair.
def NamesSameIssuance(-left: Nat, -right: Nat, entries: List<&2, IssuedPair>) -> Type:
  match entries:
    case Nil{}:
      Empty
    case SameIssuance{+l, +r} <> tail:
      Or(Pair({Nat.is_eq(l, left) == True{} : Bool}, {Nat.is_eq(r, right) == True{} : Bool}),
        Pair(Pair({Nat.is_eq(l, left) == False{} : Bool}, {Nat.is_eq(r, right) == False{} : Bool}),
          NamesSameIssuance(left, right, tail)))

def added_names(+left: Nat, +right: Nat, -prior: List<&2, IssuedPair>) ->
    NamesSameIssuance(left, right, SameIssuance{left, right} <> prior):
  Inl{(L.nat_self(left), L.nat_self(right))}

def preserve_names(-left: Nat, -right: Nat, -prior: List<&2, IssuedPair>, -new_l: Nat, -new_r: Nat,
    l_distinct: {Nat.is_eq(new_l, left) == False{} : Bool},
    r_distinct: {Nat.is_eq(new_r, right) == False{} : Bool},
    previously: NamesSameIssuance(left, right, prior)) ->
    NamesSameIssuance(left, right, SameIssuance{new_l, new_r} <> prior):
  Inr{((l_distinct, r_distinct), previously)}

def hit_on_first(+tail: List<&2, Nat>, +key: Nat, +raw: Nat, +sought: Nat,
    hit: {Nat.is_eq(raw, sought) == True{} : Bool}) ->
    {O.label(raw <> tail, key, sought) ==
      Some{O.AtCommit{key, List.length(&2, Nat, tail)}} : Maybe<&2, O.Label>}:
  Equal.cong(Bool, Maybe<&2, O.Label>,
    bit => O.prefer_label(bit, O.AtCommit{key, List.length(&2, Nat, tail)}, O.label(tail, key, sought)),
    Nat.is_eq(raw, sought), True{}, hit)

def first_pair_label(+tail: List<&2, IssuedPair>, +key: Nat, +raw: Nat, +sought: Nat, +side: Bool,
    hit: {Nat.is_eq(raw, sought) == True{} : Bool}) ->
    {O.label(raw <> raw_ledgers(tail, side), key, sought) ==
      Some{O.AtCommit{key, List.length(&2, IssuedPair, tail)}} : Maybe<&2, O.Label>}:
  Equal.trans(Maybe<&2, O.Label>,
    O.label(raw <> raw_ledgers(tail, side), key, sought),
    Some{O.AtCommit{key, List.length(&2, Nat, raw_ledgers(tail, side))}},
    Some{O.AtCommit{key, List.length(&2, IssuedPair, tail)}},
    hit_on_first(raw_ledgers(tail, side), key, raw, sought, hit),
    Equal.cong(Nat, Maybe<&2, O.Label>, i => Some{O.AtCommit{key, i}},
      List.length(&2, Nat, raw_ledgers(tail, side)), List.length(&2, IssuedPair, tail),
      ledger_length(tail, side)))

def labels_align(+pairs: List<&2, IssuedPair>, +key: Nat, +left: Nat, +right: Nat,
    aligned: NamesSameIssuance(left, right, pairs)) ->
    {O.label(raw_ledgers(pairs, True{}), key, left) ==
      O.label(raw_ledgers(pairs, False{}), key, right) : Maybe<&2, O.Label>}:
  match pairs:
    case Nil{}:
      Empty.absurd({O.label(raw_ledgers(pairs, True{}), key, left) ==
        O.label(raw_ledgers(pairs, False{}), key, right) : Maybe<&2, O.Label>}, aligned)
    case SameIssuance{+l, +r} <> +tail:
      match aligned:
        case Inl{(left_hit, right_hit)}:
          -middle = {Some{O.AtCommit{key, List.length(&2, IssuedPair, tail)}} : Maybe<&2, O.Label>}
          Equal.trans(Maybe<&2, O.Label>, O.label(l <> raw_ledgers(tail, True{}), key, left),
            middle, O.label(r <> raw_ledgers(tail, False{}), key, right),
            first_pair_label(tail, key, l, left, True{}, left_hit),
            Equal.sym(Maybe<&2, O.Label>, O.label(r <> raw_ledgers(tail, False{}), key, right),
              middle, first_pair_label(tail, key, r, right, False{}, right_hit)))
        case Inr{((left_miss, right_miss), earlier)}:
          -left_tail = O.label(raw_ledgers(tail, True{}), key, left)
          -right_tail = O.label(raw_ledgers(tail, False{}), key, right)
          -right_head = O.label(r <> raw_ledgers(tail, False{}), key, right)
          Equal.trans(Maybe<&2, O.Label>, O.label(l <> raw_ledgers(tail, True{}), key, left),
            left_tail, right_head, L.older_label_stable(raw_ledgers(tail, True{}), key, left, l, left_miss),
            Equal.trans(Maybe<&2, O.Label>, left_tail, right_tail, right_head,
              labels_align(tail, key, left, right, earlier),
              Equal.sym(Maybe<&2, O.Label>, right_head, right_tail,
                L.older_label_stable(raw_ledgers(tail, False{}), key, right, r, right_miss))))

def equal_raw_ledger_lengths(+entries: List<&2, IssuedPair>) ->
    {List.length(&2, Nat, raw_ledgers(entries, True{})) ==
      List.length(&2, Nat, raw_ledgers(entries, False{})) : Nat}:
  Equal.trans(Nat, List.length(&2, Nat, raw_ledgers(entries, True{})),
    List.length(&2, IssuedPair, entries), List.length(&2, Nat, raw_ledgers(entries, False{})),
    ledger_length(entries, True{}),
    Equal.sym(Nat, List.length(&2, Nat, raw_ledgers(entries, False{})),
      List.length(&2, IssuedPair, entries), ledger_length(entries, False{})))

def all_issued_views_agree(+pairs: List<&2, IssuedPair>, +key: Nat) ->
    {O.tags(raw_ledgers(pairs, True{}), key) ==
      O.tags(raw_ledgers(pairs, False{}), key) : List<&2, O.Label>}:
  match pairs:
    case Nil{}:
      {==}
    case SameIssuance{_, _} <> +tail:
      -left_list = O.tags(raw_ledgers(tail, True{}), key)
      -right_list = O.tags(raw_ledgers(tail, False{}), key)
      -left_count = List.length(&2, Nat, raw_ledgers(tail, True{}))
      -right_count = List.length(&2, Nat, raw_ledgers(tail, False{}))
      Equal.trans(List<&2, O.Label>, O.AtCommit{key, left_count} <> left_list,
        O.AtCommit{key, right_count} <> left_list, O.AtCommit{key, right_count} <> right_list,
        Equal.cong(Nat, List<&2, O.Label>, n => O.AtCommit{key, n} <> left_list,
          left_count, right_count, equal_raw_ledger_lengths(tail)),
        Equal.cong(List<&2, O.Label>, List<&2, O.Label>, xs => O.AtCommit{key, right_count} <> xs,
          left_list, right_list, all_issued_views_agree(tail, key)))
