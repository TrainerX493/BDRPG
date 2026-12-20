import Base
import ../ordinary-history-161/approved/sources/component_contract.bend as K
import ../wall-height-160/approved/apply_port.bend as P
import ../wall-height-160/approved/apply_subject.bend as B3
import ./common.bend as O
import ./books.bend as B
import ./reference.bend as R
import ./proof-ledger.bend as L

def impossible_if_true(b: Bool) -> Type:
  match b:
    case False{}:
      Unit
    case True{}:
      Empty

def bool_clash(-A: Type, e: {False{} == True{} : Bool}) -> A:
  Empty.absurd(A, %e : impossible_if_true(_); Unit{})

def ge_zero(+value: Nat) -> {Nat.is_ge(value, 0n) == True{} : Bool}:
  match value:
    case 0n:
      {==}
    case 1n+k:
      {==}

def ge_chain(+a: Nat, +b: Nat, +c: Nat,
    ab: {Nat.is_ge(a, b) == True{} : Bool}, bc: {Nat.is_ge(b, c) == True{} : Bool}) ->
    {Nat.is_ge(a, c) == True{} : Bool}:
  match a b c:
    case _ _ 0n:
      ge_zero(a)
    case 0n 0n 1n+k:
      bool_clash({Nat.is_ge(a, c) == True{} : Bool}, bc)
    case 0n 1n+j 1n+k:
      bool_clash({Nat.is_ge(a, c) == True{} : Bool}, ab)
    case 1n+i 0n 1n+k:
      bool_clash({Nat.is_ge(a, c) == True{} : Bool}, bc)
    case 1n+i 1n+j 1n+k:
      ge_chain(i, j, k, ab, bc)

def accumulator_not_decreased(+raw: List<&2, Nat>, +seed: Nat) ->
    {Nat.is_ge(B3.upper_bound(raw, seed), seed) == True{} : Bool}:
  match raw:
    case Nil{}:
      Nat.ge_refl(seed)
    case +head <> +tail:
      +next = Nat.max(head, seed)
      ge_chain(B3.upper_bound(tail, next), next, seed,
        accumulator_not_decreased(tail, next), Nat.max_ge_r(head, seed))

def below_excludes_succ(+value: Nat, +bound: Nat, below: {Nat.is_ge(bound, value) == True{} : Bool}) ->
    {Nat.is_eq(value, 1n+bound) == False{} : Bool}:
  match value bound:
    case 0n _:
      {==}
    case 1n+p 0n:
      bool_clash({Nat.is_eq(value, 1n+bound) == False{} : Bool}, below)
    case 1n+p 1n+q:
      below_excludes_succ(p, q, below)

# No assumption of a fresh token is added to the composition declaration.
# This derives the Boolean check on its actual imported B3 allocator.
def actual_allocator_is_absent(+raw: List<&2, Nat>, +current: Nat) ->
    {O.member(raw, 1n+B3.upper_bound(raw, current)) == False{} : Bool}:
  match raw:
    case Nil{}:
      {==}
    case +head <> +tail:
      +next = Nat.max(head, current)
      +bound = B3.upper_bound(tail, next)
      +fresh = {1n+bound : Nat}
      head_below = ge_chain(bound, next, head, accumulator_not_decreased(tail, next),
        Nat.max_ge_l(head, current))
      Equal.trans(Bool, Bool.or(Nat.is_eq(head, fresh), O.member(tail, fresh)),
        O.member(tail, fresh), False{},
        Equal.cong(Bool, Bool, bit => Bool.or(bit, O.member(tail, fresh)),
          Nat.is_eq(head, fresh), False{}, below_excludes_succ(head, bound, head_below)),
        actual_allocator_is_absent(tail, next))

def actual_commit_passes_ledger_gate(+before: P.Snapshot, +height: Nat, +cap_pred: Nat) ->
    {B.new_issuance(before, B3.committed(before, height, cap_pred)) == True{} : Bool}:
  match before:
    case P.Book{_, +current, +issued, _, _, _, _}:
      L.new_head_accepts_exact_fresh_prefix(issued, 1n+B3.upper_bound(issued, current),
        actual_allocator_is_absent(issued, current))

