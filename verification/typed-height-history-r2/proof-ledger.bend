import Base
import ./common.bend as O
import ./books.bend as B

def nat_self(+n: Nat) -> {Nat.is_eq(n, n) == True{} : Bool}:
  match n:
    case 0n:
      {==}
    case 1n+t:
      nat_self(t)

def raw_list_self(+raw: List<&2, Nat>) -> {O.same_raw_list(raw, raw) == True{} : Bool}:
  match raw:
    case Nil{}:
      {==}
    case +head <> +tail:
      Equal.trans(Bool, Bool.and(Nat.is_eq(head, head), O.same_raw_list(tail, tail)),
        O.same_raw_list(tail, tail), True{},
        Equal.cong(Bool, Bool, bit => Bool.and(bit, O.same_raw_list(tail, tail)),
          Nat.is_eq(head, head), True{}, nat_self(head)), raw_list_self(tail))

# The provenance of a previously issued revision is stable under a distinct prepend.
def older_label_stable(+raw: List<&2, Nat>, +key: Nat, +old: Nat, +fresh: Nat,
    different: {Nat.is_eq(fresh, old) == False{} : Bool}) ->
    {O.label(fresh <> raw, key, old) == O.label(raw, key, old) : Maybe<&2, O.Label>}:
  Equal.cong(Bool, Maybe<&2, O.Label>,
    bit => O.prefer_label(bit, O.AtCommit{key, List.length(&2, Nat, raw)}, O.label(raw, key, old)),
    Nat.is_eq(fresh, old), False{}, different)

# The newly prepended revision gets this map's next issuance index, not its raw tag.
def next_label_marks_issuance(+raw: List<&2, Nat>, +key: Nat, +fresh: Nat) ->
    {O.label(fresh <> raw, key, fresh) ==
      Some{O.AtCommit{key, List.length(&2, Nat, raw)}} : Maybe<&2, O.Label>}:
  Equal.cong(Bool, Maybe<&2, O.Label>,
    bit => O.prefer_label(bit, O.AtCommit{key, List.length(&2, Nat, raw)}, O.label(raw, key, fresh)),
    Nat.is_eq(fresh, fresh), True{}, nat_self(fresh))

def absence_keeps_tail(+raw: List<&2, Nat>, +fresh: Nat,
    absent: {O.member(raw, fresh) == False{} : Bool}) ->
    {Bool.and(Bool.not(O.member(raw, fresh)), O.same_raw_list(raw, raw)) == True{} : Bool}:
  Equal.trans(Bool, Bool.and(Bool.not(O.member(raw, fresh)), O.same_raw_list(raw, raw)),
    O.same_raw_list(raw, raw), True{},
    Equal.cong(Bool, Bool, bit => Bool.and(Bool.not(bit), O.same_raw_list(raw, raw)),
      O.member(raw, fresh), False{}, absent), raw_list_self(raw))

# This is the declared comparison's own B3-ledger gate, not a replacement ledger.
def new_head_accepts_exact_fresh_prefix(+raw: List<&2, Nat>, +fresh: Nat,
    absent: {O.member(raw, fresh) == False{} : Bool}) ->
    {B.new_head(raw, fresh, fresh <> raw) == True{} : Bool}:
  Equal.trans(Bool, B.new_head(raw, fresh, fresh <> raw),
    Bool.and(Bool.not(O.member(raw, fresh)), O.same_raw_list(raw, raw)), True{},
    Equal.cong(Bool, Bool,
      bit => Bool.and(bit, Bool.and(Bool.not(O.member(raw, fresh)), O.same_raw_list(raw, raw))),
      Nat.is_eq(fresh, fresh), True{}, nat_self(fresh)), absence_keeps_tail(raw, fresh, absent))