def point_from_label(mm: Nat, named: Maybe<&2, O.Label>) -> Maybe<&2, O.Point>:
  Maybe.bind(&2, O.Label, O.Point, named, revision => Some{O.AtHeight{mm, revision}})

def old_endpoint_stays_named(+mm: Nat, +key: Nat, +raw: List<&2, Nat>, +old: Nat, +fresh: Nat,
    different: {Nat.is_eq(fresh, old) == False{} : Bool}) ->
    {O.point(mm, key, old, fresh <> raw) == O.point(mm, key, old, raw) : Maybe<&2, O.Point>}:
  Equal.cong(Maybe<&2, O.Label>, Maybe<&2, O.Point>, label => point_from_label(mm, label),
    O.label(fresh <> raw, key, old), O.label(raw, key, old),
    L.older_label_stable(raw, key, old, fresh, different))

def seed_map_view_agrees(+key: Nat, +door: U32, +height: U32) ->
    {B.view_book(key, P.Book{U32.to_nat(height), 0n, [0n], Nil{}, Nil{},
      False{}, P.Protected{Nil{}, Nil{}}}) ==
      R.observed_map(K.MapSnapshot{key, door, Nil{},
        K.HeightFrame{K.LogicalFrame{0n}, K.DisplayedRevision{0n}, height},
        Nil{}, False{}, False{}}, [0n]) : Maybe<&2, O.MapView>}:
  {==}

def both_self(+height: Nat, +raw_revision: Nat) ->
    {Bool.and(Nat.is_eq(height, height), Nat.is_eq(raw_revision, raw_revision)) == True{} : Bool}:
  Equal.trans(Bool, Bool.and(Nat.is_eq(height, height), Nat.is_eq(raw_revision, raw_revision)),
    Nat.is_eq(raw_revision, raw_revision), True{},
    Equal.cong(Bool, Bool, bit => Bool.and(bit, Nat.is_eq(raw_revision, raw_revision)),
      Nat.is_eq(height, height), True{}, L.nat_self(height)), L.nat_self(raw_revision))

def matching_undo(+old_h: Nat, +new_h: Nat, +old_r: Nat, +new_r: Nat,
    +issued: List<&2, Nat>, +past: List<&2, P.UndoEntry>, +future: List<&2, P.UndoEntry>,
    +flag: Bool, +protected: P.Remainder) ->
    {B.history(True{}, P.Book{new_h, new_r, issued,
      P.HeightEntry{old_h, new_h, old_r, new_r} <> past, future, flag, protected}) ==
      Some{B.Moved{K.Undone{}, P.Book{old_h, old_r, issued, past,
        P.HeightEntry{old_h, new_h, old_r, new_r} <> future, flag, protected}}} :
      Maybe<&2, B.MovedBook>}:
  +next = {P.Book{old_h, old_r, issued, past,
    P.HeightEntry{old_h, new_h, old_r, new_r} <> future, flag, protected} : P.Snapshot}
  Equal.cong(Bool, Maybe<&2, B.MovedBook>, bit => B.finish_move(bit, K.Undone{}, next),
    Bool.and(Nat.is_eq(new_h, new_h), Nat.is_eq(new_r, new_r)), True{}, both_self(new_h, new_r))

def matching_redo(+old_h: Nat, +new_h: Nat, +old_r: Nat, +new_r: Nat,
    +issued: List<&2, Nat>, +past: List<&2, P.UndoEntry>, +future: List<&2, P.UndoEntry>,
    +flag: Bool, +protected: P.Remainder) ->
    {B.history(False{}, P.Book{old_h, old_r, issued, past,
      P.HeightEntry{old_h, new_h, old_r, new_r} <> future, flag, protected}) ==
      Some{B.Moved{K.Redone{}, P.Book{new_h, new_r, issued,
        P.HeightEntry{old_h, new_h, old_r, new_r} <> past, future, flag, protected}}} :
      Maybe<&2, B.MovedBook>}:
  +next = {P.Book{new_h, new_r, issued,
    P.HeightEntry{old_h, new_h, old_r, new_r} <> past, future, flag, protected} : P.Snapshot}
  Equal.cong(Bool, Maybe<&2, B.MovedBook>, bit => B.finish_move(bit, K.Redone{}, next),
    Bool.and(Nat.is_eq(old_h, old_h), Nat.is_eq(old_r, old_r)), True{}, both_self(old_h, old_r))
